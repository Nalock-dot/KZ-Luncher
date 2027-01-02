package fr.k4zoku.kzclient;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.minecraft.client.Minecraft;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Shared live state synced with KZ-Luncher via config/kz-client-sync.json.
 */
public final class KzState {
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();

    public record ServerEntry(String name, String address) {}
    public record CosmeticOption(String id, String label) {}
    public record Waypoint(String name, int x, int y, int z) {}

    public static final Map<String, List<CosmeticOption>> CATALOG = new LinkedHashMap<>();
    static {
        CATALOG.put("cape", List.of(
            new CosmeticOption("", "Aucune"),
            new CosmeticOption("cape_k4zoku_carbon", "Cape K4ZOKU Carbon"),
            new CosmeticOption("cape_k4zoku_cyber", "Cape K4ZOKU Cyber"),
            new CosmeticOption("cape_k4zoku_royal", "Cape Royale"),
            new CosmeticOption("cape_k4zoku_cozy", "Cape Pastel"),
            new CosmeticOption("cape_k4zoku_eclipse", "Cape Éclipse"),
            new CosmeticOption("cape_flames", "Cape Brasier"),
            new CosmeticOption("cape_sakura", "Cape Sakura")
        ));
        CATALOG.put("wings", List.of(
            new CosmeticOption("", "Aucunes"),
            new CosmeticOption("wings_cyber", "Ailes Cyber K4ZOKU"),
            new CosmeticOption("wings_dragon", "Ailes Dragon"),
            new CosmeticOption("wings_angel", "Ailes Séraphin"),
            new CosmeticOption("wings_phantom", "Ailes Fantôme"),
            new CosmeticOption("wings_butterfly", "Ailes Papillon"),
            new CosmeticOption("wings_phoenix", "Ailes Phénix")
        ));
        CATALOG.put("hat", List.of(
            new CosmeticOption("", "Aucun"),
            new CosmeticOption("hat_crown", "Couronne K4ZOKU"),
            new CosmeticOption("hat_halo", "Halo Céleste"),
            new CosmeticOption("hat_horns", "Cornes Oni"),
            new CosmeticOption("hat_cat_ears", "Oreilles Néko"),
            new CosmeticOption("hat_bandana", "Bandeau K4ZOKU"),
            new CosmeticOption("hat_tophat", "Haut-de-forme"),
            new CosmeticOption("hat_wizard", "Chapeau de Sorcier"),
            new CosmeticOption("hat_headset", "Casque Gamer K4ZOKU"),
            new CosmeticOption("hat_bunny", "Oreilles de Lapin"),
            new CosmeticOption("hat_cap", "Casquette K4ZOKU"),
            new CosmeticOption("hat_viking", "Casque Viking"),
            new CosmeticOption("hat_mushroom", "Chapeau Champignon")
        ));
        CATALOG.put("face", List.of(
            new CosmeticOption("", "Aucun"),
            new CosmeticOption("face_visor", "Visière Cyber"),
            new CosmeticOption("face_shades", "Lunettes Pixel 3D"),
            new CosmeticOption("face_mask", "Masque Tactique KZ"),
            new CosmeticOption("face_blush", "Étoiles Pastel"),
            new CosmeticOption("face_kitsune", "Masque Kitsune"),
            new CosmeticOption("face_hearts", "Lunettes Cœur"),
            new CosmeticOption("face_scouter", "Scouter Cyber")
        ));
        CATALOG.put("outfit", List.of(
            new CosmeticOption("", "Aucun"),
            new CosmeticOption("outfit_hoodie_kz", "Katana K4ZOKU"),
            new CosmeticOption("outfit_jacket_tech", "Épaulettes Cyber"),
            new CosmeticOption("outfit_jersey_esport", "Écharpe K4ZOKU"),
            new CosmeticOption("outfit_backpack", "Sac à dos K4ZOKU"),
            new CosmeticOption("outfit_jetpack", "Jetpack"),
            new CosmeticOption("outfit_twin_blades", "Lames Jumelles"),
            new CosmeticOption("outfit_fox_tail", "Queue de Renard"),
            new CosmeticOption("outfit_guitar", "Guitare Électrique"),
            new CosmeticOption("outfit_shield", "Bouclier K4ZOKU")
        ));
        CATALOG.put("aura", List.of(
            new CosmeticOption("", "Aucune"),
            new CosmeticOption("aura_ring", "Anneau d'Énergie"),
            new CosmeticOption("aura_sparks", "Orbite Voxels"),
            new CosmeticOption("aura_drone", "Drone K4ZOKU"),
            new CosmeticOption("aura_planets", "Système Solaire"),
            new CosmeticOption("aura_notes", "Notes de Musique"),
            new CosmeticOption("aura_flames", "Cercle de Flammes")
        ));
    }

