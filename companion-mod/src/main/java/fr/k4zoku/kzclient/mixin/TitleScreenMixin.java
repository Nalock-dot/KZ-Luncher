package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzMainMenuScreen;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(TitleScreen.class)
public abstract class TitleScreenMixin {
    @Inject(method = "init", at = @At("HEAD"), cancellable = true)
    private void kz$redirectToLunarMainMenu(CallbackInfo ci) {
        Minecraft mc = Minecraft.getInstance();
        mc.setScreen(new KzMainMenuScreen());
        ci.cancel();
    }
}
