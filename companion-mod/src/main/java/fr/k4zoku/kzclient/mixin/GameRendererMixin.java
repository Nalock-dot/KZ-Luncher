package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Camera;
import net.minecraft.client.renderer.GameRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Lunar/OptiFine-style smooth FOV zoom while holding C.
 */
@Mixin(GameRenderer.class)
public abstract class GameRendererMixin {
    @Unique
    private float kz$zoomMult = 1.0f;

    @Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
    private void kz$applySmoothZoom(Camera camera, float partialTick, boolean useFovSetting, CallbackInfoReturnable<Float> cir) {
        if (!useFovSetting) {
            return;
        }
        float target = KzState.INSTANCE.zoomHeld ? 0.25f : 1.0f;
        kz$zoomMult += (target - kz$zoomMult) * 0.22f;
        if (Math.abs(1.0f - kz$zoomMult) > 0.002f) {
            cir.setReturnValue(cir.getReturnValueF() * kz$zoomMult);
        }
    }
}
