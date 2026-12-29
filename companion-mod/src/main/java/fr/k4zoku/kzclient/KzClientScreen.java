package fr.k4zoku.kzclient;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.inventory.InventoryScreen;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;

import java.util.function.BooleanSupplier;

/**
 * Lunar Client-inspired Mods, 3D Cosmetics, Solo Live & Themes Menu (opened via Right Shift).
 * Zero vanilla stone buttons — custom dark matte UI with green/red outlined module cards.
 */
public final class KzClientScreen extends Screen {
    private static final ResourceLocation CREST_TEX = ResourceLocation.fromNamespaceAndPath(
        "kzclient", "textures/gui/kz_crest.png"
    );

    private final Screen parent;
    private int activeTab;       // 0 = MODS, 1 = COSMÉTIQUES, 2 = SOLO LIVE, 3 = THÈMES
    private int modCategory = 0; // 0 = ALL, 1 = HUD, 2 = GAMEPLAY

    public KzClientScreen(Screen parent, int initialTab) {
        super(Component.literal("KZ Client"));
        this.parent = parent;
        this.activeTab = initialTab;
    }

    public KzClientScreen(Screen parent) {
        this(parent, 0);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    private int panelW() { return Math.min(484, this.width - 20); }
    private int panelH() { return Math.min(286, this.height - 20); }
    private int panelX() { return (this.width - panelW()) / 2; }
    private int panelY() { return (this.height - panelH()) / 2; }

    @Override
    protected void init() {
        clearWidgets();
        KzState st = KzState.INSTANCE;
        st.reloadIfChanged(false);

        int px = panelX();
        int py = panelY();
        int pw = panelW();
        int ph = panelH();

        // 1. Top Centered Header Tabs (MODS | COSMÉTIQUES | SOLO LIVE | THÈMES) + [✕]
        String[] topTabs = {"M O D S", "C O S M É T I Q U E S", "S O L O   L I V E", "T H È M E S"};
        int[] tabWidths = {64, 108, 86, 72};
        int totalTw = 0;
        for (int w : tabWidths) totalTw += w + 6;
        int tx = px + (pw - totalTw) / 2 + 18;
        for (int i = 0; i < topTabs.length; i++) {
            final int tabIdx = i;
            addRenderableWidget(new HeaderTabButton(tx, py + 7, tabWidths[i], 18, topTabs[i], activeTab == i, () -> {
                activeTab = tabIdx;
                rebuildWidgets();
            }));
            tx += tabWidths[i] + 6;
        }

        // Top-right close [✕]
        addRenderableWidget(new KzLunarButton(px + pw - 26, py + 7, 18, 18, "✕", false, this::onClose));

        // 2. Left Sidebar Profiles (just like Lunar Screenshot 2: Default, Arena PvP, Survie Chill, Stream)
        int sideW = 104;
        int sideX = px + 8;
        int sideY = py + 38;
        String[][] profiles = {
            {"Default", "◈ Default"},
            {"PvP", "⚔ Arena PvP"},
            {"Survie", "🌲 Survie Chill"},
            {"Stream", "🎥 Stream HUD"}
        };
        for (int i = 0; i < profiles.length; i++) {
            final String pKey = profiles[i][0];
            final String pLbl = profiles[i][1];
            addRenderableWidget(new SidebarProfileButton(
                sideX, sideY + i * 23, sideW, 20, pLbl, pKey.equals(st.activeProfile),
                () -> {
                    applyModProfile(st, pKey);
                    rebuildWidgets();
                }
            ));
        }

        // Bottom-left blue/accent "EDIT HUD LAYOUT" button (Lunar style drag & drop editor!)
        addRenderableWidget(new KzLunarButton(
            sideX, py + ph - 28, sideW, 20,
            "EDIT HUD LAYOUT",
            true,
            () -> {
                if (this.minecraft != null) {
                    this.minecraft.setScreen(new KzHudEditorScreen(this));
                }
            }
        ));

        // 3. Main Content Area (right of sidebar)
        int contentX = px + sideW + 18;
        int contentY = py + 38;
        int contentW = pw - sideW - 26;

        if (activeTab == 0) {
            buildModsGrid(contentX, contentY, contentW, st);
        } else if (activeTab == 1) {
            buildCosmeticsGrid(contentX, contentY, contentW, st);
        } else if (activeTab == 2) {
            buildSoloLiveGrid(contentX, contentY, contentW);
        } else {
            buildThemesGrid(contentX, contentY, contentW, st);
        }
    }

    private void applyModProfile(KzState st, String profile) {
        st.activeProfile = profile;
        st.hudEnabled = true;
        switch (profile) {
            case "PvP" -> {
                st.hudFps = true; st.hudCps = true; st.hudPing = true; st.hudKeystrokes = true;
                st.hudArmor = true; st.modPotionHud = true; st.hudCoords = false; st.hudBiome = false;
                st.modToggleSprint = true; st.modZoom = true; st.hudWatermark = true;
            }
            case "Survie" -> {
                st.hudFps = true; st.hudCps = false; st.hudPing = false; st.hudKeystrokes = false;
                st.hudArmor = true; st.modPotionHud = true; st.hudCoords = true; st.hudBiome = true;
                st.modToggleSprint = true; st.modZoom = true; st.hudWatermark = true;
            }
            case "Stream" -> {
                st.hudFps = true; st.hudCps = true; st.hudPing = false; st.hudKeystrokes = false;
                st.hudArmor = false; st.modPotionHud = false; st.hudCoords = false; st.hudBiome = false;
                st.modToggleSprint = true; st.modZoom = true; st.hudWatermark = true;
            }
            default -> {
                st.hudFps = true; st.hudCps = true; st.hudPing = true; st.hudKeystrokes = true;
                st.hudArmor = true; st.modPotionHud = true; st.hudCoords = true; st.hudBiome = false;
                st.modToggleSprint = true; st.modZoom = true; st.hudWatermark = true;
            }
        }
        st.saveToDisk();
        st.showToast("Profil chargé : " + profile);
    }

    private void buildModsGrid(int cx, int cy, int cw, KzState st) {
        // Filter pills row (ALL | HUD | GAMEPLAY | HUD GLOBAL)
        String[] cats = {"ALL", "HUD", "GAMEPLAY"};
        int pillX = cx;
        for (int i = 0; i < cats.length; i++) {
            final int ci = i;
            addRenderableWidget(new FilterPillButton(pillX, cy, 56, 16, cats[i], modCategory == i, () -> {
                modCategory = ci;
                rebuildWidgets();
            }));
            pillX += 60;
        }
        addRenderableWidget(new FilterPillButton(
            cx + cw - 86, cy, 86, 16,
            st.hudEnabled ? "HUD : ACTIF" : "HUD : COUPÉ",
            st.hudEnabled,
            () -> { st.hudEnabled = !st.hudEnabled; st.saveToDisk(); rebuildWidgets(); }
        ));

        record ModDef(String icon, String name, int cat, BooleanSupplier state, Runnable toggle) {}
        ModDef[] allMods = {
            new ModDef("⚡", "FPS", 1, () -> st.hudFps, () -> st.hudFps = !st.hudFps),
            new ModDef("🖱", "CPS", 1, () -> st.hudCps, () -> st.hudCps = !st.hudCps),
            new ModDef("📶", "Ping HUD", 1, () -> st.hudPing, () -> st.hudPing = !st.hudPing),
            new ModDef("⌨", "Key Strokes", 1, () -> st.hudKeystrokes, () -> st.hudKeystrokes = !st.hudKeystrokes),
            new ModDef("🧭", "Coordinates", 1, () -> st.hudCoords, () -> st.hudCoords = !st.hudCoords),
            new ModDef("🌿", "Biome HUD", 1, () -> st.hudBiome, () -> st.hudBiome = !st.hudBiome),
            new ModDef("🛡", "Armor Status", 1, () -> st.hudArmor, () -> st.hudArmor = !st.hudArmor),
            new ModDef("🧪", "Potion Effects", 1, () -> st.modPotionHud, () -> st.modPotionHud = !st.modPotionHud),
            new ModDef("🏃", "Toggle Sprint", 2, () -> st.modToggleSprint, () -> st.modToggleSprint = !st.modToggleSprint),
            new ModDef("🔍", "Zoom [C]", 2, () -> st.modZoom, () -> st.modZoom = !st.modZoom),
            new ModDef("☀", "Fullbright [G]", 2, () -> st.modFullbright, () -> st.modFullbright = !st.modFullbright),
            new ModDef("👁", "Freelook [ALT]", 2, () -> st.modFreelook, () -> st.modFreelook = !st.modFreelook),
            new ModDef("✛", "Crosshair+", 1, () -> st.modCustomCrosshair, () -> st.modCustomCrosshair = !st.modCustomCrosshair),
            new ModDef("◆", "Waypoints [N]", 1, () -> st.hudWaypoints, () -> st.hudWaypoints = !st.hudWaypoints),
            new ModDef("🧭", "Boussole", 1, () -> st.hudCompass, () -> st.hudCompass = !st.hudCompass),
            new ModDef("🕒", "Horloge", 1, () -> st.hudClock, () -> st.hudClock = !st.hudClock),
            new ModDef("★", "Auto-GG", 2, () -> st.modAutoGg, () -> st.modAutoGg = !st.modAutoGg),
            new ModDef("✦", "KZ Watermark", 1, () -> st.hudWatermark, () -> st.hudWatermark = !st.hudWatermark)
        };

        int cols = 3;
        int gap = 4;
        int cardW = (cw - gap * (cols - 1)) / cols;
        int cardH = 22;
        int startY = cy + 20;
        int idx = 0;

        for (ModDef m : allMods) {
            if (modCategory != 0 && m.cat() != modCategory) continue;
            int col = idx % cols;
            int row = idx / cols;
            addRenderableWidget(new LunarModCard(
                cx + col * (cardW + gap),
                startY + row * (cardH + gap),
                cardW,
                cardH,
                m.icon(),
                m.name(),
                m.state().getAsBoolean(),
                () -> {
                    m.toggle().run();
                    st.saveToDisk();
                    rebuildWidgets();
                }
            ));
            idx++;
        }
    }

    private void buildCosmeticsGrid(int cx, int cy, int cw, KzState st) {
        boolean hasPlayer = Minecraft.getInstance().player != null;
        int gridW = hasPlayer ? (cw - 104) : cw;
        int cols = 2;
        int gap = 6;
        int cardW = (gridW - gap) / cols;
        int cardH = 30;

        String[][] slots = {
            {"cape", "🧣", "Cape"},
            {"wings", "🦋", "Ailes"},
            {"hat", "👑", "Tête"},
            {"face", "🕶", "Visage"},
            {"outfit", "⚔", "Style / Dos"},
            {"aura", "✧", "Aura"}
        };

        for (int i = 0; i < slots.length; i++) {
            final String slotKey = slots[i][0];
            final String icon = slots[i][1];
            final String title = slots[i][2];
            boolean equipped = !st.equipped.getOrDefault(slotKey, "").isEmpty();
            String label = title + ": " + st.getCosmeticLabel(slotKey);
            int col = i % cols;
            int row = i / cols;
            addRenderableWidget(new LunarModCard(
                cx + col * (cardW + gap),
                cy + row * (cardH + gap),
                cardW,
                cardH,
                icon,
                label,
                equipped,
                () -> {
                    st.cycleCosmetic(slotKey);
                    rebuildWidgets();
                }
            ));
        }

        // Cosmetic Accent Color Swatches below the 6 cards
        int[] palette = {0x22C55E, 0xE11D48, 0x3B82F6, 0xF59E0B, 0xF9A8D4, 0xA855F7, 0xFFFFFF};
        int swY = cy + 3 * (cardH + gap) + 18;
        for (int i = 0; i < palette.length; i++) {
            final int colRgb = palette[i];
            addRenderableWidget(new ColorSwatchButton(
                cx + i * 24, swY, 20, 18, colRgb, (st.cosmeticRgb & 0xFFFFFF) == colRgb,
                () -> {
                    st.cosmeticRgb = colRgb;
                    st.saveToDisk();
                    rebuildWidgets();
                }
            ));
        }

        addRenderableWidget(new KzLunarButton(
            cx + palette.length * 24 + 6, swY, 78, 18,
            "TOUT RETIRER", false,
            () -> {
                for (String s : KzState.CATALOG.keySet()) st.equipped.put(s, "");
                st.saveToDisk();
                rebuildWidgets();
            }
        ));
    }

    private void buildSoloLiveGrid(int cx, int cy, int cw) {
        Minecraft mc = Minecraft.getInstance();
        boolean solo = mc.getSingleplayerServer() != null;
        int cols = 3;
        int gap = 5;
        int cardW = (cw - gap * (cols - 1)) / cols;
        int cardH = 26;

        Object[][] actions = {
            {"☀", "Mettre le Jour", true, (Runnable) () -> KzLiveSoloActions.setDayTime(1000L, "Heure : Jour !")},
            {"☾", "Mettre la Nuit", true, (Runnable) () -> KzLiveSoloActions.setDayTime(13000L, "Heure : Nuit !")},
            {"☁", "Temps Clair", true, (Runnable) KzLiveSoloActions::clearWeather},
            {"⚔", "Mode Survie", true, (Runnable) () -> KzLiveSoloActions.setGameMode(0)},
            {"✦", "Mode Créatif", true, (Runnable) () -> KzLiveSoloActions.setGameMode(1)},
            {"👁", "Spectateur", true, (Runnable) () -> KzLiveSoloActions.setGameMode(3)},
            {"❤", "Soigner 20❤", true, (Runnable) KzLiveSoloActions::healPlayer},
            {"★", "+30 Niveaux XP", true, (Runnable) () -> KzLiveSoloActions.addXpLevels(30)},
            {"🛡", "KeepInventory", KzLiveSoloActions.getKeepInventory(), (Runnable) () -> { KzLiveSoloActions.toggleKeepInventory(); rebuildWidgets(); }},
            {"⟳", "Cycle Jour", KzLiveSoloActions.getDaylightCycle(), (Runnable) () -> { KzLiveSoloActions.toggleDaylightCycle(); rebuildWidgets(); }},
            {"💥", "MobGriefing", KzLiveSoloActions.getMobGriefing(), (Runnable) () -> { KzLiveSoloActions.toggleMobGriefing(); rebuildWidgets(); }},
            {"🗺", "Mode Aventure", true, (Runnable) () -> KzLiveSoloActions.setGameMode(2)}
        };

        for (int i = 0; i < actions.length; i++) {
            int col = i % cols;
            int row = i / cols;
            LunarModCard card = new LunarModCard(
                cx + col * (cardW + gap),
                cy + row * (cardH + gap),
                cardW,
                cardH,
                (String) actions[i][0],
                (String) actions[i][1],
                (Boolean) actions[i][2],
                (Runnable) actions[i][3]
            );
            card.active = solo;
            addRenderableWidget(card);
        }

        // Row 5: Quick Audio Mixer (1-click Mute/Unmute)
        int mixY = cy + 4 * (cardH + gap) + 6;
        net.minecraft.sounds.SoundSource[] sources = {
            net.minecraft.sounds.SoundSource.WEATHER,
            net.minecraft.sounds.SoundSource.HOSTILE,
            net.minecraft.sounds.SoundSource.MUSIC,
            net.minecraft.sounds.SoundSource.AMBIENT
        };
        String[] labels = {"Météo", "Hostiles", "Musique", "Ambiance"};
        int mw = (cw - gap * 3) / 4;
        for (int i = 0; i < sources.length; i++) {
            final net.minecraft.sounds.SoundSource src = sources[i];
            final String lbl = labels[i];
            double vol = mc.options.getSoundSourceVolume(src);
            boolean active = vol > 0.01;
            addRenderableWidget(new KzLunarButton(
                cx + i * (mw + gap), mixY, mw, 18,
                (active ? "🔊 " : "🔇 ") + lbl, active,
                () -> {
                    mc.options.getSoundSourceOptionInstance(src).set(active ? 0.0 : 1.0);
                    mc.options.save();
                    rebuildWidgets();
                }
            ));
        }

        // Row 6: Quick Waypoints Manager
        int wpY = mixY + 23;
        KzState st = KzState.INSTANCE;
        int ww = (cw - gap * 2) / 3;
        addRenderableWidget(new KzLunarButton(cx, wpY, ww, 18, "+ Poser WP", true, () -> {
            if (mc.player != null) {
                int idx = st.waypoints.size() + 1;
                st.waypoints.add(new KzState.Waypoint("WP #" + idx, mc.player.getBlockX(), mc.player.getBlockY(), mc.player.getBlockZ()));
                st.saveToDisk();
                st.showToast("Waypoint posé : WP #" + idx);
                rebuildWidgets();
            }
        }));
        addRenderableWidget(new KzLunarButton(cx + ww + gap, wpY, ww, 18, "Effacer dernier (" + st.waypoints.size() + ")", false, () -> {
            if (!st.waypoints.isEmpty()) {
                st.waypoints.remove(st.waypoints.size() - 1);
                st.saveToDisk();
                rebuildWidgets();
            }
        }));
        addRenderableWidget(new KzLunarButton(cx + (ww + gap) * 2, wpY, ww, 18, "Vider WP", false, () -> {
            st.waypoints.clear();
            st.saveToDisk();
            rebuildWidgets();
        }));
    }

    private void buildThemesGrid(int cx, int cy, int cw, KzState st) {
        String[][] themes = {
            {"aurora", "KZ CARBON", "22c55e", "141a17", "KZ Carbon (Vert)"},
            {"crimson", "CRIMSON", "e11d48", "1d1318", "Crimson (Rouge)"},
            {"emerald", "COBALT", "3b82f6", "131b2e", "Cobalt (Bleu)"},
            {"nebula", "AMBER", "f59e0b", "1f1911", "Amber (Or)"},
            {"frost", "MONO", "e4e4e7", "17191f", "Monochrome"},
            {"cozy", "COZY", "f9a8d4", "2a2032", "Cozy Pastel"}
        };
        int cols = 2;
        int gap = 8;
        int cardW = (cw - gap) / cols;
        int cardH = 36;
        for (int i = 0; i < themes.length; i++) {
            final String[] t = themes[i];
            int accent = Integer.parseInt(t[2], 16);
            int surf = Integer.parseInt(t[3], 16);
            boolean active = st.theme.equals(t[0]);
            int col = i % cols;
            int row = i / cols;
            addRenderableWidget(new LunarModCard(
                cx + col * (cardW + gap),
                cy + row * (cardH + gap),
                cardW,
                cardH,
                "●",
                t[4],
                active,
                () -> {
                    st.applyThemePreset(t[0], t[1], accent, surf);
                    rebuildWidgets();
                }
            ));
        }
    }

    @Override
    public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        g.fill(0, 0, this.width, this.height, 0xA805070A);
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        renderBackground(g, mouseX, mouseY, partialTick);

        KzState st = KzState.INSTANCE;
        int px = panelX();
        int py = panelY();
        int pw = panelW();
        int ph = panelH();
        int sideW = 104;

        // Main dark matte Lunar window shell
        g.fill(px, py, px + pw, py + ph, 0xF4101218);
        // Header bar
        g.fill(px, py, px + pw, py + 30, 0xFA0B0D12);
        g.fill(px, py + 30, px + pw, py + 31, 0x24FFFFFF);
        // Left sidebar background
        g.fill(px, py + 31, px + sideW + 14, py + ph, 0xF60C0E13);
        g.fill(px + sideW + 14, py + 31, px + sideW + 15, py + ph, 0x1EFFFFFF);
        // Outer crisp border with subtle top accent line
        g.renderOutline(px, py, pw, ph, 0x38FFFFFF);
        g.fill(px, py, px + pw, py + 2, st.accent(235));

        // Top-left mini KZ crest in header
        g.blit(RenderType::guiTextured, CREST_TEX, px + 10, py + 6, 0f, 0f, 18, 18, 128, 128, 128, 128);

        int contentX = px + sideW + 18;
        int contentY = py + 38;
        int contentW = pw - sideW - 26;

        if (activeTab == 1) {
            g.drawString(this.font, "Teinte des cosmétiques :", contentX, contentY + 112, 0xFF9CA3AF, false);
            if (Minecraft.getInstance().player != null) {
                int boxX1 = contentX + contentW - 96;
                int boxY1 = contentY;
                int boxX2 = contentX + contentW;
                int boxY2 = contentY + 146;
                g.fill(boxX1, boxY1, boxX2, boxY2, 0xCC0B0D12);
                g.renderOutline(boxX1, boxY1, boxX2 - boxX1, boxY2 - boxY1, KzState.argb(130, st.accentRgb));
                InventoryScreen.renderEntityInInventoryFollowsMouse(
                    g, boxX1 + 6, boxY1 + 10, boxX2 - 6, boxY2 - 6, 44, 0.0625F, mouseX, mouseY, Minecraft.getInstance().player
                );
            }
        } else if (activeTab == 2 && Minecraft.getInstance().getSingleplayerServer() == null) {
            g.drawString(
                this.font,
                "Entre dans un monde Solo pour exécuter ces commandes en direct.",
                contentX,
                py + ph - 22,
                0xFFFBBF24,
                false
            );
        }

        super.render(g, mouseX, mouseY, partialTick);
        KzHudRenderer.renderToast(g, this.font, this.width, st);
    }

