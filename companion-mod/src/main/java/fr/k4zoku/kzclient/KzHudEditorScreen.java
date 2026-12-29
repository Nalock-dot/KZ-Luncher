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

        addBox("compass", "Boussole", (sw - 176) / 2, 8, 176, 16, st);
        addBox("stats", "KZ · FPS · CPS · Ping", defX, 8, 164, 18, st);
        addBox("coords", "XYZ Coordonnées", defX, 30, 146, 17, st);
        addBox("biome", "Biome HUD", defX, 51, 116, 16, st);
        addBox("clock", "Horloge / Chrono", defX, 71, 112, 16, st);
        addBox("keystrokes", "Keystrokes", st.hudRightSide ? (sw - 72) : 8, 92, 64, 78, st);
        addBox("potions", "Potions HUD", defX, 176, 118, 22, st);
        addBox("armor", "Armor Status", sw / 2 + 96, sh - 84, 52, 76, st);
        addBox("waypoints", "Waypoints Solo", st.hudRightSide ? 8 : (sw - 138), 8, 130, 44, st);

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

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        KzState st = KzState.INSTANCE;
        g.fill(0, 0, this.width, this.height, 0x88080A0F);

        g.fill(this.width / 2, 0, this.width / 2 + 1, this.height, 0x22FFFFFF);
        g.fill(0, this.height / 2, this.width, this.height / 2 + 1, 0x22FFFFFF);

        String title = "ÉDITEUR HUD v2 — Glisse les blocs · Molette = Taille (60%-180%)";
        int tw = this.font.width(title);
        g.fill((this.width - tw) / 2 - 10, 28, (this.width + tw) / 2 + 10, 44, st.surface(230));
        g.renderOutline((this.width - tw) / 2 - 10, 28, tw + 20, 16, st.accent(200));
        g.drawString(this.font, title, (this.width - tw) / 2, 32, 0xFFF3F4F6, true);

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
        return super.mouseClicked(mouseX, mouseY, button);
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
