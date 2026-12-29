package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.Mth;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.Redirect;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MouseHandler.class)
public abstract class MouseHandlerMixin {
    @Inject(method = "onPress", at = @At("HEAD"))
    private void kz$onMousePress(long window, int button, int action, int mods, CallbackInfo ci) {
        if (action == GLFW.GLFW_PRESS && Minecraft.getInstance().screen == null) {
            KzState.INSTANCE.recordClick(button);
        }
    }

    @Redirect(
        method = "turnPlayer",
        at = @At(value = "INVOKE", target = "Lnet/minecraft/client/player/LocalPlayer;turn(DD)V")
    )
    private void kz$freelookTurn(LocalPlayer player, double yawDelta, double pitchDelta) {
        KzState st = KzState.INSTANCE;
        if (st.freelookHeld) {
            st.freelookYaw += (float) (yawDelta * 0.15D);
            st.freelookPitch = Mth.clamp(st.freelookPitch + (float) (pitchDelta * 0.15D), -90.0F, 90.0F);
        } else {
            player.turn(yawDelta, pitchDelta);
        }
    }
}