    @Override
    public void onClose() {
        if (this.minecraft != null) {
            this.minecraft.setScreen(this.parent);
        }
    }

    // --- Custom Lunar UI Widgets ---

    private static final class HeaderTabButton extends AbstractButton {
        private final boolean selected;
        private final Runnable onClick;

        HeaderTabButton(int x, int y, int w, int h, String label, boolean selected, Runnable onClick) {
            super(x, y, w, h, Component.literal(label));
            this.selected = selected;
            this.onClick = onClick;
        }

        @Override
        public void onPress() { onClick.run(); }

        @Override
        protected void renderWidget(GuiGraphics g, int mx, int my, float pt) {
            KzState st = KzState.INSTANCE;
            boolean hov = isHoveredOrFocused();
            int bg = selected ? 0xFF242936 : (hov ? 0xFF1A1E28 : 0xFF13161E);
            int border = selected ? st.accent(225) : 0x2EFFFFFF;
            g.fill(getX(), getY(), getX() + getWidth(), getY() + getHeight(), bg);
            g.renderOutline(getX(), getY(), getWidth(), getHeight(), border);
            Font f = Minecraft.getInstance().font;
            String txt = getMessage().getString();
            int fg = selected ? 0xFFFFFFFF : (hov ? 0xFFE5E7EB : 0xFF9CA3AF);
            g.drawString(f, txt, getX() + (getWidth() - f.width(txt)) / 2, getY() + 5, fg, false);
        }

