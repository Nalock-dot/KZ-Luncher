package fr.k4zoku.kzclient;

import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.resources.ResourceLocation;

import java.util.HashMap;
import java.util.Map;

/**
 * Exact 1:1 port of skin3d.js pixel-art procedural textures (Capes 20x32, Crown 16x6, Shades 16x4).
 */
public final class KzDynamicTextures {
    private static final Map<String, ResourceLocation> CACHE = new HashMap<>();

    private KzDynamicTextures() {}

    public static ResourceLocation getCapeTexture(String capeId, int accentRgb) {
        String key = "cape_" + capeId + "_" + String.format("%06x", accentRgb & 0xFFFFFF);
        ResourceLocation cached = CACHE.get(key);
        if (cached != null) return cached;

        NativeImage img = new NativeImage(20, 32, true);
        int accent = 0xFF000000 | (accentRgb & 0xFFFFFF);
        int dark = shade(accentRgb, 0.55f);
        int bright = shade(accentRgb, 1.30f);

        if ("cape_k4zoku_cozy".equals(capeId)) {
            for (int y = 0; y < 32; y++) {
                float t = y / 31.0f;
                int col = t < 0.55f
                    ? lerpColor(0x3B2345, 0xF9A8D4, t / 0.55f)
                    : lerpColor(0xF9A8D4, 0x93C5FD, (t - 0.55f) / 0.45f);
                fillRect(img, 0, y, 20, 1, col);
            }
            int[][] stars = {{4, 6}, {14, 9}, {7, 16}, {15, 22}, {5, 25}, {10, 12}};
            for (int[] s : stars) {
                fillRect(img, s[0], s[1], 2, 2, 0xFFFFF1F7);
            }
            // Subtle inner light border
            fillRect(img, 0, 0, 20, 1, 0xFFFCE7F3);
            fillRect(img, 0, 31, 20, 1, 0xFFDBEAFE);
            fillRect(img, 0, 0, 1, 32, 0xFFFCE7F3);
            fillRect(img, 19, 0, 1, 32, 0xFFFCE7F3);
        } else {
            int base = "cape_k4zoku_royal".equals(capeId) ? 0xFF161224 : 0xFF11131A;
            fillRect(img, 0, 0, 20, 32, base);

            if ("cape_k4zoku_royal".equals(capeId)) {
                fillRect(img, 0, 0, 20, 2, 0xFFF59E0B);
                fillRect(img, 0, 30, 20, 2, 0xFFF59E0B);
                fillRect(img, 0, 0, 2, 32, 0xFFF59E0B);
                fillRect(img, 18, 0, 2, 32, 0xFFF59E0B);
                // Pixel Crown (exact skin3d.js coordinates)
                fillRect(img, 5, 13, 10, 5, 0xFFFBBF24);
                fillRect(img, 5, 10, 2, 3, 0xFFFBBF24);
                fillRect(img, 9, 9, 2, 4, 0xFFFBBF24);
                fillRect(img, 13, 10, 2, 3, 0xFFFBBF24);
                fillRect(img, 9, 15, 2, 2, accent);
            } else if ("cape_k4zoku_cyber".equals(capeId)) {
                for (int y = 2; y < 30; y += 6) {
                    fillRect(img, 2, y, 16, 1, dark);
                }
                fillRect(img, 0, 0, 20, 2, accent);
                fillRect(img, 0, 30, 20, 2, accent);
                fillRect(img, 4, 9, 3, 14, accent);
                fillRect(img, 7, 14, 2, 4, accent);
                fillRect(img, 9, 12, 3, 3, accent);
                fillRect(img, 12, 9, 3, 3, accent);
                fillRect(img, 9, 17, 3, 3, accent);
                fillRect(img, 12, 20, 3, 3, accent);
            } else if ("cape_k4zoku_eclipse".equals(capeId)) {
                fillRect(img, 2, 2, 16, 28, dark);
                fillRect(img, 4, 6, 12, 20, 0xFF090A0F);
                fillRect(img, 6, 10, 8, 12, accent);
                fillRect(img, 8, 12, 4, 8, 0xFF090A0F);
                fillRect(img, 5, 9, 3, 2, bright);
                fillRect(img, 12, 21, 3, 2, bright);
            } else {
                // cape_k4zoku_carbon (signature white + accent K)
                fillRect(img, 1, 1, 18, 30, 0xFF1C202B);
                fillRect(img, 2, 2, 16, 28, 0xFF11131A);
                fillRect(img, 2, 28, 16, 2, accent);
                // Crisp white K stem & lower leg
                fillRect(img, 5, 9, 3, 14, 0xFFF3F4F6);
                fillRect(img, 8, 15, 2, 3, 0xFFF3F4F6);
                fillRect(img, 10, 17, 2, 3, 0xFFF3F4F6);
                fillRect(img, 12, 20, 3, 3, 0xFFF3F4F6);
                // Signature accent upper slash
                fillRect(img, 8, 13, 2, 2, accent);
                fillRect(img, 10, 11, 2, 2, accent);
                fillRect(img, 12, 9, 3, 2, accent);
            }
        }

        return register(key, img);
    }

