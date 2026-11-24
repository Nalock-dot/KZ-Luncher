package fr.k4zoku.kzclient;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.inventory.InventoryScreen;
import net.minecraft.network.chat.Component;

/**
 * In-game & menu KZ-Luncher Client overlay (opened via Right Shift or Title/Pause buttons).
 */
public final class KzClientScreen extends Screen {
    private final Screen parent;
    private int activeTab = 0; // 0 = HUD, 1 = Cosmétiques 3D, 2 = Commandes Solo Live

    public KzClientScreen(Screen parent) {
        super(Component.literal("KZ-Luncher Client"));
        this.parent = parent;
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    @Override
    protected void init() {
        clearWidgets();
        KzState st = KzState.INSTANCE;
        st.reloadIfChanged(false);

        int panelW = Math.min(430, this.width - 24);
        int panelH = Math.min(266, this.height - 24);
        int px = (this.width - panelW) / 2;
        int py = (this.height - panelH) / 2;

        // Top tab bar
        int tabY = py + 32;
        int tabW = (panelW - 32) / 3;
        addRenderableWidget(Button.builder(
            Component.literal((activeTab == 0 ? "● " : "") + "HUD Tactique"),
            b -> { activeTab = 0; rebuildWidgets(); }
        ).bounds(px + 12, tabY, tabW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal((activeTab == 1 ? "● " : "") + "Casier K4ZOKU 3D"),
            b -> { activeTab = 1; rebuildWidgets(); }
        ).bounds(px + 16 + tabW, tabY, tabW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal((activeTab == 2 ? "● " : "") + "Commandes Solo"),
            b -> { activeTab = 2; rebuildWidgets(); }
        ).bounds(px + 20 + tabW * 2, tabY, tabW, 20).build());

        int bodyY = py + 60;

        if (activeTab == 0) {
            buildHudTab(px, bodyY, panelW, st);
        } else if (activeTab == 1) {
            buildCosmeticsTab(px, bodyY, panelW, st);
        } else {
            buildSoloCommandsTab(px, bodyY, panelW, st);
        }

        // Close button
        addRenderableWidget(Button.builder(
            Component.literal("Fermer [Échap]"),
            b -> onClose()
        ).bounds(px + panelW - 106, py + panelH - 26, 94, 18).build());
    }

    private void buildHudTab(int px, int bodyY, int panelW, KzState st) {
        int colW = (panelW - 30) / 2;
        int c1 = px + 12;
        int c2 = px + 18 + colW;

        addRenderableWidget(Button.builder(
            Component.literal("HUD Global : " + onOff(st.hudEnabled)),
            b -> { st.hudEnabled = !st.hudEnabled; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c1, bodyY, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Position : " + (st.hudRightSide ? "Haut-Droite" : "Haut-Gauche")),
            b -> { st.hudRightSide = !st.hudRightSide; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c2, bodyY, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Badge KZ Thème : " + onOff(st.hudWatermark)),
            b -> { st.hudWatermark = !st.hudWatermark; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c1, bodyY + 25, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Compteur FPS : " + onOff(st.hudFps)),
            b -> { st.hudFps = !st.hudFps; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c2, bodyY + 25, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Compteur CPS (G/D) : " + onOff(st.hudCps)),
            b -> { st.hudCps = !st.hudCps; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c1, bodyY + 50, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Coordonnées XYZ : " + onOff(st.hudCoords)),
            b -> { st.hudCoords = !st.hudCoords; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c2, bodyY + 50, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Keystrokes ZQSD : " + onOff(st.hudKeystrokes)),
            b -> { st.hudKeystrokes = !st.hudKeystrokes; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c1, bodyY + 75, colW, 20).build());

        addRenderableWidget(Button.builder(
            Component.literal("Durabilité Armure : " + onOff(st.hudArmor)),
            b -> { st.hudArmor = !st.hudArmor; st.saveToDisk(); rebuildWidgets(); }
        ).bounds(c2, bodyY + 75, colW, 20).build());

        // Theme quick selector row synced with KZ-Luncher!
        int ty = bodyY + 112;
        int tw = (panelW - 34) / 6;
        String[][] themes = {
            {"aurora", "KZ CARBON", "22c55e", "141a17", "Carbon"},
            {"crimson", "CRIMSON", "e11d48", "1d1318", "Crimson"},
            {"emerald", "COBALT", "3b82f6", "131b2e", "Cobalt"},
            {"nebula", "AMBER", "f59e0b", "1f1911", "Amber"},
            {"frost", "MONO", "e4e4e7", "17191f", "Mono"},
            {"cozy", "COZY", "f9a8d4", "2a2032", "Cozy"}
        };
        for (int i = 0; i < themes.length; i++) {
            final String[] t = themes[i];
            int accent = Integer.parseInt(t[2], 16);
            int surf = Integer.parseInt(t[3], 16);
            addRenderableWidget(Button.builder(
                Component.literal((st.theme.equals(t[0]) ? "★ " : "") + t[4]),
                b -> { st.applyThemePreset(t[0], t[1], accent, surf); rebuildWidgets(); }
            ).bounds(px + 12 + i * (tw + 2), ty, tw, 18).build());
        }
    }

    private void buildCosmeticsTab(int px, int bodyY, int panelW, KzState st) {
        boolean hasPlayer = Minecraft.getInstance().player != null;
        int listW = hasPlayer ? (panelW - 134) : (panelW - 24);
        int bx = px + 12;

        String[][] slots = {
            {"cape", "Cape"},
            {"wings", "Ailes"},
            {"hat", "Tête"},
            {"face", "Visage"},
            {"outfit", "Style/Dos"},
            {"aura", "Aura"}
        };
        for (int i = 0; i < slots.length; i++) {
            final String slotKey = slots[i][0];
            final String slotTitle = slots[i][1];
            addRenderableWidget(Button.builder(
                Component.literal(slotTitle + " : " + st.getCosmeticLabel(slotKey)),
                b -> { st.cycleCosmetic(slotKey); rebuildWidgets(); }
            ).bounds(bx, bodyY + i * 23, listW, 20).build());
        }
    }

    private void buildSoloCommandsTab(int px, int bodyY, int panelW, KzState st) {
        boolean solo = Minecraft.getInstance().getSingleplayerServer() != null;
        int colW = (panelW - 32) / 3;
        int c1 = px + 12;
        int c2 = c1 + colW + 4;
        int c3 = c2 + colW + 4;

        Button bDay = Button.builder(Component.literal("☀ Mettre le Jour"), b -> KzLiveSoloActions.setDayTime(1000L, "Heure : Jour !"))
            .bounds(c1, bodyY, colW, 20).build();
        Button bNight = Button.builder(Component.literal("☾ Mettre la Nuit"), b -> KzLiveSoloActions.setDayTime(13000L, "Heure : Nuit !"))
            .bounds(c2, bodyY, colW, 20).build();
        Button bWeather = Button.builder(Component.literal("☁ Temps Clair"), b -> KzLiveSoloActions.clearWeather())
            .bounds(c3, bodyY, colW, 20).build();

        Button bSurv = Button.builder(Component.literal("Mode Survie"), b -> KzLiveSoloActions.setGameMode(0))
            .bounds(c1, bodyY + 25, colW, 20).build();
        Button bCrea = Button.builder(Component.literal("Mode Créatif"), b -> KzLiveSoloActions.setGameMode(1))
            .bounds(c2, bodyY + 25, colW, 20).build();
        Button bSpec = Button.builder(Component.literal("Mode Spectateur"), b -> KzLiveSoloActions.setGameMode(3))
            .bounds(c3, bodyY + 25, colW, 20).build();

        Button bHeal = Button.builder(Component.literal("❤ Soigner + Faim"), b -> KzLiveSoloActions.healPlayer())
            .bounds(c1, bodyY + 50, colW, 20).build();
        Button bXp = Button.builder(Component.literal("✦ +30 Niveaux XP"), b -> KzLiveSoloActions.addXpLevels(30))
            .bounds(c2, bodyY + 50, colW, 20).build();
        Button bKeep = Button.builder(
            Component.literal("KeepInv : " + (KzLiveSoloActions.getKeepInventory() ? "ON" : "OFF")),
            b -> { KzLiveSoloActions.toggleKeepInventory(); rebuildWidgets(); }
        ).bounds(c3, bodyY + 50, colW, 20).build();

        Button bDayCycle = Button.builder(
            Component.literal("Cycle Jour : " + (KzLiveSoloActions.getDaylightCycle() ? "ON" : "OFF")),
            b -> { KzLiveSoloActions.toggleDaylightCycle(); rebuildWidgets(); }
        ).bounds(c1, bodyY + 75, colW, 20).build();
        Button bMobGrief = Button.builder(
            Component.literal("MobGrief : " + (KzLiveSoloActions.getMobGriefing() ? "ON" : "OFF")),
            b -> { KzLiveSoloActions.toggleMobGriefing(); rebuildWidgets(); }
        ).bounds(c2, bodyY + 75, colW, 20).build();
        Button bAdv = Button.builder(Component.literal("Mode Aventure"), b -> KzLiveSoloActions.setGameMode(2))
            .bounds(c3, bodyY + 75, colW, 20).build();

        for (Button btn : new Button[]{bDay, bNight, bWeather, bSurv, bCrea, bSpec, bHeal, bXp, bKeep, bDayCycle, bMobGrief, bAdv}) {
            btn.active = solo;
            addRenderableWidget(btn);
        }
    }

    @Override
    public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        // Subtle dark backdrop without heavy blur lag
        g.fill(0, 0, this.width, this.height, 0x9606080B);
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        renderBackground(g, mouseX, mouseY, partialTick);

        KzState st = KzState.INSTANCE;
        int panelW = Math.min(430, this.width - 24);
        int panelH = Math.min(266, this.height - 24);
        int px = (this.width - panelW) / 2;
        int py = (this.height - panelH) / 2;

        // Matte KZ-Luncher modal card
        g.fill(px, py, px + panelW, py + panelH, st.surface(242));
        g.renderOutline(px, py, panelW, panelH, st.accent(215));
        g.fill(px, py, px + panelW, py + 3, st.accent(255));

        // Header emblem + title + theme badge
        g.fill(px + 12, py + 9, px + 28, py + 25, st.accent(55));
        g.renderOutline(px + 12, py + 9, 16, 16, st.accent(220));
        g.drawString(this.font, "K", px + 17, py + 13, st.accent(255), true);
        g.drawString(this.font, "KZ-LUNCHER CLIENT  ·  " + st.themeLabel, px + 34, py + 13, 0xFFF9FAFB, true);

        if (activeTab == 0) {
            g.drawString(this.font, "Couleur d'accent (synchronisée avec KZ-Luncher) :", px + 12, py + 160, 0xFFA1A7B5, false);
        } else if (activeTab == 1 && Minecraft.getInstance().player != null) {
            // Live 3D Player Doll box on the right
            int boxX1 = px + panelW - 112;
            int boxY1 = py + 60;
            int boxX2 = px + panelW - 12;
            int boxY2 = py + 196;
            g.fill(boxX1, boxY1, boxX2, boxY2, 0x88090B0E);
            g.renderOutline(boxX1, boxY1, boxX2 - boxX1, boxY2 - boxY1, KzState.argb(120, st.accentRgb));
            g.drawCenteredString(this.font, "Aperçu 3D (F5)", (boxX1 + boxX2) / 2, boxY1 + 5, 0xFFA1A7B5);
            InventoryScreen.renderEntityInInventoryFollowsMouse(
                g, boxX1 + 6, boxY1 + 16, boxX2 - 6, boxY2 - 6, 46, 0.0625F, mouseX, mouseY, Minecraft.getInstance().player
            );
        } else if (activeTab == 2 && Minecraft.getInstance().getSingleplayerServer() == null) {
            g.drawCenteredString(
                this.font,
                "Entre dans un monde Solo pour utiliser les actions en direct.",
                px + panelW / 2,
                py + 172,
                0xFFFBBF24
            );
        }

        g.drawString(this.font, "Raccourci : Shift Droit", px + 12, py + panelH - 21, 0xFF71717A, false);

        super.render(g, mouseX, mouseY, partialTick);
        KzHudRenderer.renderToast(g, this.font, this.width, st);
    }

    @Override
    public void onClose() {
        if (this.minecraft != null) {
            this.minecraft.setScreen(this.parent);
        }
    }

    private static String onOff(boolean v) {
        return v ? "ACTIF" : "OFF";
    }
}
