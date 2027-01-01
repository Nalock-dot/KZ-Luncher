package fr.k4zoku.kzclient;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The cosmetics of cosmetics.json, ready to draw. The file is made by tools/build-cosmetics.mjs,
 * and the launcher preview (frontend/cosmetics3d.js) shows the same one.
 */
public final class KzCosmeticModels {
    /** Four corners, the side they face and their color. */
    record Quad(float[] corners, float nx, float ny, float nz, int argb, boolean glow) {}

    /** Quads that move together, with the parts hanging from them. Lengths are in skin pixels. */
    record Part(String anchor, float[] pos, float[] rot, String move, int order, List<Quad> solid, List<Quad> glass, List<Part> children, boolean hasGlass) {}

    private static final Pattern COLOR = Pattern.compile("([#@+])([0-9a-fA-F.]+)(!?)(?:/([0-9.]+))?(!?)");
    private static final int MAX_CACHED = 64;

    private static JsonObject data;
    private static final Map<String, List<Part>> CACHE = new HashMap<>();

    private KzCosmeticModels() {}

    /** Parts of one cosmetic in the chosen color, built the first time they are needed. */
    static List<Part> get(String id, int accentRgb) {
        String key = id + '#' + (accentRgb & 0xFFFFFF);
        List<Part> parts = CACHE.get(key);
        if (parts == null) {
            if (CACHE.size() >= MAX_CACHED) CACHE.clear();
            parts = build(id, accentRgb);
            CACHE.put(key, parts);
        }
        return parts;
    }

    private static List<Part> build(String id, int accent) {
        JsonObject items = data().getAsJsonObject("items");
        List<Part> out = new ArrayList<>();
        if (items != null && items.has(id)) {
            for (JsonElement e : items.getAsJsonArray(id)) out.add(part(e.getAsJsonObject(), accent));
        }
        return out;
    }

    private static JsonObject data() {
        if (data == null) {
            data = new JsonObject();
            try (InputStream in = KzCosmeticModels.class.getResourceAsStream("/assets/kzclient/cosmetics.json")) {
                if (in != null) data = JsonParser.parseReader(new InputStreamReader(in, StandardCharsets.UTF_8)).getAsJsonObject();
            } catch (Exception e) {
                // No cosmetics rather than a crash of the game.
                System.err.println("[KZ-Client] cosmetics.json: " + e);
            }
        }
        return data;
    }

    private static Part part(JsonObject o, int accent) {
        List<Quad> solid = new ArrayList<>();
        List<Quad> glass = new ArrayList<>();
        if (o.has("e")) {
            for (JsonElement e : o.getAsJsonArray("e")) {
                if (e.isJsonArray()) {
                    JsonArray b = e.getAsJsonArray();
                    box(solid, glass, f(b, 0), f(b, 1), f(b, 2), f(b, 3), f(b, 4), f(b, 5), new Color(b.get(6).getAsString(), accent));
                } else {
                    sprite(solid, glass, e.getAsJsonObject(), accent);
                }
            }
        }
        List<Part> children = new ArrayList<>();
        if (o.has("c")) {
            for (JsonElement e : o.getAsJsonArray("c")) children.add(part(e.getAsJsonObject(), accent));
        }
        return new Part(
            o.has("a") ? o.get("a").getAsString() : "",
            vec(o, "p"), vec(o, "r"),
            o.has("m") ? o.get("m").getAsString() : "",
            o.has("k") ? o.get("k").getAsInt() : 0,
            solid, glass, children,
            !glass.isEmpty() || children.stream().anyMatch(Part::hasGlass)
        );
    }

    private static float f(JsonArray a, int i) {
        return a.get(i).getAsFloat();
    }

    private static float[] vec(JsonObject o, String key) {
        if (!o.has(key)) return new float[3];
        JsonArray a = o.getAsJsonArray(key);
        return new float[]{f(a, 0), f(a, 1), f(a, 2)};
    }

    /** "@0.6!/0.8": see tools/build-cosmetics.mjs. */
    private static final class Color {
        final int argb;
        final boolean glow;

        Color(String spec, int accent) {
            Matcher m = COLOR.matcher(spec);
            if (!m.matches()) {
                argb = 0xFFFF00FF;
                glow = false;
                return;
            }
            int rgb;
            if ("#".equals(m.group(1))) {
                rgb = Integer.parseInt(m.group(2), 16);
            } else {
                float t = Float.parseFloat(m.group(2));
                rgb = 0;
                for (int shift = 16; shift >= 0; shift -= 8) {
                    int v = (accent >> shift) & 0xFF;
                    float c = "@".equals(m.group(1)) ? v * t : v + (255 - v) * t;
                    rgb |= Math.max(0, Math.min(255, Math.round(c))) << shift;
                }
            }
            int alpha = m.group(4) == null ? 255 : Math.round(Float.parseFloat(m.group(4)) * 255);
            argb = (alpha << 24) | rgb;
            glow = !m.group(3).isEmpty() || !m.group(5).isEmpty();
        }
    }

