package fr.k4zoku.kzclient;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Lightweight asynchronous client for the K4ZOKU Cloudflare Worker Cosmetics API.
 */
public final class KzCosmeticsSync {
    private static final Gson GSON = new Gson();
    private static final HttpClient CLIENT = HttpClient.newBuilder()
        .connectTimeout(Duration.ofSeconds(4))
        .build();

    private static final ConcurrentHashMap<UUID, Map<String, String>> CACHE = new ConcurrentHashMap<>();
    private static final ConcurrentHashMap<UUID, Long> LAST_FETCH = new ConcurrentHashMap<>();
    private static volatile long lastPushMs = 0L;

    private KzCosmeticsSync() {}

    public static void pushLocalCosmetics(KzState st, UUID uuid) {
        String api = st.cosmeticsApiUrl == null ? "" : st.cosmeticsApiUrl.trim();
        if (api.isEmpty() || uuid == null) return;
        long now = System.currentTimeMillis();
        if (now - lastPushMs < 3000L) return;
        lastPushMs = now;

        String cleanBase = api.endsWith("/") ? api.substring(0, api.length() - 1) : api;
        String id = uuid.toString().replace("-", "").toLowerCase();

        JsonObject body = new JsonObject();
        body.addProperty("guild_tag", st.guildTag == null ? "K4ZK" : st.guildTag);
        body.addProperty("color", String.format("#%06x", st.cosmeticRgb & 0xFFFFFF));
        body.add("equipped", GSON.toJsonTree(st.equipped));

        HttpRequest req = HttpRequest.newBuilder()
            .uri(URI.create(cleanBase + "/api/cosmetics/" + id))
            .timeout(Duration.ofSeconds(5))
            .header("Content-Type", "application/json")
            .PUT(HttpRequest.BodyPublishers.ofString(GSON.toJson(body)))
            .build();
        CLIENT.sendAsync(req, HttpResponse.BodyHandlers.discarding()).exceptionally(e -> null);
    }

    public static Map<String, String> fetchPlayerCosmetics(String apiUrl, UUID uuid) {
        if (apiUrl == null || apiUrl.isBlank() || uuid == null) {
            return Map.of();
        }
        long now = System.currentTimeMillis();
        long prev = LAST_FETCH.getOrDefault(uuid, 0L);
        if (now - prev > 60_000L) {
            LAST_FETCH.put(uuid, now);
            String cleanBase = apiUrl.trim();
            if (cleanBase.endsWith("/")) cleanBase = cleanBase.substring(0, cleanBase.length() - 1);
            String id = uuid.toString().replace("-", "").toLowerCase();
            HttpRequest req = HttpRequest.newBuilder()
                .uri(URI.create(cleanBase + "/api/cosmetics/" + id))
                .timeout(Duration.ofSeconds(5))
                .GET()
                .build();
            CLIENT.sendAsync(req, HttpResponse.BodyHandlers.ofString())
                .thenAccept(resp -> {
                    if (resp.statusCode() == 200) {
                        try {
                            JsonObject obj = JsonParser.parseString(resp.body()).getAsJsonObject();
                            if (obj.has("equipped") && obj.get("equipped").isJsonObject()) {
                                Map<String, String> eq = new LinkedHashMap<>();
                                JsonObject e = obj.getAsJsonObject("equipped");
                                for (String k : e.keySet()) {
                                    eq.put(k, e.get(k).getAsString());
                                }
                                CACHE.put(uuid, eq);
                            }
                        } catch (Exception ignored) {
                        }
                    }
                })
                .exceptionally(e -> null);
        }
        return CACHE.getOrDefault(uuid, Map.of());
    }
}
