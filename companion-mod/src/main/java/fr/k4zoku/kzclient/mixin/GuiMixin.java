package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzHudRenderer;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Gui.class)
public abstract class GuiMixin {
    @Inject(method = "render", at = @At("TAIL"))
    private void kz$onHudRender(GuiGraphics g, DeltaTracker deltaTracker, CallbackInfo ci) {
        KzHudRenderer.renderInGameHud(g);
    }
}