    public static ResourceLocation getCrownTexture(int accentRgb) {
        String key = "crown_" + String.format("%06x", accentRgb & 0xFFFFFF);
        ResourceLocation cached = CACHE.get(key);
        if (cached != null) return cached;

        NativeImage img = new NativeImage(16, 6, true);
        fillRect(img, 0, 0, 16, 6, 0x00000000);
        fillRect(img, 0, 3, 16, 3, 0xFFF59E0B);
        fillRect(img, 0, 2, 16, 1, 0xFFFBBF24);
        fillRect(img, 1, 0, 2, 2, 0xFFFBBF24);
        fillRect(img, 7, 0, 2, 2, 0xFFFBBF24);
        fillRect(img, 13, 0, 2, 2, 0xFFFBBF24);
        fillRect(img, 7, 3, 2, 2, 0xFF000000 | (accentRgb & 0xFFFFFF));
        fillRect(img, 2, 4, 1, 1, 0xFFFEF3C7);
        fillRect(img, 13, 4, 1, 1, 0xFFFEF3C7);
        return register(key, img);
    }

    public static ResourceLocation getShadesTexture() {
        String key = "shades_pixel";
        ResourceLocation cached = CACHE.get(key);
        if (cached != null) return cached;

        NativeImage img = new NativeImage(16, 4, true);
        fillRect(img, 0, 0, 16, 4, 0x00000000);
        fillRect(img, 0, 0, 16, 2, 0xFF0B0D12);
        fillRect(img, 1, 2, 5, 2, 0xFF0B0D12);
        fillRect(img, 10, 2, 5, 2, 0xFF0B0D12);
        fillRect(img, 2, 1, 2, 1, 0xFFF8FAFC);
        fillRect(img, 11, 1, 2, 1, 0xFFF8FAFC);
        return register(key, img);
    }

    public static int shade(int rgb, float factor) {
        int r = Math.min(255, Math.max(0, Math.round(((rgb >> 16) & 0xFF) * factor)));
        int g = Math.min(255, Math.max(0, Math.round(((rgb >> 8) & 0xFF) * factor)));
        int b = Math.min(255, Math.max(0, Math.round((rgb & 0xFF) * factor)));
        return 0xFF000000 | (r << 16) | (g << 8) | b;
    }

    private static int lerpColor(int c1, int c2, float t) {
        t = Math.max(0f, Math.min(1f, t));
        int r = Math.round(((c1 >> 16) & 0xFF) * (1 - t) + ((c2 >> 16) & 0xFF) * t);
        int g = Math.round(((c1 >> 8) & 0xFF) * (1 - t) + ((c2 >> 8) & 0xFF) * t);
        int b = Math.round((c1 & 0xFF) * (1 - t) + (c2 & 0xFF) * t);
        return 0xFF000000 | (r << 16) | (g << 8) | b;
    }

    private static void fillRect(NativeImage img, int x, int y, int w, int h, int argb) {
        int x2 = Math.min(img.getWidth(), x + w);
        int y2 = Math.min(img.getHeight(), y + h);
        for (int py = Math.max(0, y); py < y2; py++) {
            for (int px = Math.max(0, x); px < x2; px++) {
                img.setPixel(px, py, argb);
            }
        }
    }

    private static ResourceLocation register(String key, NativeImage img) {
        DynamicTexture dyn = new DynamicTexture(img);
        ResourceLocation loc = ResourceLocation.fromNamespaceAndPath("kzclient", "dynamic/" + key);
        Minecraft.getInstance().getTextureManager().register(loc, dyn);
        CACHE.put(key, loc);
        return loc;
    }
}
