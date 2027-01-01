package fr.k4zoku.kzclient;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;

/**
 * Interactive Visual Drag-and-Drop HUD Layout Editor v2 (drag + mouse-wheel scale + opacity cycle).
 */
public final class KzHudEditorScreen extends Screen {
    private static final class HudBox {
        final String key;
        final String label;
        int x, y, w, h;
        float scale;

        HudBox(String key, String label, int x, int y, int w, int h, float scale) {
            this.key = key;
            this.label = label;
            this.x = x;
            this.y = y;
            this.w = w;
            this.h = h;
            this.scale = scale;
        }

        int scaledW() { return Math.max(24, Math.round(w * scale)); }
        int scaledH() { return Math.max(12, Math.round(h * scale)); }

        boolean contains(double mx, double my) {
            return mx >= x && mx <= x + scaledW() && my >= y && my <= y + scaledH();
        }
    }

    private final Screen parent;
    private final List<HudBox> boxes = new ArrayList<>();
    private HudBox dragging = null;
    private int dragOffX = 0;
    private int dragOffY = 0;

    public KzHudEditorScreen(Screen parent) {
        super(Component.literal("KZ HUD Layout Editor"));
        this.parent = parent;
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    @Override
    protected void init() {
        clearWidgets();
        boxes.clear();
        KzState st = KzState.INSTANCE;
        int sw = this.width;
        int sh = this.height;
        int defX = st.hudRightSide ? (sw - 172) : 8;

        // Same size and same place as in game.
        String stats = KzHudRenderer.statsLine(this.minecraft, st);
        int statsW = stats.isEmpty() ? 164 : this.font.width(stats) + 28;
        int statsX = st.hudRightSide ? (sw - statsW - 8) : 8;
        int top = KzHudRenderer.belowCompass(statsX, statsW, 8, sw, st);

        addBox("compass", "Boussole", (sw - KzHudRenderer.COMPASS_W) / 2, 8, KzHudRenderer.COMPASS_W, KzHudRenderer.COMPASS_H, st);
        addBox("stats", "KZ · FPS · CPS · Ping", statsX, top, statsW, 18, st);
        addBox("coords", "XYZ Coordonnées", defX, top + 22, 146, 17, st);
        addBox("biome", "Biome HUD", defX, top + 43, 116, 16, st);
        addBox("clock", "Horloge / Chrono", defX, top + 63, 112, 16, st);
        addBox("keystrokes", "Keystrokes", st.hudRightSide ? (sw - 72) : 8, top + 84, 64, 78, st);
        addBox("potions", "Potions HUD", defX, top + 168, 118, 22, st);
        addBox("armor", "Armor Status", sw / 2 + 96, sh - 84, 52, 76, st);
        int waypointsX = st.hudRightSide ? 8 : (sw - 138);
        addBox("waypoints", "Waypoints Solo", waypointsX, KzHudRenderer.belowCompass(waypointsX, 130, 8, sw, st), 130, 44, st);

        int btnY = sh - 28;
        int cx = sw / 2;
        int opPct = Math.round((st.hudOpacity / 255f) * 100f);
        addRenderableWidget(new KzLunarButton(cx - 210, btnY, 96, 20, st.hudRightSide ? "CÔTÉ : DROITE" : "CÔTÉ : GAUCHE", false, () -> {
            st.hudRightSide = !st.hudRightSide;
            st.hudPositions.clear();
            st.saveToDisk();
            init();
        }));
        addRenderableWidget(new KzLunarButton(cx - 108, btnY, 98, 20, "OPACITÉ : " + opPct + "%", false, () -> {
            st.hudOpacity = st.hudOpacity < 160 ? 195 : (st.hudOpacity < 215 ? 235 : 135);
            st.saveToDisk();
            init();
        }));
        addRenderableWidget(new KzLunarButton(cx - 4, btnY, 100, 20, "RÉINITIALISER", false, () -> {
            st.hudPositions.clear();
            st.hudScales.clear();
            st.hudOpacity = 215;
            st.saveToDisk();
            st.showToast("HUD réinitialisé par défaut !");
            init();
        }));
        addRenderableWidget(new KzLunarButton(cx + 102, btnY, 108, 20, "ENREGISTRER", true, () -> {
            for (HudBox b : boxes) {
                st.hudPositions.put(b.key, new int[]{b.x, b.y});
                st.hudScales.put(b.key, b.scale);
            }
            st.saveToDisk();
            st.showToast("Position & taille du HUD sauvegardées !");
            onClose();
        }));
    }

    private void addBox(String key, String label, int defX, int defY, int w, int h, KzState st) {
        int[] saved = st.hudPositions.get(key);
        float sc = st.hudScales.getOrDefault(key, 1.0f);
        int x = saved != null ? Math.max(2, Math.min(this.width - Math.round(w * sc) - 2, saved[0])) : defX;
        int y = saved != null ? Math.max(2, Math.min(this.height - Math.round(h * sc) - 2, saved[1])) : defY;
        boxes.add(new HudBox(key, label, x, y, w, h, sc));
    }

    /** Nothing here: Minecraft would blur the blocks, which are drawn before the buttons. */
    @Override
    public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partialTick) {}

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        KzState st = KzState.INSTANCE;
        g.fill(0, 0, this.width, this.height, 0x88080A0F);