    public static final KzState INSTANCE = new KzState();

    public String theme = "aurora";
    public String themeLabel = "KZ CARBON";
    public int accentRgb = 0x22C55E;
    public int surfaceRgb = 0x141A17;
    public int cosmeticRgb = 0x22C55E;
    public String playerName = "Joueur";
    public String accountUsername = "";
    public String guildTag = "K4ZK";
    public String customStatus = "/K4ZOKU";
    public String status = "online";

    public boolean hudEnabled = true;
    public boolean hudRightSide = true;
    public boolean hudWatermark = true;
    public boolean hudFps = true;
    public boolean hudCps = true;
    public boolean hudCoords = true;
    public boolean hudKeystrokes = true;
    public boolean hudArmor = true;
    public boolean modToggleSprint = true;
    public boolean modPotionHud = true;
    public boolean modZoom = true;
    public boolean modFullbright = false;
    public boolean modFreelook = true;
    public boolean modCustomCrosshair = false;
    public boolean hudWaypoints = true;
    public boolean hudCompass = true;
    public boolean hudClock = false;
    public boolean modAutoGg = false;
    public boolean hudPing = true;
    public boolean hudBiome = false;
    public int hudOpacity = 215;
    public boolean zoomHeld = false;
    public boolean freelookHeld = false;
    public float freelookYaw = 0f;
    public float freelookPitch = 0f;
    public String activeProfile = "Default";
    public String cosmeticsApiUrl = "";
    public final long sessionStartMs = System.currentTimeMillis();

    public final Map<String, String> equipped = new LinkedHashMap<>();
    public final List<ServerEntry> savedServers = new ArrayList<>();
    public final List<Waypoint> waypoints = new ArrayList<>();
    public final Map<String, int[]> hudPositions = new LinkedHashMap<>();
    public final Map<String, Float> hudScales = new LinkedHashMap<>();

    private final Deque<Long> leftClicks = new ArrayDeque<>();
    private final Deque<Long> rightClicks = new ArrayDeque<>();

    private long lastLoadedMtime = -1L;
    private int tickCounter = 0;
    private String toastText = "";
    private long toastUntilMs = 0L;

    private KzState() {
        for (String slot : CATALOG.keySet()) {
            equipped.put(slot, "");
        }
    }

    public Path getSyncPath() {
        Minecraft mc = Minecraft.getInstance();
        return mc.gameDirectory.toPath().resolve("config").resolve("kz-client-sync.json");
    }

    public void showToast(String message) {
        this.toastText = message;
        this.toastUntilMs = System.currentTimeMillis() + 3400L;
    }

    public String getActiveToast() {
        if (toastText.isEmpty() || System.currentTimeMillis() > toastUntilMs) {
            return "";
        }
        return toastText;
    }

    public void recordClick(int button) {
        long now = System.currentTimeMillis();
        if (button == 0) {
            leftClicks.addLast(now);
        } else if (button == 1) {
            rightClicks.addLast(now);
        }
    }

    public int getLeftCps() {
        pruneClicks(leftClicks);
        return leftClicks.size();
    }

    public int getRightCps() {
        pruneClicks(rightClicks);
        return rightClicks.size();
    }

    private void pruneClicks(Deque<Long> deque) {
        long cutoff = System.currentTimeMillis() - 1000L;
        while (!deque.isEmpty() && deque.peekFirst() < cutoff) {
            deque.pollFirst();
        }
    }

    public void onClientTick() {
        tickCounter++;
        if (tickCounter % 20 == 1) {
            reloadIfChanged(false);
        }
    }