        @Override
        protected void updateWidgetNarration(NarrationElementOutput out) { defaultButtonNarrationText(out); }
    }

    private static final class SidebarProfileButton extends AbstractButton {
        private final boolean selected;
        private final Runnable onClick;

        SidebarProfileButton(int x, int y, int w, int h, String label, boolean selected, Runnable onClick) {
            super(x, y, w, h, Component.literal(label));
            this.selected = selected;
            this.onClick = onClick;
        }

        @Override
        public void onPress() { onClick.run(); }

        @Override
        protected void renderWidget(GuiGraphics g, int mx, int my, float pt) {
            KzState st = KzState.INSTANCE;
            boolean hov = isHoveredOrFocused();
            int bg = selected ? 0xFF232733 : (hov ? 0xFF181B24 : 0xFF11131A);
            int border = selected ? st.accent(200) : 0x22FFFFFF;
            g.fill(getX(), getY(), getX() + getWidth(), getY() + getHeight(), bg);
            g.renderOutline(getX(), getY(), getWidth(), getHeight(), border);
            if (selected) {
                g.fill(getX(), getY(), getX() + 2, getY() + getHeight(), st.accent(255));
            }
            Font f = Minecraft.getInstance().font;
            g.drawString(f, getMessage().getString(), getX() + 7, getY() + 6, selected ? 0xFFFFFFFF : 0xFFB0B7C3, false);
        }