        g.fill(this.width / 2, 0, this.width / 2 + 1, this.height, 0x22FFFFFF);
        g.fill(0, this.height / 2, this.width, this.height / 2 + 1, 0x22FFFFFF);

        // On the side left free by the blocks.
        String[] help = {"ÉDITEUR HUD", "Glisse les blocs pour les déplacer", "Molette = taille (60% à 180%)"};
        int hw = 0;
        for (String s : help) hw = Math.max(hw, this.font.width(s) + 16);
        int hx = st.hudRightSide ? 8 : this.width - hw - 8;
        int hy = this.height / 2 - 20;
        g.fill(hx, hy, hx + hw, hy + 42, st.surface(230));
        g.renderOutline(hx, hy, hw, 42, st.accent(200));
        for (int i = 0; i < help.length; i++) {
            g.drawString(this.font, help[i], hx + 8, hy + 6 + i * 11, i == 0 ? st.accent(255) : 0xFFF3F4F6, true);
        }

        for (HudBox b : boxes) {
            boolean active = (b == dragging) || b.contains(mouseX, mouseY);
            int bw = b.scaledW();
            int bh = b.scaledH();
            int bg = active ? st.accent(85) : st.surface(st.hudOpacity);
            int border = active ? st.accent(255) : KzState.argb(140, st.accentRgb);
            g.fill(b.x, b.y, b.x + bw, b.y + bh, bg);
            g.renderOutline(b.x, b.y, bw, bh, border);
            g.fill(b.x, b.y, b.x + 3, b.y + bh, st.accent(255));
            String full = b.label + " " + Math.round(b.scale * 100f) + "%";
            String txt = this.font.plainSubstrByWidth(full, Math.max(16, bw - 10));
            g.drawString(this.font, txt, b.x + 6, b.y + (bh - 8) / 2, 0xFFF9FAFB, true);
        }

        super.render(g, mouseX, mouseY, partialTick);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        // Buttons first: a block can be under them.
        if (super.mouseClicked(mouseX, mouseY, button)) return true;
        if (button == 0) {
            for (int i = boxes.size() - 1; i >= 0; i--) {
                HudBox b = boxes.get(i);
                if (b.contains(mouseX, mouseY)) {
                    dragging = b;
                    dragOffX = (int) mouseX - b.x;
                    dragOffY = (int) mouseY - b.y;
                    return true;
                }
            }
        }
        return false;
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double dragX, double dragY) {
        if (dragging != null && button == 0) {
            dragging.x = Math.max(2, Math.min(this.width - dragging.scaledW() - 2, (int) mouseX - dragOffX));
            dragging.y = Math.max(2, Math.min(this.height - dragging.scaledH() - 2, (int) mouseY - dragOffY));
            return true;
        }
        return super.mouseDragged(mouseX, mouseY, button, dragX, dragY);
    }

    @Override
    public boolean mouseScrolled(double mouseX, double mouseY, double scrollX, double scrollY) {
        for (int i = boxes.size() - 1; i >= 0; i--) {
            HudBox b = boxes.get(i);
            if (b.contains(mouseX, mouseY)) {
                float next = b.scale + (scrollY > 0 ? 0.1f : -0.1f);
                b.scale = Math.max(0.6f, Math.min(1.8f, Math.round(next * 10f) / 10f));
                return true;
            }
        }
        return super.mouseScrolled(mouseX, mouseY, scrollX, scrollY);
    }

    @Override
    public boolean mouseReleased(double mouseX, double mouseY, int button) {
        if (dragging != null && button == 0) {
            dragging = null;
            return true;
        }
        return super.mouseReleased(mouseX, mouseY, button);
    }

    @Override
    public void onClose() {
        if (this.minecraft != null) {
            this.minecraft.setScreen(parent);
        }
    }
}
