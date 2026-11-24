package fr.k4zoku.kzclient;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.math.Axis;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.PlayerModel;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.client.renderer.entity.RenderLayerParent;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.client.renderer.entity.state.PlayerRenderState;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.resources.ResourceLocation;
import org.joml.Matrix4f;

/**
 * Separate 3D voxel cosmetics renderer for K4ZOKU (Capes, Wings, Hats, Face, Back/Style, Auras).
 * Uses a textured white entity layer so it renders cleanly in Vanilla, Sodium, AND Iris Shaders.
 */
public final class KzCosmeticsLayer extends RenderLayer<PlayerRenderState, PlayerModel> {
    private static final ResourceLocation WHITE_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/entity/white.png"
    );
    private static final int FULLBRIGHT = 0xF000F0;

    public KzCosmeticsLayer(RenderLayerParent<PlayerRenderState, PlayerModel> parent) {
        super(parent);
    }

    @Override
    public void render(
        PoseStack pose,
        MultiBufferSource buffers,
        int packedLight,
        PlayerRenderState state,
        float yRot,
        float xRot
    ) {
        if (state.isInvisible || state.isSpectator) {
            return;
        }
        String myName = Minecraft.getInstance().getUser().getName();
        if (state.name != null && !state.name.equalsIgnoreCase(myName)
            && !state.name.equalsIgnoreCase(KzState.INSTANCE.accountUsername)) {
            return;
        }

        KzState st = KzState.INSTANCE;
        String cape = st.equipped.getOrDefault("cape", "");
        String wings = st.equipped.getOrDefault("wings", "");
        String hat = st.equipped.getOrDefault("hat", "");
        String face = st.equipped.getOrDefault("face", "");
        String outfit = st.equipped.getOrDefault("outfit", "");
        String aura = st.equipped.getOrDefault("aura", "");

        if (cape.isEmpty() && wings.isEmpty() && hat.isEmpty() && face.isEmpty() && outfit.isEmpty() && aura.isEmpty()) {
            return;
        }

        VertexConsumer vc = buffers.getBuffer(RenderType.entityTranslucent(WHITE_TEX));
        int accent = 0xFF000000 | (st.cosmeticRgb & 0xFFFFFF);
        float age = state.ageInTicks;

        // 1. HEAD-ANCHORED COSMETICS (Hat & Face)
        if (!hat.isEmpty() || !face.isEmpty()) {
            pose.pushPose();
            this.getParentModel().head.translateAndRotate(pose);
            if (!hat.isEmpty()) {
                renderHat(pose, vc, packedLight, hat, accent, age);
            }
            if (!face.isEmpty()) {
                renderFace(pose, vc, packedLight, face, accent, age);
            }
            pose.popPose();
        }

        // 2. BODY-ANCHORED COSMETICS (Cape, Wings, Katana, Scarf)
        if (!cape.isEmpty() || !wings.isEmpty() || "outfit_hoodie_kz".equals(outfit) || "outfit_jersey_esport".equals(outfit)) {
            pose.pushPose();
            this.getParentModel().body.translateAndRotate(pose);
            if (!cape.isEmpty()) {
                renderCape(pose, vc, packedLight, state, cape, accent, age);
            }
            if (!wings.isEmpty()) {
                renderWings(pose, vc, packedLight, wings, accent, age);
            }
            if ("outfit_hoodie_kz".equals(outfit)) {
                renderKatana(pose, vc, packedLight, accent);
            } else if ("outfit_jersey_esport".equals(outfit)) {
                renderScarf(pose, vc, packedLight, accent, age);
            }
            pose.popPose();
        }

        // 3. ARM-ANCHORED CYBER SHOULDER PADS
        if ("outfit_jacket_tech".equals(outfit)) {
            pose.pushPose();
            this.getParentModel().leftArm.translateAndRotate(pose);
            box(pose, vc, -0.08f, -0.17f, -0.16f, 0.22f, 0.08f, 0.32f, 0xFF161A24, packedLight);
            box(pose, vc, -0.07f, -0.18f, -0.04f, 0.23f, 0.03f, 0.08f, accent, FULLBRIGHT);
            pose.popPose();

            pose.pushPose();
            this.getParentModel().rightArm.translateAndRotate(pose);
            box(pose, vc, -0.14f, -0.17f, -0.16f, 0.22f, 0.08f, 0.32f, 0xFF161A24, packedLight);
            box(pose, vc, -0.16f, -0.18f, -0.04f, 0.23f, 0.03f, 0.08f, accent, FULLBRIGHT);
            pose.popPose();
        }

        // 4. AURAS (Feet Ring / Orbiting Voxels)
        if (!aura.isEmpty()) {
            renderAura(pose, vc, aura, accent, age);
        }
    }

    private static void renderHat(PoseStack pose, VertexConsumer vc, int light, String hat, int accent, float age) {
        switch (hat) {
            case "hat_crown" -> {
                int gold = 0xFFF59E0B;
                int darkGold = 0xFFB45309;
                box(pose, vc, -0.27f, -0.56f, -0.27f, 0.54f, 0.07f, 0.54f, darkGold, light);
                box(pose, vc, -0.27f, -0.64f, -0.27f, 0.10f, 0.08f, 0.06f, gold, FULLBRIGHT);
                box(pose, vc, 0.17f, -0.64f, -0.27f, 0.10f, 0.08f, 0.06f, gold, FULLBRIGHT);
                box(pose, vc, -0.06f, -0.67f, -0.27f, 0.12f, 0.11f, 0.06f, gold, FULLBRIGHT);
                box(pose, vc, -0.04f, -0.61f, -0.29f, 0.08f, 0.05f, 0.03f, accent, FULLBRIGHT);
            }
            case "hat_halo" -> {
                float bob = (float) Math.sin(age * 0.10f) * 0.03f;
                pose.pushPose();
                pose.translate(0.0f, -0.70f + bob, 0.0f);
                pose.mulPose(Axis.YP.rotationDegrees((age * 2.5f) % 360.0f));
                box(pose, vc, -0.22f, 0.0f, -0.22f, 0.44f, 0.035f, 0.045f, accent, FULLBRIGHT);
                box(pose, vc, -0.22f, 0.0f, 0.175f, 0.44f, 0.035f, 0.045f, accent, FULLBRIGHT);
                box(pose, vc, -0.22f, 0.0f, -0.175f, 0.045f, 0.035f, 0.35f, accent, FULLBRIGHT);
                box(pose, vc, 0.175f, 0.0f, -0.175f, 0.045f, 0.035f, 0.35f, accent, FULLBRIGHT);
                pose.popPose();
            }
            case "hat_horns" -> {
                box(pose, vc, -0.28f, -0.56f, -0.12f, 0.08f, 0.10f, 0.08f, 0xFF18181B, light);
                box(pose, vc, -0.32f, -0.66f, -0.16f, 0.07f, 0.11f, 0.07f, accent, FULLBRIGHT);
                box(pose, vc, 0.20f, -0.56f, -0.12f, 0.08f, 0.10f, 0.08f, 0xFF18181B, light);
                box(pose, vc, 0.25f, -0.66f, -0.16f, 0.07f, 0.11f, 0.07f, accent, FULLBRIGHT);
            }
            case "hat_cat_ears" -> {
                box(pose, vc, -0.24f, -0.62f, -0.06f, 0.13f, 0.12f, 0.08f, 0xFF1F222B, light);
                box(pose, vc, -0.21f, -0.59f, -0.07f, 0.07f, 0.08f, 0.03f, accent, FULLBRIGHT);
                box(pose, vc, 0.11f, -0.62f, -0.06f, 0.13f, 0.12f, 0.08f, 0xFF1F222B, light);
                box(pose, vc, 0.14f, -0.59f, -0.07f, 0.07f, 0.08f, 0.03f, accent, FULLBRIGHT);
            }
            case "hat_bandana" -> {
                box(pose, vc, -0.265f, -0.38f, -0.265f, 0.53f, 0.075f, 0.53f, 0xFF14171F, light);
                box(pose, vc, -0.09f, -0.375f, -0.28f, 0.18f, 0.065f, 0.025f, accent, FULLBRIGHT);
                float sway = (float) Math.sin(age * 0.14f) * 6.0f;
                pose.pushPose();
                pose.translate(0.0f, -0.34f, 0.27f);
                pose.mulPose(Axis.XP.rotationDegrees(18.0f + sway));
                box(pose, vc, -0.08f, 0.0f, 0.0f, 0.05f, 0.22f, 0.025f, accent, FULLBRIGHT);
                box(pose, vc, 0.03f, 0.0f, 0.0f, 0.05f, 0.19f, 0.025f, 0xFF1E2430, light);
                pose.popPose();
            }
            default -> {}
        }
    }

    private static void renderFace(PoseStack pose, VertexConsumer vc, int light, String face, int accent, float age) {
        switch (face) {
            case "face_visor" -> {
                int glass = (0xB8 << 24) | (accent & 0xFFFFFF);
                box(pose, vc, -0.26f, -0.30f, -0.29f, 0.52f, 0.11f, 0.03f, glass, FULLBRIGHT);
                box(pose, vc, -0.275f, -0.29f, -0.26f, 0.03f, 0.09f, 0.22f, 0xFF181B24, light);
                box(pose, vc, 0.245f, -0.29f, -0.26f, 0.03f, 0.09f, 0.22f, 0xFF181B24, light);
            }
            case "face_shades" -> {
                box(pose, vc, -0.24f, -0.29f, -0.29f, 0.19f, 0.09f, 0.03f, 0xFF090A0F, light);
                box(pose, vc, 0.05f, -0.29f, -0.29f, 0.19f, 0.09f, 0.03f, 0xFF090A0F, light);
                box(pose, vc, -0.25f, -0.30f, -0.285f, 0.50f, 0.025f, 0.025f, accent, FULLBRIGHT);
            }
            case "face_mask" -> {
                box(pose, vc, -0.255f, -0.18f, -0.28f, 0.51f, 0.18f, 0.12f, 0xFF13161E, light);
                box(pose, vc, -0.16f, -0.11f, -0.29f, 0.32f, 0.03f, 0.02f, accent, FULLBRIGHT);
            }
            case "face_blush" -> {
                float bob = (float) Math.sin(age * 0.12f) * 0.02f;
                box(pose, vc, -0.31f, -0.19f + bob, -0.24f, 0.05f, 0.05f, 0.05f, 0xFFF9A8D4, FULLBRIGHT);
                box(pose, vc, 0.26f, -0.19f - bob, -0.24f, 0.05f, 0.05f, 0.05f, 0xFF93C5FD, FULLBRIGHT);
            }
            default -> {}
        }
    }

    private static void renderCape(
        PoseStack pose,
        VertexConsumer vc,
        int light,
        PlayerRenderState state,
        String cape,
        int accent,
        float age
    ) {
        pose.pushPose();
        pose.translate(0.0f, 0.02f, 0.145f);
        float swing = Math.max(8.0f, Math.min(58.0f, 12.0f + state.capeLean * 0.45f + (float) Math.sin(age * 0.09f) * 3.0f));
        pose.mulPose(Axis.XP.rotationDegrees(swing));

        int baseCol = switch (cape) {
            case "cape_k4zoku_royal" -> 0xFF1F1630;
            case "cape_k4zoku_cozy" -> 0xFF2E1E3A;
            case "cape_k4zoku_cyber" -> 0xFF0E1728;
            default -> 0xFF11141B;
        };
        int trimCol = "cape_k4zoku_royal".equals(cape) ? 0xFFF59E0B : accent;

        // Cape main cloth
        box(pose, vc, -0.31f, 0.0f, 0.0f, 0.62f, 0.96f, 0.045f, baseCol, light);
        // Bottom & side neon trim
        box(pose, vc, -0.31f, 0.91f, -0.005f, 0.62f, 0.05f, 0.055f, trimCol, FULLBRIGHT);
        // Geometric 'K' emblem in center of cape
        box(pose, vc, -0.12f, 0.26f, 0.04f, 0.055f, 0.36f, 0.015f, trimCol, FULLBRIGHT);
        box(pose, vc, -0.05f, 0.40f, 0.04f, 0.08f, 0.07f, 0.015f, trimCol, FULLBRIGHT);
        box(pose, vc, 0.03f, 0.27f, 0.04f, 0.065f, 0.13f, 0.015f, trimCol, FULLBRIGHT);
        box(pose, vc, 0.03f, 0.47f, 0.04f, 0.065f, 0.15f, 0.015f, trimCol, FULLBRIGHT);
        pose.popPose();
    }

    private static void renderWings(PoseStack pose, VertexConsumer vc, int light, String wings, int accent, float age) {
        float flap = 22.0f + (float) Math.sin(age * 0.13f) * 11.0f;
        int frameCol = "wings_angel".equals(wings) ? 0xFFF8FAFC : 0xFF161922;
        int bladeCol = switch (wings) {
            case "wings_angel" -> (0xD8 << 24) | 0xE0F2FE;
            case "wings_phantom" -> (0xCC << 24) | (accent & 0xFFFFFF);
            default -> (0xDC << 24) | (accent & 0xFFFFFF);
        };

        for (int side : new int[]{-1, 1}) {
            pose.pushPose();
            pose.translate(side * 0.08f, 0.12f, 0.14f);
            // Rotate wings backward away from body
            pose.mulPose(Axis.YP.rotationDegrees(side * (-flap)));
            pose.mulPose(Axis.ZP.rotationDegrees(side * -8.0f));

            float dir = side;
            // Upper wing spar
            box(pose, vc, dir > 0 ? 0.0f : -0.62f, -0.08f, 0.0f, 0.62f, 0.07f, 0.045f, frameCol, light);
            // Glowing feather/energy blades
            box(pose, vc, dir > 0 ? 0.08f : -0.58f, -0.01f, 0.005f, 0.50f, 0.16f, 0.03f, bladeCol, FULLBRIGHT);
            box(pose, vc, dir > 0 ? 0.16f : -0.50f, 0.15f, 0.005f, 0.34f, 0.15f, 0.03f, bladeCol, FULLBRIGHT);
            box(pose, vc, dir > 0 ? 0.24f : -0.40f, 0.30f, 0.005f, 0.16f, 0.12f, 0.03f, bladeCol, FULLBRIGHT);
            pose.popPose();
        }
    }

    private static void renderKatana(PoseStack pose, VertexConsumer vc, int light, int accent) {
        pose.pushPose();
        pose.translate(0.0f, 0.32f, 0.155f);
        pose.mulPose(Axis.ZP.rotationDegrees(-36.0f));
        // Saya (scabbard)
        box(pose, vc, -0.035f, -0.42f, 0.0f, 0.07f, 0.86f, 0.045f, 0xFF11131A, light);
        // Glowing Tsuba (guard)
        box(pose, vc, -0.085f, -0.45f, -0.015f, 0.17f, 0.035f, 0.075f, accent, FULLBRIGHT);
        // Tsuka (hilt)
        box(pose, vc, -0.03f, -0.67f, 0.005f, 0.06f, 0.22f, 0.035f, 0xFF272B38, light);
        box(pose, vc, -0.035f, -0.69f, 0.0f, 0.07f, 0.03f, 0.045f, accent, FULLBRIGHT);
        pose.popPose();
    }

    private static void renderScarf(PoseStack pose, VertexConsumer vc, int light, int accent, float age) {
        box(pose, vc, -0.28f, -0.03f, -0.16f, 0.56f, 0.11f, 0.32f, accent, light);
        pose.pushPose();
        pose.translate(0.10f, 0.06f, 0.15f);
        pose.mulPose(Axis.XP.rotationDegrees(14.0f + (float) Math.sin(age * 0.11f) * 6.0f));
        box(pose, vc, -0.06f, 0.0f, 0.0f, 0.13f, 0.44f, 0.035f, accent, light);
        box(pose, vc, -0.06f, 0.39f, -0.005f, 0.13f, 0.05f, 0.045f, 0xFFF8FAFC, FULLBRIGHT);
        pose.popPose();
    }

    private static void renderAura(PoseStack pose, VertexConsumer vc, String aura, int accent, float age) {
        if ("aura_ring".equals(aura)) {
            pose.pushPose();
            pose.translate(0.0f, 1.46f, 0.0f);
            pose.mulPose(Axis.YP.rotationDegrees((age * 2.2f) % 360.0f));
            int ringCol = (0xCC << 24) | (accent & 0xFFFFFF);
            for (int i = 0; i < 8; i++) {
                pose.pushPose();
                pose.mulPose(Axis.YP.rotationDegrees(i * 45.0f));
                box(pose, vc, -0.16f, 0.0f, 0.46f, 0.32f, 0.025f, 0.045f, ringCol, FULLBRIGHT);
                pose.popPose();
            }
            pose.popPose();
        } else if ("aura_sparks".equals(aura)) {
            for (int i = 0; i < 4; i++) {
                pose.pushPose();
                float angle = (age * 3.0f + i * 90.0f) % 360.0f;
                float yOff = 0.55f + (float) Math.sin(age * 0.12f + i * 1.5f) * 0.22f;
                pose.translate(0.0f, yOff, 0.0f);
                pose.mulPose(Axis.YP.rotationDegrees(angle));
                box(pose, vc, -0.035f, -0.035f, 0.48f, 0.07f, 0.07f, 0.07f, accent, FULLBRIGHT);
                pose.popPose();
            }
        }
    }

    private static void box(
        PoseStack pose,
        VertexConsumer vc,
        float x,
        float y,
        float z,
        float w,
        float h,
        float d,
        int argb,
        int light
    ) {
        Matrix4f m = pose.last().pose();
        float x2 = x + w;
        float y2 = y + h;
        float z2 = z + d;

        int a = (argb >>> 24) & 0xFF;
        int r = (argb >>> 16) & 0xFF;
        int g = (argb >>> 8) & 0xFF;
        int b = argb & 0xFF;

        // Front (Z-)
        quad(vc, m, x, y, z, x2, y, z, x2, y2, z, x, y2, z, r, g, b, a, light, 0, 0, -1);
        // Back (Z+)
        quad(vc, m, x2, y, z2, x, y, z2, x, y2, z2, x2, y2, z2, r, g, b, a, light, 0, 0, 1);
        // Left (X-)
        quad(vc, m, x, y, z2, x, y, z, x, y2, z, x, y2, z2, r, g, b, a, light, -1, 0, 0);
        // Right (X+)
        quad(vc, m, x2, y, z, x2, y, z2, x2, y2, z2, x2, y2, z, r, g, b, a, light, 1, 0, 0);
        // Top (Y-)
        quad(vc, m, x, y, z2, x2, y, z2, x2, y, z, x, y, z, r, g, b, a, light, 0, -1, 0);
        // Bottom (Y+)
        quad(vc, m, x, y2, z, x2, y2, z, x2, y2, z2, x, y2, z2, r, g, b, a, light, 0, 1, 0);
    }

    private static void quad(
        VertexConsumer vc,
        Matrix4f m,
        float x1, float y1, float z1,
        float x2, float y2, float z2,
        float x3, float y3, float z3,
        float x4, float y4, float z4,
        int r, int g, int b, int a,
        int light,
        float nx, float ny, float nz
    ) {
        vc.addVertex(m, x1, y1, z1).setColor(r, g, b, a).setUv(0f, 0f).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x2, y2, z2).setColor(r, g, b, a).setUv(1f, 0f).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x3, y3, z3).setColor(r, g, b, a).setUv(1f, 1f).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x4, y4, z4).setColor(r, g, b, a).setUv(0f, 1f).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
    }
}
