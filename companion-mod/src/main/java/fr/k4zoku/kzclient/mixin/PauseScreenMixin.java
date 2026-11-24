package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzClientScreen;
import fr.k4zoku.kzclient.KzHudRenderer;
import fr.k4zoku.kzclient.KzLunarButton;
import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.ArrayList;
import java.util.List;

@Mixin(PauseScreen.class)
public abstract class PauseScreenMixin extends Screen {
    protected PauseScreenMixin(Component title) {
        super(title);
    }

    @Inject(method = "init", at = @At("TAIL"))
    private void kz$onPauseInit(CallbackInfo ci) {
        KzState.INSTANCE.reloadIfChanged(false);

        // Replace ugly stone vanilla buttons in PauseScreen with sleek Lunar frosted-glass buttons!
        List<AbstractButton> vanillaButtons = new ArrayList<>();
        int maxBottom = this.height / 4 + 120;
        for (GuiEventListener child : new ArrayList<>(this.children())) {
            if (child instanceof AbstractButton ab && !(ab instanceof KzLunarButton)) {
                vanillaButtons.add(ab);
                maxBottom = Math.max(maxBottom, ab.getY() + ab.getHeight());
            }
        }
        for (AbstractButton oldBtn : vanillaButtons) {
            this.removeWidget(oldBtn);
            KzLunarButton sleek = new KzLunarButton(
                oldBtn.getX(),
                oldBtn.getY(),
                oldBtn.getWidth(),
                oldBtn.getHeight(),
                oldBtn.getMessage().getString(),
                false,
                oldBtn::onPress
            );
            sleek.active = oldBtn.active;
            sleek.visible = oldBtn.visible;
            this.addRenderableWidget(sleek);
        }

        // Place our accent-highlighted KZ CLIENT button cleanly below the Pause menu stack (zero overlap!)
        int bw = 204;
        int by = Math.min(this.height - 28, maxBottom + 8);
        this.addRenderableWidget(new KzLunarButton(
            this.width / 2 - bw / 2,
            by,
            bw,
            20,
            "⚡ K Z   C L I E N T   [SHIFT DROIT]",
            true,
            () -> Minecraft.getInstance().setScreen(new KzClientScreen(this, 0))
        ));
    }

    @Inject(method = "render", at = @At("TAIL"))
    private void kz$onPauseRender(GuiGraphics g, int mouseX, int mouseY, float partialTick, CallbackInfo ci) {
        KzState st = KzState.INSTANCE;
        Minecraft mc = Minecraft.getInstance();
        g.fill(0, 0, this.width, 2, st.accent(225));

        // Clean bottom corners (never collides with top Discord overlay or center menu!)
        String info = "KZ Client · " + st.themeLabel + " · " + mc.getFps() + " FPS";
        KzHudRenderer.drawTacticalPill(g, this.font, 10, this.height - 26, this.font.width(info) + 28, 18, info, true, st);
        KzHudRenderer.renderDiscordProfilePill(g, this.font, this.width - 10, this.height - 26, st);
    }
}
