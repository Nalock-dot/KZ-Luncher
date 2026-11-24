package fr.k4zoku.kzclient.mixin;

import fr.k4zoku.kzclient.KzClientScreen;
import fr.k4zoku.kzclient.KzHudRenderer;
import fr.k4zoku.kzclient.KzState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(TitleScreen.class)
public abstract class TitleScreenMixin extends Screen {
    protected TitleScreenMixin(Component title) {
        super(title);
    }

    @Inject(method = "init", at = @At("TAIL"))
    private void kz$onInit(CallbackInfo ci) {
        KzState st = KzState.INSTANCE;
        st.reloadIfChanged(true);

        // Top-left KZ Client menu button (below the KZ-Luncher header pill)
        this.addRenderableWidget(Button.builder(
            Component.literal("⚡ KZ Client [RShift]"),
            b -> Minecraft.getInstance().setScreen(new KzClientScreen(this))
        ).bounds(10, 32, 122, 20).build());

        // Quick-join server pills on top-right below Discord profile pill (up to 2 saved servers)
        int maxServers = Math.min(2, st.savedServers.size());
        for (int i = 0; i < maxServers; i++) {
            final KzState.ServerEntry srv = st.savedServers.get(i);
            int bw = 128;
            int bx = this.width - bw - 10;
            int by = 32 + i * 22;
            this.addRenderableWidget(Button.builder(
                Component.literal("▶ " + srv.name()),
                b -> {
                    Minecraft mc = Minecraft.getInstance();
                    ServerData data = new ServerData(srv.name(), srv.address(), ServerData.Type.OTHER);
                    ConnectScreen.startConnecting(this, mc, ServerAddress.parseString(srv.address()), data, false, null);
                }
            ).bounds(bx, by, bw, 20).build());
        }
    }

    @Inject(method = "render", at = @At("TAIL"))
    private void kz$onRender(GuiGraphics g, int mouseX, int mouseY, float partialTick, CallbackInfo ci) {
        KzState st = KzState.INSTANCE;

        // Top & bottom subtle theme-colored accent lines + vignette
        g.fill(0, 0, this.width, 2, st.accent(235));
        g.fillGradient(0, 2, this.width, 28, KzState.argb(65, st.accentRgb), 0x00000000);

        // Top-left KZ-Luncher Brand Pill
        String brand = "KZ-LUNCHER v2.0  ·  " + st.themeLabel;
        int bw = this.font.width(brand) + 28;
        KzHudRenderer.drawTacticalPill(g, this.font, 10, 10, bw, 18, brand, true, st);

        // Top-right Discord-style Profile Pill
        KzHudRenderer.renderDiscordProfilePill(g, this.font, this.width - 10, 10, st);
    }
}
