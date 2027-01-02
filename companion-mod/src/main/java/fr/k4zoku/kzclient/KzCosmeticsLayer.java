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
import net.minecraft.world.item.Items;
import org.joml.Matrix4f;
import org.joml.Vector3f;

import java.util.List;

/** Draws the cosmetics of {@link KzCosmeticModels} on the player, with the same movements as the launcher preview. */
public final class KzCosmeticsLayer extends RenderLayer<PlayerRenderState, PlayerModel> {
    private static final ResourceLocation WHITE_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/entity/white.png"
    );
    private static final int FULLBRIGHT = 0xF000F0;
    private static final float PX = 1.0f / 16.0f; // 1 skin pixel = 0.0625 model units

    // Reused for every quad: this runs thousands of times per frame, always on the render thread.
    private final Vector3f up = new Vector3f();
    private final Vector3f normal = new Vector3f();
    private final float[] xyz = new float[12];
    private float wingsBack;
    private float itemBack;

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
        // The game darkens a face that looks away from the sky. Glowing ones all "look up", so that they stay bright.
        pose.last().transformNormal(0.0f, -1.0f, 0.0f, up);
        // All the solid parts first: two kinds of drawing cannot be mixed in one buffer.
        drawAll(pose, buffers, packedLight, state, false);
        drawAll(pose, buffers, packedLight, state, true);
    }

    private void drawAll(PoseStack pose, MultiBufferSource buffers, int light, PlayerRenderState state, boolean glass) {
        KzState st = KzState.INSTANCE;
        VertexConsumer vc = null;
        boolean elytra = state.chestEquipment.is(Items.ELYTRA);
        // What is worn on the back goes behind the cape and the wings.
        wingsBack = !elytra && !st.equipped.getOrDefault("cape", "").isEmpty() ? 1.5f : 0.0f;
        itemBack = wingsBack + (!elytra && !st.equipped.getOrDefault("wings", "").isEmpty() ? 2.0f : 0.0f);
        for (var slot : st.equipped.entrySet()) {
            String id = slot.getValue();
            // An elytra takes the place of the cape and the wings.
            if (id.isEmpty() || (elytra && ("cape".equals(slot.getKey()) || "wings".equals(slot.getKey())))) continue;
            for (KzCosmeticModels.Part part : KzCosmeticModels.get(id, st.cosmeticRgb)) {
                if (glass && !part.hasGlass()) continue;
                if (vc == null) vc = buffers.getBuffer(glass ? RenderType.entityTranslucent(WHITE_TEX) : RenderType.entityCutoutNoCull(WHITE_TEX));
                pose.pushPose();
                PlayerModel model = this.getParentModel();
                switch (part.anchor()) {
                    case "head" -> model.head.translateAndRotate(pose);
                    case "body" -> model.body.translateAndRotate(pose);
                    case "armL" -> model.leftArm.translateAndRotate(pose);
                    case "armR" -> model.rightArm.translateAndRotate(pose);
                    default -> { }
                }
                pose.scale(PX, PX, PX);
                draw(pose, vc, light, state, part, glass);
                pose.popPose();
            }
        }
    }

    private void draw(PoseStack pose, VertexConsumer vc, int light, PlayerRenderState state, KzCosmeticModels.Part part, boolean glass) {
        if (glass && !part.hasGlass()) return;
        pose.pushPose();
        float back = part.move().startsWith("overcape") ? itemBack : part.move().startsWith("flap") ? wingsBack : 0.0f;
        float[] p = part.pos(), r = part.rot();
        pose.translate(p[0], p[1], p[2] + back);
        if (r[2] != 0) pose.mulPose(Axis.ZP.rotationDegrees(r[2]));
        if (r[1] != 0) pose.mulPose(Axis.YP.rotationDegrees(r[1]));
        if (r[0] != 0) pose.mulPose(Axis.XP.rotationDegrees(r[0]));
        move(pose, part.move(), part.order(), state);

        List<KzCosmeticModels.Quad> quads = glass ? part.glass() : part.solid();
        PoseStack.Pose last = pose.last();
        Matrix4f m = last.pose();
        float[] v = xyz;
        for (int n = 0, count = quads.size(); n < count; n++) {
            KzCosmeticModels.Quad q = quads.get(n);
            float[] c = q.corners();
            for (int i = 0; i < 12; i += 3) {
                float x = c[i], y = c[i + 1], z = c[i + 2];
                v[i] = m.m00() * x + m.m10() * y + m.m20() * z + m.m30();
                v[i + 1] = m.m01() * x + m.m11() * y + m.m21() * z + m.m31();
                v[i + 2] = m.m02() * x + m.m12() * y + m.m22() * z + m.m32();
            }
            Vector3f face = q.glow() ? up : last.transformNormal(q.nx(), q.ny(), q.nz(), normal);
            int bright = q.glow() ? FULLBRIGHT : light;
            for (int i = 0; i < 12; i += 3) {
                vc.addVertex(v[i], v[i + 1], v[i + 2], q.argb(), 0.5f, 0.5f, OverlayTexture.NO_OVERLAY, bright, face.x(), face.y(), face.z());
            }
        }
        for (KzCosmeticModels.Part child : part.children()) draw(pose, vc, light, state, child, glass);
        pose.popPose();
    }

    private static float wave(float age, float seconds, float phase) {
        return (float) Math.sin(age * (Math.PI / 10.0) / seconds + phase);
    }

    private static void move(PoseStack pose, String name, int order, PlayerRenderState state) {
        float age = state.ageInTicks;
        switch (name) {
            case "cape" -> {
                // Like the cape of the game: it lifts with speed and leans in the turns.
                float lift = 9.0f + wave(age, 3.0f, 0) * 3.0f + state.capeLean * 0.5f + state.capeFlap;
                pose.mulPose(Axis.ZP.rotationDegrees(state.capeLean2 * 0.5f));
                pose.mulPose(Axis.YP.rotationDegrees(state.capeLean2 * -0.5f));
                pose.mulPose(Axis.XP.rotationDegrees(Math.max(5.0f, Math.min(75.0f, lift))));
            }
            case "sway" -> pose.mulPose(Axis.XP.rotationDegrees(0.9f + wave(age, 3.0f, order * -0.46f) * 3.1f));
            case "flapL" -> pose.mulPose(Axis.YP.rotationDegrees(-26.0f - wave(age, 2.8f, 0) * 12.0f));
            case "flapR" -> pose.mulPose(Axis.YP.rotationDegrees(26.0f + wave(age, 2.8f, 0) * 12.0f));
            case "tipL" -> pose.mulPose(Axis.YP.rotationDegrees(5.0f - wave(age, 2.8f, -1.1f) * 15.0f));
            case "tipR" -> pose.mulPose(Axis.YP.rotationDegrees(-5.0f + wave(age, 2.8f, -1.1f) * 15.0f));
            case "blade" -> pose.mulPose(Axis.ZP.rotationDegrees(wave(age, 2.8f, order * 0.5f) * 2.5f));
            case "bob" -> pose.translate(0.0f, wave(age, 3.0f, order) * 0.45f, 0.0f);
            case "twinkle" -> {
                float w = wave(age, 2.6f, order);
                pose.mulPose(Axis.ZP.rotationDegrees(w * 14.0f));
                pose.scale(0.98f + w * 0.12f, 0.98f + w * 0.12f, 1.0f);
            }
            case "ear" -> {
                float t = (age % 100.0f) / 100.0f;
                if (t > 0.84f) pose.mulPose(Axis.ZP.rotationDegrees((float) Math.sin((t - 0.84f) / 0.16f * Math.PI * 2.0) * 6.0f));
            }
            case "turn" -> pose.mulPose(Axis.ZP.rotationDegrees(age % 360.0f));
            case "spin" -> pose.mulPose(Axis.YP.rotationDegrees(age * 1.5f % 360.0f));
            case "spinR" -> pose.mulPose(Axis.YP.rotationDegrees(-age * 1.125f % 360.0f));
            default -> { }
        }
    }
}