    public void reloadIfChanged(boolean force) {
        try {
            Path p = getSyncPath();
            if (!Files.exists(p)) {
                return;
            }
            long mtime = Files.getLastModifiedTime(p).toMillis();
            if (!force && mtime == lastLoadedMtime) {
                return;
            }
            lastLoadedMtime = mtime;
            String raw = Files.readString(p, StandardCharsets.UTF_8);
            JsonObject root = JsonParser.parseString(raw).getAsJsonObject();

            if (root.has("theme")) theme = root.get("theme").getAsString();
            if (root.has("theme_label")) themeLabel = root.get("theme_label").getAsString();
            if (root.has("accent_hex")) accentRgb = parseHexColor(root.get("accent_hex").getAsString(), 0x22C55E);
            if (root.has("surface_hex")) surfaceRgb = parseHexColor(root.get("surface_hex").getAsString(), 0x141A17);
            if (root.has("player_name")) playerName = root.get("player_name").getAsString();
            if (root.has("account_username")) accountUsername = root.get("account_username").getAsString();
            if (root.has("guild_tag")) guildTag = root.get("guild_tag").getAsString();
            if (root.has("custom_status")) customStatus = root.get("custom_status").getAsString();
            if (root.has("status")) status = root.get("status").getAsString();

            if (root.has("cosmetics") && root.get("cosmetics").isJsonObject()) {
                JsonObject cos = root.getAsJsonObject("cosmetics");
                if (cos.has("color")) {
                    cosmeticRgb = parseHexColor(cos.get("color").getAsString(), accentRgb);
                }
                if (cos.has("equipped") && cos.get("equipped").isJsonObject()) {
                    JsonObject eq = cos.getAsJsonObject("equipped");
                    for (String slot : CATALOG.keySet()) {
                        equipped.put(slot, eq.has(slot) && !eq.get(slot).isJsonNull() ? eq.get(slot).getAsString() : "");
                    }
                }
            }

            if (root.has("hud") && root.get("hud").isJsonObject()) {
                JsonObject hud = root.getAsJsonObject("hud");
                if (hud.has("enabled")) hudEnabled = hud.get("enabled").getAsBoolean();
                if (hud.has("right_side")) hudRightSide = hud.get("right_side").getAsBoolean();
                if (hud.has("watermark")) hudWatermark = hud.get("watermark").getAsBoolean();
                if (hud.has("fps")) hudFps = hud.get("fps").getAsBoolean();
                if (hud.has("cps")) hudCps = hud.get("cps").getAsBoolean();
                if (hud.has("coords")) hudCoords = hud.get("coords").getAsBoolean();
                if (hud.has("keystrokes")) hudKeystrokes = hud.get("keystrokes").getAsBoolean();
                if (hud.has("armor")) hudArmor = hud.get("armor").getAsBoolean();
                if (hud.has("toggle_sprint")) modToggleSprint = hud.get("toggle_sprint").getAsBoolean();
                if (hud.has("potion_hud")) modPotionHud = hud.get("potion_hud").getAsBoolean();
                if (hud.has("zoom")) modZoom = hud.get("zoom").getAsBoolean();
                if (hud.has("fullbright")) modFullbright = hud.get("fullbright").getAsBoolean();
                if (hud.has("freelook")) modFreelook = hud.get("freelook").getAsBoolean();
                if (hud.has("custom_crosshair")) modCustomCrosshair = hud.get("custom_crosshair").getAsBoolean();
                if (hud.has("waypoints_hud")) hudWaypoints = hud.get("waypoints_hud").getAsBoolean();
                if (hud.has("compass")) hudCompass = hud.get("compass").getAsBoolean();
                if (hud.has("clock")) hudClock = hud.get("clock").getAsBoolean();
                if (hud.has("auto_gg")) modAutoGg = hud.get("auto_gg").getAsBoolean();
                if (hud.has("opacity")) hudOpacity = Math.max(80, Math.min(255, hud.get("opacity").getAsInt()));
                if (hud.has("ping")) hudPing = hud.get("ping").getAsBoolean();
                if (hud.has("biome")) hudBiome = hud.get("biome").getAsBoolean();
                if (hud.has("profile")) activeProfile = hud.get("profile").getAsString();
                if (hud.has("scales") && hud.get("scales").isJsonObject()) {
                    hudScales.clear();
                    JsonObject scObj = hud.getAsJsonObject("scales");
                    for (String k : scObj.keySet()) {
                        float v = scObj.get(k).getAsFloat();
                        hudScales.put(k, Math.max(0.6f, Math.min(1.8f, v)));
                    }
                }
                if (hud.has("positions") && hud.get("positions").isJsonObject()) {
                    hudPositions.clear();
                    JsonObject posObj = hud.getAsJsonObject("positions");
                    for (String k : posObj.keySet()) {
                        if (posObj.get(k).isJsonArray() && posObj.getAsJsonArray(k).size() >= 2) {
                            JsonArray a = posObj.getAsJsonArray(k);
                            hudPositions.put(k, new int[]{a.get(0).getAsInt(), a.get(1).getAsInt()});
                        }
                    }
                }
            }
            if (root.has("cosmetics_api_url")) {
                cosmeticsApiUrl = root.get("cosmetics_api_url").getAsString();
            }
            if (root.has("waypoints") && root.get("waypoints").isJsonArray()) {
                waypoints.clear();
                for (JsonElement el : root.getAsJsonArray("waypoints")) {
                    if (el.isJsonObject()) {
                        JsonObject w = el.getAsJsonObject();
                        String wn = w.has("name") ? w.get("name").getAsString() : "WP";
                        int wx = w.has("x") ? w.get("x").getAsInt() : 0;
                        int wy = w.has("y") ? w.get("y").getAsInt() : 64;
                        int wz = w.has("z") ? w.get("z").getAsInt() : 0;
                        waypoints.add(new Waypoint(wn, wx, wy, wz));
                    }
                }
            }

            savedServers.clear();
            if (root.has("saved_servers") && root.get("saved_servers").isJsonArray()) {
                for (JsonElement el : root.getAsJsonArray("saved_servers")) {
                    if (el.isJsonObject()) {
                        JsonObject s = el.getAsJsonObject();
                        String n = s.has("name") ? s.get("name").getAsString() : "Serveur";
                        String a = s.has("address") ? s.get("address").getAsString() : "";
                        if (!a.isBlank()) {
                            savedServers.add(new ServerEntry(n, a));
                        }
                    }
                }
            }

            if (root.has("live_commands_queue") && root.get("live_commands_queue").isJsonArray()) {
                JsonArray queue = root.getAsJsonArray("live_commands_queue");
                if (!queue.isEmpty() && Minecraft.getInstance().getSingleplayerServer() != null) {
                    int executed = KzLiveSoloActions.drainQueue(queue);
                    root.add("live_commands_queue", new JsonArray());
                    Files.writeString(p, GSON.toJson(root), StandardCharsets.UTF_8);
                    lastLoadedMtime = Files.getLastModifiedTime(p).toMillis();
                    if (executed > 0) {
                        showToast("KZ-Luncher : " + executed + " action(s) appliquée(s) en direct !");
                    }
                }
            }
        } catch (Exception ignored) {
        }
    }

