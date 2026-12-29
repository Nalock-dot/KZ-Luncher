package fr.k4zoku.kzclient;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;

/**
 * Interactive Visual Drag-and-Drop HUD Layout Editor (Lunar / Feather style).
 */
public final class KzHudEditorScreen extends Screen {
    private static final class HudBox {
        final String key;
        final String label;
        int x, y, w, h;

        HudBox(String key, String label, int x, int y, int w, int h) {
            this.key = key;
            this.label = label;
            this.x = x;
            this.y = y;
            this.w = w;
            this.h = h;
        }

        boolean contains(double mx, double my) {
            return mx >= x && mx <= x + w && my >= y && my <= y + h;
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

        addBox("stats", "KZ · FPS · CPS · Ping", defX, 8, 164, 18, st);
        addBox("coords", "XYZ Coordonnées", defX, 30, 146, 17, st);
        addBox("biome", "Biome HUD", defX, 51, 116, 16, st);
        addBox("keystrokes", "Keystrokes", st.hudRightSide ? (sw - 72) : 8, 72, 64, 78, st);
        addBox("potions", "Potions HUD", defX, 156, 118, 22, st);
        addBox("armor", "Armor Status", sw / 2 + 96, sh - 84, 52, 76, st);
        addBox("waypoints", "Waypoints Solo", st.hudRightSide ? 8 : (sw - 138), 8, 130, 44, st);

        int btnY = sh - 28;
        int cx = sw / 2;
        addRenderableWidget(new KzLunarButton(cx - 176, btnY, 108, 20, st.hudRightSide ? "CÔTÉ : DROITE" : "CÔTÉ : GAUCHE", false, () -> {
            st.hudRightSide = !st.hudRightSide;
            st.hudPositions.clear();
            st.saveToDisk();
            init();
        }));
        addRenderableWidget(new KzLunarButton(cx - 62, btnY, 114, 20, "RÉINITIALISER", false, () -> {
            st.hudPositions.clear();
            st.saveToDisk();
            st.showToast("HUD réinitialisé par défaut !");
            init();
        }));
        addRenderableWidget(new KzLunarButton(cx + 58, btnY, 118, 20, "ENREGISTRER", true, () -> {
            for (HudBox b : boxes) {
                st.hudPositions.put(b.key, new int[]{b.x, b.y});
            }
            st.saveToDisk();
            st.showToast("Position du HUD sauvegardée !");
            onClose();
        }));
    }

    private void addBox(String key, String label, int defX, int defY, int w, int h, KzState st) {
        int[] saved = st.hudPositions.get(key);
        int x = saved != null ? Math.max(2, Math.min(this.width - w - 2, saved[0])) : defX;
        int y = saved != null ? Math.max(2, Math.min(this.height - h - 2, saved[1])) : defY;
        boxes.add(new HudBox(key, label, x, y, w, h));
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        KzState st = KzState.INSTANCE;
        g.fill(0, 0, this.width, this.height, 0x88080A0F);

        // Subtle center snap guidelines
        g.fill(this.width / 2, 0, this.width / 2 + 1, this.height, 0x22FFFFFF);
        g.fill(0, this.height / 2, this.width, this.height / 2 + 1, 0x22FFFFFF);

        String title = "ÉDITEUR HUD KZ-CLIENT — Glisse les blocs à la souris";
        int tw = this.font.width(title);
        g.fill((this.width - tw) / 2 - 10, 6, (this.width + tw) / 2 + 10, 22, st.surface(230));
        g.renderOutline((this.width - tw) / 2 - 10, 6, tw + 20, 16, st.accent(200));
        g.drawString(this.font, title, (this.width - tw) / 2, 10, 0xFFF3F4F6, true);

        for (HudBox b : boxes) {
            boolean active = (b == dragging) || b.contains(mouseX, mouseY);
            int bg = active ? st.accent(75) : st.surface(210);
            int border = active ? st.accent(255) : KzState.argb(140, st.accentRgb);
            g.fill(b.x, b.y, b.x + b.w, b.y + b.h, bg);
            g.renderOutline(b.x, b.y, b.w, b.h, border);
            g.fill(b.x, b.y, b.x + 3, b.y + b.h, st.accent(255));
            String txt = this.font.plainSubstrByWidth(b.label, Math.max(20, b.w - 10));
            g.drawString(this.font, txt, b.x + 6, b.y + (b.h - 8) / 2, 0xFFF9FAFB, true);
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
            dragging.x = Math.max(2, Math.min(this.width - dragging.w - 2, (int) mouseX - dragOffX));
            dragging.y = Math.max(2, Math.min(this.height - dragging.h - 2, (int) mouseY - dragOffY));
            return true;
        }
        return super.mouseDragged(mouseX, mouseY, button, dragX, dragY);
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
