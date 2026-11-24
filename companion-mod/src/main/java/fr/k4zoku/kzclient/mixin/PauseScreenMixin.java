package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzClientScreen;
import fr.k4zoku.kzclient.KzHudRenderer;
import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(PauseScreen.class)
public abstract class PauseScreenMixin extends Screen {
    protected PauseScreenMixin(Component title) {
        super(title);
    }

    @Inject(method = "init", at = @At("TAIL"))
    private void kz$onPauseInit(CallbackInfo ci) {
        KzState.INSTANCE.reloadIfChanged(false);
        this.addRenderableWidget(Button.builder(
            Component.literal("⚡ Menu KZ Client [RShift]"),
            b -> Minecraft.getInstance().setScreen(new KzClientScreen(this))
        ).bounds(this.width / 2 - 102, 12, 204, 20).build());
    }

    @Inject(method = "render", at = @At("TAIL"))
    private void kz$onPauseRender(GuiGraphics g, int mouseX, int mouseY, float partialTick, CallbackInfo ci) {
        KzState st = KzState.INSTANCE;
        Minecraft mc = Minecraft.getInstance();
        g.fill(0, 0, this.width, 2, st.accent(230));

        String leftInfo = "KZ · " + st.themeLabel + "  ·  " + mc.getFps() + " FPS";
        KzHudRenderer.drawTacticalPill(g, this.font, 10, 12, this.font.width(leftInfo) + 28, 18, leftInfo, true, st);
        KzHudRenderer.renderDiscordProfilePill(g, this.font, this.width - 10, 12, st);
    }
}
