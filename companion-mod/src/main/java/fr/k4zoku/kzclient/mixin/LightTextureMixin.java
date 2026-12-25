package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.OptionInstance;
import net.minecraft.client.renderer.LightTexture;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/**
 * Clean client-side Fullbright (overrides gamma to 15.0 inside LightTexture without mutating options.txt).
 */
@Mixin(LightTexture.class)
public abstract class LightTextureMixin {
    @Redirect(
        method = "updateLightTexture",
        at = @At(value = "INVOKE", target = "Lnet/minecraft/client/OptionInstance;get()Ljava/lang/Object;")
    )
    private Object kz$overrideFullbrightGamma(OptionInstance<?> instance) {
        Minecraft mc = Minecraft.getInstance();
        if (KzState.INSTANCE.modFullbright && mc.options != null && instance == mc.options.gamma()) {
            return 15.0D;
        }
        return instance.get();
    }
}
