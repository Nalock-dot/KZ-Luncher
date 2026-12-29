package fr.k4zoku.kzclient.mixin;

import com.mojang.blaze3d.platform.InputConstants;
import fr.k4zoku.kzclient.KzClientScreen;
import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.CameraType;
import net.minecraft.client.Minecraft;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Minecraft.class)
public abstract class MinecraftMixin {
    @Unique
    private boolean kz$rshiftWasDown = false;
    @Unique
    private boolean kz$fullbrightWasDown = false;
    @Unique
    private boolean kz$waypointWasDown = false;
    @Unique
    private CameraType kz$prevCameraType = null;

    @Inject(method = "tick", at = @At("TAIL"))
    private void kz$onTick(CallbackInfo ci) {
        Minecraft mc = (Minecraft) (Object) this;
        KzState st = KzState.INSTANCE;
        st.onClientTick();

        if (mc.player != null && st.modToggleSprint && mc.options.keyUp.isDown()
            && !mc.player.isShiftKeyDown() && !mc.player.horizontalCollision) {
            mc.player.setSprinting(true);
        }

        if (mc.getWindow() != null) {
            long win = mc.getWindow().getWindow();
            boolean rshiftDown = InputConstants.isKeyDown(win, GLFW.GLFW_KEY_RIGHT_SHIFT);
            if (rshiftDown && !kz$rshiftWasDown && mc.screen == null) {
                mc.setScreen(new KzClientScreen(null, 0));
            }
            kz$rshiftWasDown = rshiftDown;

            // Smooth Zoom while holding C
            boolean cDown = InputConstants.isKeyDown(win, GLFW.GLFW_KEY_C);
            st.zoomHeld = st.modZoom && mc.screen == null && cDown;

            // Fullbright quick toggle with G
            boolean gDown = InputConstants.isKeyDown(win, GLFW.GLFW_KEY_G);
            if (gDown && !kz$fullbrightWasDown && mc.screen == null) {
                st.modFullbright = !st.modFullbright;
                st.saveToDisk();
                st.showToast("Fullbright : " + (st.modFullbright ? "ACTIVÉ" : "DÉSACTIVÉ"));
            }
            kz$fullbrightWasDown = gDown;

            // Freelook 360° while holding Left Alt
            boolean altDown = InputConstants.isKeyDown(win, GLFW.GLFW_KEY_LEFT_ALT);
            boolean wantFreelook = st.modFreelook && mc.player != null && mc.screen == null && altDown;
            if (wantFreelook && !st.freelookHeld) {
                st.freelookHeld = true;
                st.freelookYaw = mc.player.getYRot();
                st.freelookPitch = mc.player.getXRot();
                kz$prevCameraType = mc.options.getCameraType();
                mc.options.setCameraType(CameraType.THIRD_PERSON_BACK);
            } else if (!wantFreelook && st.freelookHeld) {
                st.freelookHeld = false;
                if (kz$prevCameraType != null) {
                    mc.options.setCameraType(kz$prevCameraType);
                    kz$prevCameraType = null;
                }
            }

            // Quick Solo Waypoint with N
            boolean nDown = InputConstants.isKeyDown(win, GLFW.GLFW_KEY_N);
            if (nDown && !kz$waypointWasDown && mc.player != null && mc.screen == null) {
                int idx = st.waypoints.size() + 1;
                int wx = mc.player.getBlockX();
                int wy = mc.player.getBlockY();
                int wz = mc.player.getBlockZ();
                st.waypoints.add(new KzState.Waypoint("WP #" + idx, wx, wy, wz));
                st.saveToDisk();
                st.showToast("Waypoint posé : WP #" + idx + " (" + wx + ", " + wy + ", " + wz + ")");
            }
            kz$waypointWasDown = nDown;
        } else {
            st.zoomHeld = false;
            st.freelookHeld = false;
        }
    }
}
