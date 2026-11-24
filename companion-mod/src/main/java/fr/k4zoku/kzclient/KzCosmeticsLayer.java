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
 * High-fidelity 3D cosmetics renderer matching skin3d.js 1:1 (wavy textured capes,
 * 3D voxel-extruded pixel-art wings, textured 3D crown & pixel shades, smooth 16-segment halo/aura,
 * Oni horns, Neko ears, K4ZOKU headband, visor, ninja mask, 3D katana, scarf & cyber shoulder pads).
 */
public final class KzCosmeticsLayer extends RenderLayer<PlayerRenderState, PlayerModel> {
    private static final ResourceLocation WHITE_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/entity/white.png"
    );
    private static final int FULLBRIGHT = 0xF000F0;
    private static final float PX = 1.0f / 16.0f; // 1 skin pixel = 0.0625 model units

    private static final String[] WING_ANGEL = {
        "................",
        "..WW............",
        ".WWWWWW.........",
        "WWBBBBWWWW......",
        "WWBBBBBBWWWW....",
        ".WWBBBBBBBWWWW..",
        ".WWBBBBBBBBBWW..",
        "..WWBBBBBBBWW...",
        "..WWBBBBBBWW....",
        "...WWBBBBWW.....",
        "...WWBBBWW......",
        "....WWBWW.......",
        ".....WWW........",
        "......W.........",
        "................",
        "................"
    };

    private static final String[] WING_DRAGON = {
        "..............B.",
        "............BBB.",
        "..........BBBB..",
        ".BB.....BBBBB...",
        "BBBB..BBABBB....",
        "B.BBBBAAABBB....",
        "..BBAADDDDBB....",
        "..BBADDDDBB.....",
        "...BADDDDB......",
        "...BBADDB.......",
        "....BBAB........",
        ".....BBB........",
        "......B.........",
        "................",
        "................",
        "................"
    };

    private static final String[] WING_PHANTOM = {
        "................",
        "...........AAAA.",
        "........AAADDDD.",
        ".....AAADDDDDD..",
        "..AAADDDDDDDD...",
        ".AADDDDDDDDD....",
        "ADDDDDDDDD......",
        ".ADDDDDD........",
        "..ADDDD.........",
        "...ADD..........",
        "....A...........",
        "................",
        "................",
        "................",
        "................",
        "................"
    };

    private static final String[] WING_CYBER = {
        ".............BB.",
        "..........BBBAA.",
        ".......BBBAAA...",
        "....BBBAAA......",
        ".BBBAAA.........",
        ".BBAA....BBBAA..",
        "..BA..BBBAAA....",
        ".....BBAAA......",
        "....BAAA...BBAA.",
        "........BBBAA...",
        "......BBAAA.....",
        ".....BAAA.......",
        "....BA..........",
        "................",
        "................",
        "................"
    };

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

        int rgb = st.cosmeticRgb & 0xFFFFFF;
        int accent = 0xFF000000 | rgb;
        int dark = KzDynamicTextures.shade(rgb, 0.58f);
        int bright = KzDynamicTextures.shade(rgb, 1.32f);
        float age = state.ageInTicks;

        // 1. Textured 3D Wavy Cape (drawn with its own crisp 20x32 DynamicTexture!)
        if (!cape.isEmpty()) {
            pose.pushPose();
            this.getParentModel().body.translateAndRotate(pose);
            renderWavyTexturedCape(pose, buffers, packedLight, state, cape, rgb, age);
            pose.popPose();
        }

        // 2. Textured 3D Crown & Pixel Shades (use their own crisp DynamicTextures!)
        if ("hat_crown".equals(hat)) {
            pose.pushPose();
            this.getParentModel().head.translateAndRotate(pose);
            renderTexturedCrown(pose, buffers, rgb);
            pose.popPose();
        }
        if ("face_shades".equals(face)) {
            pose.pushPose();
            this.getParentModel().head.translateAndRotate(pose);
            renderTexturedShades(pose, buffers, packedLight);
            pose.popPose();
        }

        // 3. Solid/Translucent 3D Voxel Geometry (Wings, Halo, Horns, Ears, Bandana, Visor, Mask, Katana, Scarf, Shoulders, Auras)
        VertexConsumer vc = buffers.getBuffer(RenderType.entityTranslucent(WHITE_TEX));

        // Head-anchored 3D models
        if ((!hat.isEmpty() && !"hat_crown".equals(hat)) || (!face.isEmpty() && !"face_shades".equals(face))) {
            pose.pushPose();
            this.getParentModel().head.translateAndRotate(pose);
            if (!hat.isEmpty() && !"hat_crown".equals(hat)) {
                renderVoxelHat(pose, vc, packedLight, hat, accent, dark, bright, age);
            }
            if (!face.isEmpty() && !"face_shades".equals(face)) {
                renderVoxelFace(pose, vc, packedLight, face, accent, dark, bright, age);
            }
            pose.popPose();
        }

        // Body-anchored 3D models (Extruded Pixel Wings, Katana, Scarf)
        if (!wings.isEmpty() || "outfit_hoodie_kz".equals(outfit) || "outfit_jersey_esport".equals(outfit)) {
            pose.pushPose();
            this.getParentModel().body.translateAndRotate(pose);
            if (!wings.isEmpty()) {
                renderExtrudedPixelWings(pose, vc, packedLight, wings, accent, dark, bright, age, !cape.isEmpty());
            }
            if ("outfit_hoodie_kz".equals(outfit)) {
                renderKatana(pose, vc, packedLight, accent, dark, bright, !cape.isEmpty());
            } else if ("outfit_jersey_esport".equals(outfit)) {
                renderScarf(pose, vc, packedLight, accent, dark, bright, age);
            }
            pose.popPose();
        }

        // Arm-anchored 3D Cyber Shoulder Pads
        if ("outfit_jacket_tech".equals(outfit)) {
            renderShoulderPads(pose, vc, packedLight, accent, dark, bright);
        }

        // 3D Auras
        if (!aura.isEmpty()) {
            renderAura(pose, vc, aura, accent, age);
        }
    }

    /**
     * Multi-segment wavy 3D cape mapped with the exact 20x32 pixel-art texture from skin3d.js.
     * Oriented so that looking at the player's back shows the 'K' upright and non-mirrored!
     */
    private static void renderWavyTexturedCape(
        PoseStack pose,
        MultiBufferSource buffers,
        int light,
        PlayerRenderState state,
        String capeId,
        int rgb,
        float age
    ) {
        ResourceLocation tex = KzDynamicTextures.getCapeTexture(capeId, rgb);
        VertexConsumer vc = buffers.getBuffer(RenderType.entityCutoutNoCull(tex));

        pose.pushPose();
        pose.translate(0.0f, 0.0f, 2.35f * PX);
        float baseAngle = Math.max(8.0f, Math.min(62.0f, 11.0f + state.capeLean * 0.50f));
        pose.mulPose(Axis.XP.rotationDegrees(baseAngle));

        float halfW = (9.8f * PX) * 0.5f;
        float totalH = 15.5f * PX;
        float thick = 0.65f * PX;
        int segments = 8;
        float segH = totalH / segments;

        float prevZ = 0.0f;
        for (int i = 0; i < segments; i++) {
            float y0 = i * segH;
            float y1 = (i + 1) * segH;
            float v0 = (float) i / segments;
            float v1 = (float) (i + 1) / segments;
            float nextZ = (float) Math.sin(age * 0.14f - (i + 1) * 0.55f) * (0.014f * (i + 1) / segments);

            Matrix4f m = pose.last().pose();
            // Back outer face (visible from behind player: X+ is screen-left -> u=0, X- is screen-right -> u=1)
            uvQuad(vc, m,
                halfW, y0, prevZ + thick, 0f, v0,
                -halfW, y0, prevZ + thick, 1f, v0,
                -halfW, y1, nextZ + thick, 1f, v1,
                halfW, y1, nextZ + thick, 0f, v1,
                light, 0, 0, 1
            );
            // Inner face (facing player's back)
            uvQuad(vc, m,
                -halfW, y0, prevZ, 0f, v0,
                halfW, y0, prevZ, 1f, v0,
                halfW, y1, nextZ, 1f, v1,
                -halfW, y1, nextZ, 0f, v1,
                light, 0, 0, -1
            );
            // Left & right cloth edges
            uvQuad(vc, m,
                halfW, y0, prevZ, 0f, v0,
                halfW, y0, prevZ + thick, 0.05f, v0,
                halfW, y1, nextZ + thick, 0.05f, v1,
                halfW, y1, nextZ, 0f, v1,
                light, 1, 0, 0
            );
            uvQuad(vc, m,
                -halfW, y0, prevZ + thick, 0.95f, v0,
                -halfW, y0, prevZ, 1f, v0,
                -halfW, y1, nextZ, 1f, v1,
                -halfW, y1, nextZ + thick, 0.95f, v1,
                light, -1, 0, 0
            );
            prevZ = nextZ;
        }
        pose.popPose();
    }

    private static void renderTexturedCrown(PoseStack pose, MultiBufferSource buffers, int rgb) {
        ResourceLocation tex = KzDynamicTextures.getCrownTexture(rgb);
        VertexConsumer vc = buffers.getBuffer(RenderType.entityCutoutNoCull(tex));
        float hw = 4.6f * PX;
        float yTop = -10.4f * PX;
        float yBot = -7.3f * PX;
        Matrix4f m = pose.last().pose();

        // Front (Z-)
        uvQuad(vc, m, -hw, yTop, -hw, 0f, 0f, hw, yTop, -hw, 1f, 0f, hw, yBot, -hw, 1f, 1f, -hw, yBot, -hw, 0f, 1f, FULLBRIGHT, 0, 0, -1);
        // Back (Z+)
        uvQuad(vc, m, hw, yTop, hw, 0f, 0f, -hw, yTop, hw, 1f, 0f, -hw, yBot, hw, 1f, 1f, hw, yBot, hw, 0f, 1f, FULLBRIGHT, 0, 0, 1);
        // Left (X-)
        uvQuad(vc, m, -hw, yTop, hw, 0f, 0f, -hw, yTop, -hw, 1f, 0f, -hw, yBot, -hw, 1f, 1f, -hw, yBot, hw, 0f, 1f, FULLBRIGHT, -1, 0, 0);
        // Right (X+)
        uvQuad(vc, m, hw, yTop, -hw, 0f, 0f, hw, yTop, hw, 1f, 0f, hw, yBot, hw, 1f, 1f, hw, yBot, -hw, 0f, 1f, FULLBRIGHT, 1, 0, 0);
    }

    private static void renderTexturedShades(PoseStack pose, MultiBufferSource buffers, int light) {
        ResourceLocation tex = KzDynamicTextures.getShadesTexture();
        VertexConsumer vc = buffers.getBuffer(RenderType.entityCutoutNoCull(tex));
        float hw = 4.55f * PX;
        float yTop = -4.9f * PX;
        float yBot = -2.8f * PX;
        float zFront = -4.65f * PX;
        Matrix4f m = pose.last().pose();
        uvQuad(vc, m, -hw, yTop, zFront, 0f, 0f, hw, yTop, zFront, 1f, 0f, hw, yBot, zFront, 1f, 1f, -hw, yBot, zFront, 0f, 1f, light, 0, 0, -1);

        // Side temple arms
        VertexConsumer solid = buffers.getBuffer(RenderType.entityTranslucent(WHITE_TEX));
        box(pose, solid, -4.65f * PX, -4.8f * PX, -4.6f * PX, 0.5f * PX, 0.7f * PX, 5.2f * PX, 0xFF0B0D12, light);
        box(pose, solid, 4.15f * PX, -4.8f * PX, -4.6f * PX, 0.5f * PX, 0.7f * PX, 5.2f * PX, 0xFF0B0D12, light);
    }

    /**
     * Extrudes the exact 16x16 pixel-art wing grids from skin3d.js into real 3D voxel wings!
     */
    private static void renderExtrudedPixelWings(
        PoseStack pose,
        VertexConsumer vc,
        int light,
        String wingId,
        int accent,
        int dark,
        int bright,
        float age,
        boolean hasCape
    ) {
        String[] grid = switch (wingId) {
            case "wings_angel" -> WING_ANGEL;
            case "wings_dragon" -> WING_DRAGON;
            case "wings_phantom" -> WING_PHANTOM;
            default -> WING_CYBER;
        };

        float flap = 24.0f + (float) Math.sin(age * 0.14f) * 12.0f;
        float zBase = (hasCape ? 3.2f : 2.4f) * PX;
        float pxW = (12.8f * PX) / 16.0f;
        float pxH = (13.6f * PX) / 16.0f;
        float depth = 0.65f * PX;

        for (int side : new int[]{-1, 1}) {
            pose.pushPose();
            pose.translate(side * 1.4f * PX, 3.2f * PX, zBase);
            pose.mulPose(Axis.YP.rotationDegrees(side * (-flap)));

            for (int ry = 0; ry < 16; ry++) {
                String row = grid[ry];
                int rx = 0;
                while (rx < 16) {
                    char ch = row.charAt(rx);
                    if (ch == '.') {
                        rx++;
                        continue;
                    }
                    int start = rx;
                    while (rx < 16 && row.charAt(rx) == ch) {
                        rx++;
                    }
                    int span = rx - start;
                    int col = wingPixelColor(wingId, ch, accent, dark, bright);
                    int pLight = (ch == 'A' || ("wings_cyber".equals(wingId) && ch == 'B')) ? FULLBRIGHT : light;

                    float w = span * pxW;
                    float x = (side > 0) ? (start * pxW) : (-(start + span) * pxW);
                    float y = (ry - 7.0f) * pxH;
                    box(pose, vc, x, y, 0f, w, pxH, depth, col, pLight);
                }
            }
            pose.popPose();
        }
    }

    private static int wingPixelColor(String wingId, char ch, int accent, int dark, int bright) {
        return switch (wingId) {
            case "wings_angel" -> ch == 'W' ? 0xFFF8FAFC : 0xFFE2E8F0;
            case "wings_dragon" -> ch == 'B' ? 0xFF14161F : (ch == 'D' ? 0xFF232635 : accent);
            case "wings_phantom" -> ch == 'A' ? accent : 0xFF1A2030;
            default -> ch == 'B' ? bright : accent;
        };
    }

    private static void renderVoxelHat(
        PoseStack pose,
        VertexConsumer vc,
        int light,
        String hat,
        int accent,
        int dark,
        int bright,
        float age
    ) {
        switch (hat) {
            case "hat_halo" -> {
                float bob = (float) Math.sin(age * 0.10f) * 0.03f;
                pose.pushPose();
                pose.translate(0.0f, -10.8f * PX + bob, 0.0f);
                pose.mulPose(Axis.YP.rotationDegrees((age * 2.2f) % 360.0f));
                // Smooth 12-segment circular glowing ring
                for (int i = 0; i < 12; i++) {
                    pose.pushPose();
                    pose.mulPose(Axis.YP.rotationDegrees(i * 30.0f));
                    box(pose, vc, -1.35f * PX, 0f, 4.5f * PX, 2.7f * PX, 0.65f * PX, 0.75f * PX, accent, FULLBRIGHT);
                    pose.popPose();
                }
                pose.popPose();
            }
            case "hat_horns" -> {
                for (int dir : new int[]{-1, 1}) {
                    pose.pushPose();
                    pose.translate(dir * 4.1f * PX, -8.2f * PX, -1.0f * PX);
                    pose.mulPose(Axis.ZP.rotationDegrees(dir * 26.0f));
                    pose.mulPose(Axis.XP.rotationDegrees(-12.0f));
                    box(pose, vc, -0.9f * PX, -1.6f * PX, -0.9f * PX, 1.8f * PX, 1.8f * PX, 1.8f * PX, dark, light);
                    box(pose, vc, -0.75f * PX, -3.2f * PX, -0.75f * PX, 1.5f * PX, 1.7f * PX, 1.5f * PX, accent, FULLBRIGHT);
                    box(pose, vc, -0.5f * PX, -4.4f * PX, -0.5f * PX, 1.0f * PX, 1.3f * PX, 1.0f * PX, bright, FULLBRIGHT);
                    pose.popPose();
                }
            }
            case "hat_cat_ears" -> {
                for (int dir : new int[]{-1, 1}) {
                    pose.pushPose();
                    pose.translate(dir * 2.8f * PX, -8.3f * PX, -0.4f * PX);
                    pose.mulPose(Axis.ZP.rotationDegrees(dir * 10.0f));
                    box(pose, vc, -1.25f * PX, -2.5f * PX, -0.7f * PX, 2.5f * PX, 2.6f * PX, 1.4f * PX, 0xFF181A24, light);
                    box(pose, vc, -0.75f * PX, -1.9f * PX, -0.82f * PX, 1.5f * PX, 1.8f * PX, 0.3f * PX, accent, FULLBRIGHT);
                    pose.popPose();
                }
            }
            case "hat_bandana" -> {
                // 3D Headband ring + glowing front crest + twin flowing back ribbons
                box(pose, vc, -4.65f * PX, -6.4f * PX, -4.65f * PX, 9.3f * PX, 1.7f * PX, 9.3f * PX, 0xFF151822, light);
                box(pose, vc, -2.1f * PX, -6.2f * PX, -4.9f * PX, 4.2f * PX, 1.3f * PX, 0.5f * PX, accent, FULLBRIGHT);
                float sway = (float) Math.sin(age * 0.14f) * 6.0f;
                for (int dir : new int[]{-1, 1}) {
                    pose.pushPose();
                    pose.translate(dir * 1.1f * PX, -5.2f * PX, 4.75f * PX);
                    pose.mulPose(Axis.ZP.rotationDegrees(dir * -14.0f));
                    pose.mulPose(Axis.XP.rotationDegrees(20.0f + sway));
                    box(pose, vc, -0.55f * PX, 0f, 0f, 1.1f * PX, 4.2f * PX, 0.5f * PX, accent, FULLBRIGHT);
                    pose.popPose();
                }
            }
            default -> {}
        }
    }

    private static void renderVoxelFace(
        PoseStack pose,
        VertexConsumer vc,
        int light,
        String face,
        int accent,
        int dark,
        int bright,
        float age
    ) {
        switch (face) {
            case "face_visor" -> {
                int glass = (0xC8 << 24) | (accent & 0xFFFFFF);
                box(pose, vc, -4.5f * PX, -5.0f * PX, -4.85f * PX, 9.0f * PX, 2.0f * PX, 0.8f * PX, glass, FULLBRIGHT);
                box(pose, vc, -4.5f * PX, -5.1f * PX, -4.9f * PX, 9.0f * PX, 0.35f * PX, 0.85f * PX, bright, FULLBRIGHT);
                box(pose, vc, -4.7f * PX, -4.8f * PX, -4.5f * PX, 0.6f * PX, 1.0f * PX, 5.0f * PX, 0xFF181C26, light);
                box(pose, vc, 4.1f * PX, -4.8f * PX, -4.5f * PX, 0.6f * PX, 1.0f * PX, 5.0f * PX, 0xFF181C26, light);
            }
            case "face_mask" -> {
                box(pose, vc, -4.5f * PX, -3.1f * PX, -4.75f * PX, 9.0f * PX, 3.1f * PX, 0.9f * PX, 0xFF141720, light);
                box(pose, vc, -2.5f * PX, -2.0f * PX, -4.95f * PX, 5.0f * PX, 0.75f * PX, 0.35f * PX, accent, FULLBRIGHT);
                box(pose, vc, -4.6f * PX, -2.2f * PX, -4.6f * PX, 9.2f * PX, 0.9f * PX, 9.2f * PX, 0xFF13161F, light);
            }
            case "face_blush" -> {
                float bob = (float) Math.sin(age * 0.12f) * 0.02f;
                for (int dir : new int[]{-1, 1}) {
                    pose.pushPose();
                    pose.translate(dir * 5.2f * PX, -3.0f * PX + dir * bob, -4.2f * PX);
                    pose.mulPose(Axis.ZP.rotationDegrees(45.0f));
                    int col = dir == -1 ? 0xFFF9A8D4 : 0xFF93C5FD;
                    box(pose, vc, -0.6f * PX, -0.6f * PX, -0.6f * PX, 1.2f * PX, 1.2f * PX, 1.2f * PX, col, FULLBRIGHT);
                    pose.popPose();
                }
            }
            default -> {}
        }
    }

    private static void renderKatana(PoseStack pose, VertexConsumer vc, int light, int accent, int dark, int bright, boolean hasCape) {
        pose.pushPose();
        pose.translate(-0.4f * PX, 5.4f * PX, (hasCape ? 3.5f : 2.6f) * PX);
        pose.mulPose(Axis.ZP.rotationDegrees(36.0f));
        // Scabbard
        box(pose, vc, -0.65f * PX, -5.5f * PX, 0f, 1.3f * PX, 15.0f * PX, 1.1f * PX, 0xFF151822, light);
        box(pose, vc, -0.7f * PX, 8.6f * PX, -0.05f * PX, 1.4f * PX, 0.9f * PX, 1.2f * PX, accent, FULLBRIGHT);
        // Glowing Tsuba Guard
        box(pose, vc, -1.7f * PX, -6.3f * PX, -0.45f * PX, 3.4f * PX, 0.9f * PX, 2.0f * PX, accent, FULLBRIGHT);
        // Wrapped White/Dark Hilt (exact skin3d.js!)
        box(pose, vc, -0.55f * PX, -11.3f * PX, 0.05f * PX, 1.1f * PX, 5.0f * PX, 1.0f * PX, 0xFFE2E8F0, light);
        box(pose, vc, -0.65f * PX, -11.9f * PX, 0f, 1.3f * PX, 0.7f * PX, 1.1f * PX, bright, FULLBRIGHT);
        pose.popPose();
    }

    private static void renderScarf(PoseStack pose, VertexConsumer vc, int light, int accent, int dark, int bright, float age) {
        box(pose, vc, -4.6f * PX, -0.6f * PX, -2.7f * PX, 9.2f * PX, 2.3f * PX, 5.4f * PX, accent, light);
        pose.pushPose();
        pose.translate(-2.1f * PX, 1.2f * PX, 2.5f * PX);
        pose.mulPose(Axis.XP.rotationDegrees(14.0f + (float) Math.sin(age * 0.12f) * 6.0f));
        box(pose, vc, -1.25f * PX, 0f, 0f, 2.5f * PX, 8.2f * PX, 0.8f * PX, accent, light);
        box(pose, vc, -1.25f * PX, 7.4f * PX, -0.05f * PX, 2.5f * PX, 0.8f * PX, 0.9f * PX, 0xFFF8FAFC, FULLBRIGHT);
        pose.popPose();
    }

    private void renderShoulderPads(PoseStack pose, VertexConsumer vc, int light, int accent, int dark, int bright) {
        pose.pushPose();
        this.getParentModel().leftArm.translateAndRotate(pose);
        pose.mulPose(Axis.ZP.rotationDegrees(-8.0f));
        box(pose, vc, -1.2f * PX, -2.8f * PX, -2.7f * PX, 4.8f * PX, 2.2f * PX, 5.4f * PX, 0xFF161924, light);
        box(pose, vc, -1.25f * PX, -3.35f * PX, -2.78f * PX, 4.9f * PX, 0.65f * PX, 5.55f * PX, accent, FULLBRIGHT);
        pose.popPose();

        pose.pushPose();
        this.getParentModel().rightArm.translateAndRotate(pose);
        pose.mulPose(Axis.ZP.rotationDegrees(8.0f));
        box(pose, vc, -3.6f * PX, -2.8f * PX, -2.7f * PX, 4.8f * PX, 2.2f * PX, 5.4f * PX, 0xFF161924, light);
        box(pose, vc, -3.65f * PX, -3.35f * PX, -2.78f * PX, 4.9f * PX, 0.65f * PX, 5.55f * PX, accent, FULLBRIGHT);
        pose.popPose();
    }

    private static void renderAura(PoseStack pose, VertexConsumer vc, String aura, int accent, float age) {
        if ("aura_ring".equals(aura)) {
            pose.pushPose();
            pose.translate(0.0f, 23.6f * PX, 0.0f);
            pose.mulPose(Axis.YP.rotationDegrees((age * 2.2f) % 360.0f));
            int ringCol = (0xD8 << 24) | (accent & 0xFFFFFF);
            for (int i = 0; i < 16; i++) {
                pose.pushPose();
                pose.mulPose(Axis.YP.rotationDegrees(i * 22.5f));
                box(pose, vc, -1.7f * PX, 0f, 8.2f * PX, 3.4f * PX, 0.45f * PX, 0.75f * PX, ringCol, FULLBRIGHT);
                pose.popPose();
            }
            pose.popPose();
        } else if ("aura_sparks".equals(aura)) {
            float[] heights = {4.0f * PX, 11.0f * PX, 17.0f * PX, 8.0f * PX};
            for (int i = 0; i < 4; i++) {
                pose.pushPose();
                float angle = (age * 3.0f + i * 90.0f) % 360.0f;
                float bob = (float) Math.sin(age * 0.12f + i * 1.5f) * (1.8f * PX);
                pose.translate(0.0f, heights[i] + bob, 0.0f);
                pose.mulPose(Axis.YP.rotationDegrees(angle));
                box(pose, vc, -1.0f * PX, -1.0f * PX, 9.5f * PX, 2.0f * PX, 2.0f * PX, 2.0f * PX, accent, FULLBRIGHT);
                pose.popPose();
            }
        }
    }

    private static void uvQuad(
        VertexConsumer vc,
        Matrix4f m,
        float x1, float y1, float z1, float u1, float v1,
        float x2, float y2, float z2, float u2, float v2,
        float x3, float y3, float z3, float u3, float v3,
        float x4, float y4, float z4, float u4, float v4,
        int light,
        float nx, float ny, float nz
    ) {
        vc.addVertex(m, x1, y1, z1).setColor(255, 255, 255, 255).setUv(u1, v1).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x2, y2, z2).setColor(255, 255, 255, 255).setUv(u2, v2).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x3, y3, z3).setColor(255, 255, 255, 255).setUv(u3, v3).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
        vc.addVertex(m, x4, y4, z4).setColor(255, 255, 255, 255).setUv(u4, v4).setOverlay(OverlayTexture.NO_OVERLAY).setLight(light).setNormal(nx, ny, nz);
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

        quad(vc, m, x, y, z, x2, y, z, x2, y2, z, x, y2, z, r, g, b, a, light, 0, 0, -1);
        quad(vc, m, x2, y, z2, x, y, z2, x, y2, z2, x2, y2, z2, r, g, b, a, light, 0, 0, 1);
        quad(vc, m, x, y, z2, x, y, z, x, y2, z, x, y2, z2, r, g, b, a, light, -1, 0, 0);
        quad(vc, m, x2, y, z, x2, y, z2, x2, y2, z2, x2, y2, z, r, g, b, a, light, 1, 0, 0);
        quad(vc, m, x, y, z2, x2, y, z2, x2, y, z, x, y, z, r, g, b, a, light, 0, -1, 0);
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