    public void saveToDisk() {
        try {
            Path p = getSyncPath();
            Files.createDirectories(p.getParent());
            JsonObject root = new JsonObject();
            if (Files.exists(p)) {
                try {
                    root = JsonParser.parseString(Files.readString(p, StandardCharsets.UTF_8)).getAsJsonObject();
                } catch (Exception ignored) {
                    root = new JsonObject();
                }
            }
            root.addProperty("theme", theme);
            root.addProperty("theme_label", themeLabel);
            root.addProperty("accent_hex", String.format("#%06x", accentRgb & 0xFFFFFF));
            root.addProperty("surface_hex", String.format("#%06x", surfaceRgb & 0xFFFFFF));

            JsonObject cos = root.has("cosmetics") && root.get("cosmetics").isJsonObject()
                ? root.getAsJsonObject("cosmetics") : new JsonObject();
            cos.addProperty("color", String.format("#%06x", cosmeticRgb & 0xFFFFFF));
            JsonObject eq = new JsonObject();
            for (var entry : equipped.entrySet()) {
                eq.addProperty(entry.getKey(), entry.getValue());
            }
            cos.add("equipped", eq);
            root.add("cosmetics", cos);

            JsonObject hud = new JsonObject();
            hud.addProperty("enabled", hudEnabled);
            hud.addProperty("right_side", hudRightSide);
            hud.addProperty("watermark", hudWatermark);
            hud.addProperty("fps", hudFps);
            hud.addProperty("cps", hudCps);
            hud.addProperty("coords", hudCoords);
            hud.addProperty("keystrokes", hudKeystrokes);
            hud.addProperty("armor", hudArmor);
            hud.addProperty("toggle_sprint", modToggleSprint);
            hud.addProperty("potion_hud", modPotionHud);
            hud.addProperty("zoom", modZoom);
            hud.addProperty("fullbright", modFullbright);
            hud.addProperty("freelook", modFreelook);
            hud.addProperty("custom_crosshair", modCustomCrosshair);
            hud.addProperty("waypoints_hud", hudWaypoints);
            hud.addProperty("compass", hudCompass);
            hud.addProperty("clock", hudClock);
            hud.addProperty("auto_gg", modAutoGg);
            hud.addProperty("opacity", hudOpacity);
            hud.addProperty("ping", hudPing);
            hud.addProperty("biome", hudBiome);
            hud.addProperty("profile", activeProfile);
            JsonObject scObj = new JsonObject();
            for (var se : hudScales.entrySet()) {
                scObj.addProperty(se.getKey(), se.getValue());
            }
            hud.add("scales", scObj);
            JsonObject posObj = new JsonObject();
            for (var pe : hudPositions.entrySet()) {
                JsonArray arr = new JsonArray();
                arr.add(pe.getValue()[0]);
                arr.add(pe.getValue()[1]);
                posObj.add(pe.getKey(), arr);
            }
            hud.add("positions", posObj);
            JsonArray wpArr = new JsonArray();
            for (Waypoint w : waypoints) {
                JsonObject wo = new JsonObject();
                wo.addProperty("name", w.name());
                wo.addProperty("x", w.x());
                wo.addProperty("y", w.y());
                wo.addProperty("z", w.z());
                wpArr.add(wo);
            }
            root.add("waypoints", wpArr);
            root.add("hud", hud);

            Files.writeString(p, GSON.toJson(root), StandardCharsets.UTF_8);
            lastLoadedMtime = Files.getLastModifiedTime(p).toMillis();
            if (!cosmeticsApiUrl.isBlank() && Minecraft.getInstance().getUser().getProfileId() != null) {
                KzCosmeticsSync.pushLocalCosmetics(this, Minecraft.getInstance().getUser().getProfileId());
            }
        } catch (Exception ignored) {
        }
    }

