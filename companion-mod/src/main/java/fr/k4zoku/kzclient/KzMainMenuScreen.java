package fr.k4zoku.kzclient;

import com.mojang.realmsclient.RealmsMainScreen;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.options.LanguageSelectScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;

/**
 * Custom full-screen Lunar Client-inspired Main Menu for KZ-Luncher.
 */
public final class KzMainMenuScreen extends Screen {
    private static final ResourceLocation BG_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/gui/lunar_bg.png"
    );
    private static final ResourceLocation CREST_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/gui/kz_crest.png"
    );

    private static final String[][] THEME_CYCLE = {
        {"aurora", "KZ CARBON", "22c55e", "141a17"},
        {"crimson", "CRIMSON", "e11d48", "1d1318"},
        {"emerald", "COBALT", "3b82f6", "131b2e"},
        {"nebula", "AMBER", "f59e0b", "1f1911"},
        {"frost", "MONO", "e4e4e7", "17191f"},
        {"cozy", "COZY", "f9a8d4", "2a2032"}
    };

    public KzMainMenuScreen() {
        super(Component.literal("KZ Client"));
    }

    @Override
    public boolean shouldCloseOnEsc() {
        return false;
    }

    @Override
    protected void init() {
        clearWidgets();
        KzState st = KzState.INSTANCE;
        st.reloadIfChanged(true);

        Minecraft mc = Minecraft.getInstance();
        int cx = this.width / 2;
        int centerStartY = this.height / 2 - 4;
        int btnW = 200;
        int btnH = 22;

        // 3 Centered Lunar-style Frosted Glass Buttons
        addRenderableWidget(new KzLunarButton(
            cx - btnW / 2, centerStartY, btnW, btnH,
            "S O L O", false,
            () -> mc.setScreen(new SelectWorldScreen(this))
        ));

        addRenderableWidget(new KzLunarButton(
            cx - btnW / 2, centerStartY + 26, btnW, btnH,
            "M U L T I J O U E U R", false,
            () -> mc.setScreen(new JoinMultiplayerScreen(this))
        ));

        addRenderableWidget(new KzLunarButton(
            cx - btnW / 2, centerStartY + 52, btnW, btnH,
            "K Z   C L I E N T", true,
            () -> mc.setScreen(new KzClientScreen(this, 0))
        ));

        // Top-right Quit button [✕]
        addRenderableWidget(new KzLunarButton(
            this.width - 30, 10, 20, 20,
            "✕", false, "QUITTER LE JEU",
            mc::stop
        ));

        // Bottom Centered Lunar Icon Dock (6 square 22x22 buttons)
        int dockSize = 22;
        int dockGap = 5;
        int dockCount = 6;
        int totalDockW = dockCount * dockSize + (dockCount - 1) * dockGap;
        int dockX = cx - totalDockW / 2;
        int dockY = this.height - 32;

        // 1. Casier Cosmétiques 3D K4ZOKU
        addRenderableWidget(new KzLunarButton(
            dockX, dockY, dockSize, dockSize,
            "✦", false, "CASIER K4ZOKU 3D",
            () -> mc.setScreen(new KzClientScreen(this, 1))
        ));

        // 2. Options Minecraft
        addRenderableWidget(new KzLunarButton(
            dockX + (dockSize + dockGap), dockY, dockSize, dockSize,
            "⚙", false, "OPTIONS MINECRAFT",
            () -> mc.setScreen(new OptionsScreen(this, mc.options))
        ));

        // 3. Langue
        addRenderableWidget(new KzLunarButton(
            dockX + (dockSize + dockGap) * 2, dockY, dockSize, dockSize,
            "🌐", false, "LANGUES",
            () -> mc.setScreen(new LanguageSelectScreen(this, mc.options, mc.getLanguageManager()))
        ));

        // 4. Quick Join favorite server (Hypixel or first saved server)
        String srvName = st.savedServers.isEmpty() ? "Hypixel" : st.savedServers.getFirst().name();
        String srvAddr = st.savedServers.isEmpty() ? "mc.hypixel.net" : st.savedServers.getFirst().address();
        addRenderableWidget(new KzLunarButton(
            dockX + (dockSize + dockGap) * 3, dockY, dockSize, dockSize,
            "▶", false, "REJOINDRE " + srvName.toUpperCase(),
            () -> {
                ServerData data = new ServerData(srvName, srvAddr, ServerData.Type.OTHER);
                ConnectScreen.startConnecting(this, mc, ServerAddress.parseString(srvAddr), data, false, null);
            }
        ));

        // 5. Cycle KZ Theme right from the main menu
        addRenderableWidget(new KzLunarButton(
            dockX + (dockSize + dockGap) * 4, dockY, dockSize, dockSize,
            "◈", false, "THÈME : " + st.themeLabel,
            () -> {
                cycleTheme(st);
                rebuildWidgets();
            }
        ));

        // 6. Minecraft Realms
        addRenderableWidget(new KzLunarButton(
            dockX + (dockSize + dockGap) * 5, dockY, dockSize, dockSize,
            "❖", false, "MINECRAFT REALMS",
            () -> mc.setScreen(new RealmsMainScreen(this))
        ));
    }

    private static void cycleTheme(KzState st) {
        int next = 0;
        for (int i = 0; i < THEME_CYCLE.length; i++) {
            if (THEME_CYCLE[i][0].equals(st.theme)) {
                next = (i + 1) % THEME_CYCLE.length;
                break;
            }
        }
        String[] t = THEME_CYCLE[next];
        st.applyThemePreset(t[0], t[1], Integer.parseInt(t[2], 16), Integer.parseInt(t[3], 16));
    }

    @Override
    public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        KzState st = KzState.INSTANCE;

        // 1. Full-screen blurred scenic wallpaper with subtle mouse parallax
        float pxOff = (mouseX - this.width * 0.5f) * 0.012f;
        float pyOff = (mouseY - this.height * 0.5f) * 0.012f;
        int bx = Math.round(pxOff) - 8;
        int by = Math.round(pyOff) - 8;
        g.blit(RenderType::guiTextured, BG_TEX, bx, by, 0f, 0f, this.width + 16, this.height + 16, 480, 270, 480, 270);

        // 2. Subtle theme-colored atmospheric top glow + bottom dark vignette
        g.fillGradient(0, 0, this.width, this.height / 2, KzState.argb(42, st.accentRgb), 0x00000000);
        g.fillGradient(0, this.height / 2, this.width, this.height, 0x00000000, 0x9906080C);

        // 3. Gentle floating ambient particles
        long ms = System.currentTimeMillis();
        for (int i = 0; i < 16; i++) {
            float speed = 0.012f + (i % 4) * 0.004f;
            int x = (int) (((i * 137 + ms * speed * 0.4f) % Math.max(1, this.width)));
            int y = this.height - (int) (((i * 89 + ms * speed) % Math.max(1, this.height)));
            int alpha = 45 + (i % 3) * 30;
            int col = (i % 2 == 0) ? st.accent(alpha) : (alpha << 24) | 0xFFFFFF;
            int sz = (i % 3 == 0) ? 2 : 1;
            g.fill(x, y, x + sz, y + sz, col);
        }
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        renderBackground(g, mouseX, mouseY, partialTick);

        KzState st = KzState.INSTANCE;
        int cx = this.width / 2;
        int crestSize = 54;
        int crestY = this.height / 2 - 86;

        // Centerpiece K4ZOKU Hexagonal Crest + Spaced Brand Title (Lunar style)
        g.blit(RenderType::guiTextured, CREST_TEX, cx - crestSize / 2, crestY, 0f, 0f, crestSize, crestSize, 128, 128, 128, 128);
        String brand = "K Z   C L I E N T";
        g.drawString(this.font, brand, cx - this.font.width(brand) / 2, crestY + crestSize + 6, 0xFFF8FAFC, true);

        // Subtle accent underline beneath KZ CLIENT
        g.fill(cx - 22, crestY + crestSize + 18, cx + 22, crestY + crestSize + 19, st.accent(210));

        // Bottom-left Discord-style player badge + version footer (safe from top-left Discord overlay!)
        KzHudRenderer.renderDiscordProfilePillLeft(g, this.font, 10, this.height - 36, st);
        String ver = "KZ Client 1.21.4 (" + st.themeLabel + "/K4ZOKU)";
        g.drawString(this.font, ver, 10, this.height - 13, 0x99CBD5E1, true);

        // Bottom-right copyright footer
        String copy = "Copyright Mojang AB. Do not distribute!";
        g.drawString(this.font, copy, this.width - this.font.width(copy) - 10, this.height - 13, 0x7794A3B8, true);

        super.render(g, mouseX, mouseY, partialTick);
        KzHudRenderer.renderToast(g, this.font, this.width, st);
    }
}
