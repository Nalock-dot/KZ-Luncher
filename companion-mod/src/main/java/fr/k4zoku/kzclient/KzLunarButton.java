package fr.k4zoku.kzclient;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

/**
 * Sleek frosted-glass button inspired by Lunar Client (replaces vanilla stone buttons).
 */
public final class KzLunarButton extends AbstractButton {
    private final Runnable action;
    private final boolean accentTint;
    private final String hoverTooltip;

    public KzLunarButton(int x, int y, int width, int height, String label, boolean accentTint, String hoverTooltip, Runnable action) {
        super(x, y, width, height, Component.literal(label));
        this.action = action;
        this.accentTint = accentTint;
        this.hoverTooltip = hoverTooltip == null ? "" : hoverTooltip;
    }

    public KzLunarButton(int x, int y, int width, int height, String label, boolean accentTint, Runnable action) {
        this(x, y, width, height, label, accentTint, "", action);
    }

    @Override
    public void onPress() {
        if (this.active && this.action != null) {
            this.action.run();
        }
    }

    @Override
    protected void renderWidget(GuiGraphics g, int mouseX, int mouseY, float partialTick) {
        KzState st = KzState.INSTANCE;
        boolean hovered = this.isHoveredOrFocused() && this.active;

        int bg;
        int border;
        if (!this.active) {
            bg = 0x5512151C;
            border = 0x33FFFFFF;
        } else if (accentTint) {
            bg = hovered ? KzState.argb(175, st.accentRgb) : KzState.argb(118, st.accentRgb);
            border = hovered ? KzState.argb(245, st.accentRgb) : KzState.argb(175, st.accentRgb);
        } else {
            bg = hovered ? 0xB82D3545 : 0x8C1E2430;
            border = hovered ? st.accent(215) : 0x48FFFFFF;
        }

        int x = getX();
        int y = getY();
        int w = getWidth();
        int h = getHeight();

        // Soft outer shadow + frosted glass body + crisp border
        g.fill(x + 1, y + 2, x + w + 1, y + h + 2, 0x44000000);
        g.fill(x, y, x + w, y + h, bg);
        g.renderOutline(x, y, w, h, border);

        Font font = Minecraft.getInstance().font;
        String text = getMessage().getString();
        int fg = !this.active ? 0xFF6B7280 : (hovered ? 0xFFFFFFFF : 0xFFE5E7EB);
        int tw = font.width(text);
        g.drawString(font, text, x + (w - tw) / 2, y + (h - 8) / 2, fg, true);

        // Lunar-style floating dark pill tooltip above dock buttons
        if (hovered && !hoverTooltip.isEmpty()) {
            int tipW = font.width(hoverTooltip) + 12;
            int tipX = x + (w - tipW) / 2;
            int tipY = y - 18;
            g.fill(tipX, tipY, tipX + tipW, tipY + 14, 0xE60B0D12);
            g.renderOutline(tipX, tipY, tipW, 14, KzState.argb(140, st.accentRgb));
            g.drawString(font, hoverTooltip, tipX + 6, tipY + 3, 0xFFF3F4F6, false);
        }
    }

    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {
        this.defaultButtonNarrationText(output);
    }
}
