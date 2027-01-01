package fr.k4zoku.kzclient.mixin;

import com.llamalad7.mixinextras.injector.v2.WrapWithCondition;
import fr.k4zoku.kzclient.KzHudRenderer;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.resources.ResourceLocation;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.function.Function;

@Mixin(Gui.class)
public abstract class GuiMixin {
    @Inject(method = "render", at = @At("TAIL"))
    private void kz$onHudRender(GuiGraphics g, DeltaTracker deltaTracker, CallbackInfo ci) {
        KzHudRenderer.renderInGameHud(g);
    }

    /** Only the cross itself: the attack indicator under it stays. */
    @WrapWithCondition(
        method = "renderCrosshair",
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/client/gui/GuiGraphics;blitSprite(Ljava/util/function/Function;Lnet/minecraft/resources/ResourceLocation;IIII)V",
            ordinal = 0
        )
    )
    private boolean kz$onlyOneCrosshair(GuiGraphics g, Function<ResourceLocation, RenderType> type, ResourceLocation sprite, int x, int y, int w, int h) {
        return !KzHudRenderer.replaceCrosshair(g);
    }
}