    private static void quad(List<Quad> solid, List<Quad> glass, Color c, float nx, float ny, float nz, float... corners) {
        ((c.argb >>> 24) == 255 ? solid : glass).add(new Quad(corners, nx, ny, nz, c.argb, c.glow));
    }

    private static void box(List<Quad> solid, List<Quad> glass, float x, float y, float z, float w, float h, float d, Color c) {
        float x2 = x + w, y2 = y + h, z2 = z + d;
        quad(solid, glass, c, 0, 0, -1, x, y, z, x2, y, z, x2, y2, z, x, y2, z);
        quad(solid, glass, c, 0, 0, 1, x2, y, z2, x, y, z2, x, y2, z2, x2, y2, z2);
        quad(solid, glass, c, -1, 0, 0, x, y, z2, x, y, z, x, y2, z, x, y2, z2);
        quad(solid, glass, c, 1, 0, 0, x2, y, z, x2, y, z2, x2, y2, z2, x2, y2, z);
        quad(solid, glass, c, 0, -1, 0, x, y, z2, x2, y, z2, x2, y, z, x, y, z);
        quad(solid, glass, c, 0, 1, 0, x, y2, z, x2, y2, z, x2, y2, z2, x, y2, z2);
    }

    /** A drawing with some thickness. Cells of the same color share their faces, and hidden sides are left out. */
    private static void sprite(List<Quad> solid, List<Quad> glass, JsonObject e, int accent) {
        JsonObject sp = data().getAsJsonObject("sprites").getAsJsonObject(e.get("s").getAsString());
        JsonArray rows = sp.getAsJsonArray("g");
        int h = rows.size();
        int w = rows.get(0).getAsString().length();
        boolean flip = e.has("f");
        char[][] g = new char[h][w];
        for (int y = 0; y < h; y++) {
            String row = rows.get(y).getAsString();
            for (int x = 0; x < w; x++) g[y][x] = row.charAt(flip ? w - 1 - x : x);
        }
        Map<Character, Color> colors = new HashMap<>();
        for (var entry : sp.getAsJsonObject("pal").entrySet()) {
            colors.put(entry.getKey().charAt(0), new Color(entry.getValue().getAsString(), accent));
        }
        float px = e.get("px").getAsFloat();
        float ox = e.get("x").getAsFloat(), oy = e.get("y").getAsFloat();
        float z = e.get("z").getAsFloat(), z2 = z + e.get("d").getAsFloat();

        boolean[][] done = new boolean[h][w];
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                char ch = g[y][x];
                if (ch == '.' || done[y][x]) continue;
                int cw = 1;
                while (x + cw < w && g[y][x + cw] == ch && !done[y][x + cw]) cw++;
                int rh = 1;
                while (y + rh < h && sameRun(g, done, y + rh, x, cw, ch)) rh++;
                for (int j = y; j < y + rh; j++) java.util.Arrays.fill(done[j], x, x + cw, true);
                float x0 = ox + x * px, x1 = ox + (x + cw) * px, y0 = oy + y * px, y1 = oy + (y + rh) * px;
                Color c = colors.get(ch);
                quad(solid, glass, c, 0, 0, -1, x0, y0, z, x1, y0, z, x1, y1, z, x0, y1, z);
                quad(solid, glass, c, 0, 0, 1, x1, y0, z2, x0, y0, z2, x0, y1, z2, x1, y1, z2);
            }
        }
        // Sides: only where the next cell is empty.
        for (int side : new int[]{-1, 1}) {
            for (int y = 0; y < h; y++) {
                for (int x = 0; x < w; ) {
                    char ch = g[y][x];
                    if (ch == '.' || !empty(g, y + side, x)) { x++; continue; }
                    int from = x;
                    while (x < w && g[y][x] == ch && empty(g, y + side, x)) x++;
                    float x0 = ox + from * px, x1 = ox + x * px, yy = oy + (side < 0 ? y : y + 1) * px;
                    quad(solid, glass, colors.get(ch), 0, side, 0, x0, yy, z2, x1, yy, z2, x1, yy, z, x0, yy, z);
                }
            }
            for (int x = 0; x < w; x++) {
                for (int y = 0; y < h; ) {
                    char ch = g[y][x];
                    if (ch == '.' || !empty(g, y, x + side)) { y++; continue; }
                    int from = y;
                    while (y < h && g[y][x] == ch && empty(g, y, x + side)) y++;
                    float y0 = oy + from * px, y1 = oy + y * px, xx = ox + (side < 0 ? x : x + 1) * px;
                    quad(solid, glass, colors.get(ch), side, 0, 0, xx, y0, z2, xx, y0, z, xx, y1, z, xx, y1, z2);
                }
            }
        }
    }

    private static boolean sameRun(char[][] g, boolean[][] done, int y, int x, int n, char ch) {
        for (int i = x; i < x + n; i++) {
            if (g[y][i] != ch || done[y][i]) return false;
        }
        return true;
    }

    private static boolean empty(char[][] g, int y, int x) {
        return y < 0 || x < 0 || y >= g.length || x >= g[0].length || g[y][x] == '.';
    }
}