        @Override
        protected void updateWidgetNarration(NarrationElementOutput out) { defaultButtonNarrationText(out); }
    }

    private static final class FilterPillButton extends AbstractButton {
        private final boolean selected;
        private final Runnable onClick;

        FilterPillButton(int x, int y, int w, int h, String label, boolean selected, Runnable onClick) {
            super(x, y, w, h, Component.literal(label));
            this.selected = selected;
            this.onClick = onClick;
        }

        @Override
        public void onPress() { onClick.run(); }

        @Override
        protected void renderWidget(GuiGraphics g, int mx, int my, float pt) {
            KzState st = KzState.INSTANCE;
            boolean hov = isHoveredOrFocused();
            int bg = selected ? st.accent(215) : (hov ? 0xFF252B3B : 0xFF1B202C);
            int fg = selected ? 0xFF090B0E : 0xFFE5E7EB;
            g.fill(getX(), getY(), getX() + getWidth(), getY() + getHeight(), bg);
            Font f = Minecraft.getInstance().font;
            String t = getMessage().getString();
            g.drawString(f, t, getX() + (getWidth() - f.width(t)) / 2, getY() + 4, fg, false);
        }

        @Override
        protected void updateWidgetNarration(NarrationElementOutput out) { defaultButtonNarrationText(out); }
    }