    public void cycleCosmetic(String slot) {
        List<CosmeticOption> opts = CATALOG.get(slot);
        if (opts == null || opts.isEmpty()) return;
        String cur = equipped.getOrDefault(slot, "");
        int idx = 0;
        for (int i = 0; i < opts.size(); i++) {
            if (opts.get(i).id().equals(cur)) {
                idx = (i + 1) % opts.size();
                break;
            }
        }
        equipped.put(slot, opts.get(idx).id());
        saveToDisk();
    }

    public String getCosmeticLabel(String slot) {
        String cur = equipped.getOrDefault(slot, "");
        List<CosmeticOption> opts = CATALOG.get(slot);
        if (opts != null) {
            for (CosmeticOption opt : opts) {
                if (opt.id().equals(cur)) return opt.label();
            }
        }
        return cur.isEmpty() ? "Aucun" : cur;
    }

    public void applyThemePreset(String key, String label, int accent, int surface) {
        this.theme = key;
        this.themeLabel = label;
        this.accentRgb = accent;
        this.surfaceRgb = surface;
        this.cosmeticRgb = accent;
        saveToDisk();
    }

    public static int parseHexColor(String hex, int fallback) {
        if (hex == null) return fallback;
        String clean = hex.trim().replace("#", "");
        if (clean.length() != 6) return fallback;
        try {
            return Integer.parseInt(clean, 16) & 0xFFFFFF;
        } catch (NumberFormatException e) {
            return fallback;
        }
    }

    public static int argb(int alpha, int rgb) {
        return ((alpha & 0xFF) << 24) | (rgb & 0xFFFFFF);
    }

    public int accent(int alpha) {
        return argb(alpha, accentRgb);
    }

    public int surface(int alpha) {
        return argb(alpha, surfaceRgb);
    }
}