    /**
     * Iconic Lunar Module Card: dark body, green outline when ON, crimson outline when OFF, right separator + gear.
     */
    private static final class LunarModCard extends AbstractButton {
        private final String icon;
        private final String title;
        private final boolean enabledState;
        private final Runnable onClick;

        LunarModCard(int x, int y, int w, int h, String icon, String title, boolean enabledState, Runnable onClick) {
            super(x, y, w, h, Component.literal(title));
            this.icon = icon;
            this.title = title;
            this.enabledState = enabledState;
            this.onClick = onClick;
        }

        @Override
        public void onPress() {
            if (this.active) onClick.run();
        }

        @Override
        protected void renderWidget(GuiGraphics g, int mx, int my, float pt) {
            boolean hov = isHoveredOrFocused() && this.active;
            int x = getX();
            int y = getY();
            int w = getWidth();
            int h = getHeight();

            int bg = !this.active ? 0x8813151B : (hov ? 0xFF1E222D : 0xFF161922);
            int border = !this.active
                ? 0x33FFFFFF
                : (enabledState ? (hov ? 0xFF4ADE80 : 0xFF22C55E) : (hov ? 0xFFFB7185 : 0xFFBE123C));

            g.fill(x, y, x + w, y + h, bg);
            g.renderOutline(x, y, w, h, border);

            Font f = Minecraft.getInstance().font;
            int cy = y + (h - 8) / 2;
            g.drawString(f, icon, x + 7, cy, enabledState ? 0xFFE5E7EB : 0xFF9CA3AF, false);

            // Truncate title cleanly if card is narrow
            int maxTextW = w - 38;
            String shown = f.plainSubstrByWidth(title, Math.max(20, maxTextW));
            g.drawString(f, shown, x + 20, cy, !this.active ? 0xFF6B7280 : 0xFFD1D5DB, false);

            // Right divider + gear/indicator just like Lunar Screenshot 2
            int divX = x + w - 18;
            g.fill(divX, y + 6, divX + 1, y + h - 6, 0x26FFFFFF);
            g.drawString(f, "⚙", divX + 5, cy, enabledState ? 0xFF4ADE80 : 0xFF9CA3AF, false);
        }

        @Override
        protected void updateWidgetNarration(NarrationElementOutput out) { defaultButtonNarrationText(out); }
    }

    private static final class ColorSwatchButton extends AbstractButton {
        private final int rgb;
        private final boolean selected;
        private final Runnable onClick;

        ColorSwatchButton(int x, int y, int w, int h, int rgb, boolean selected, Runnable onClick) {
            super(x, y, w, h, Component.empty());
            this.rgb = rgb;
            this.selected = selected;
            this.onClick = onClick;
        }

        @Override
        public void onPress() { onClick.run(); }

        @Override
        protected void renderWidget(GuiGraphics g, int mx, int my, float pt) {
            g.fill(getX(), getY(), getX() + getWidth(), getY() + getHeight(), 0xFF000000 | rgb);
            int border = selected ? 0xFFFFFFFF : (isHoveredOrFocused() ? 0xB0FFFFFF : 0x44000000);
            g.renderOutline(getX(), getY(), getWidth(), getHeight(), border);
        }

        @Override
        protected void updateWidgetNarration(NarrationElementOutput out) { defaultButtonNarrationText(out); }
    }
}
