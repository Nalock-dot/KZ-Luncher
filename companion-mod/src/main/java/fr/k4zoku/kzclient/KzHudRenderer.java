package fr.k4zoku.kzclient;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.core.Direction;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;

import java.util.ArrayList;
import java.util.List;

/**
 * Renders the matte tactical KZ-Luncher HUD, Keystrokes, Armor status, and Toast banners.
 */
public final class KzHudRenderer {
    static final int COMPASS_W = 176;
    static final int COMPASS_H = 16;

    private KzHudRenderer() {}

    public static void renderInGameHud(GuiGraphics g) {
        Minecraft mc = Minecraft.getInstance();
        if (mc.player == null || mc.options.hideGui) {
            return;
        }
        KzState st = KzState.INSTANCE;

        // Always render active toast banner at top-center even if HUD is toggled off
        renderToast(g, mc.font, g.guiWidth(), st);

        // Hide HUD whenever a menu/screen is open (fixes overlap behind Pause / Inventory / RShift!)
        if (mc.screen != null || !st.hudEnabled || mc.getDebugOverlay().showDebugScreen()) {
            return;
        }

        Font font = mc.font;
        int sw = g.guiWidth();
        int sh = g.guiHeight();
        int y = 8;

        // 1. Primary KZ Tactical Pill (Watermark + FPS + CPS)
        String line = statsLine(mc, st);
        if (!line.isEmpty()) {
            int pillW = font.width(line) + 28;
            int[] custom = st.hudPositions.get("stats");
            int px = custom != null ? custom[0] : (st.hudRightSide ? (sw - pillW - 8) : 8);
            if (custom == null) y = belowCompass(px, pillW, y, sw, st);
            int py = custom != null ? custom[1] : y;
            drawScaled(g, px, py, st.hudScales.getOrDefault("stats", 1.0f), () ->
                drawTacticalPill(g, font, 0, 0, pillW, 18, line, true, st));
            if (custom == null) y += 22;
        }

        // 2. Coordinates + Cardinal Direction Pill
        if (st.hudCoords) {
            Player p = mc.player;
            String dir = shortDirection(p.getDirection());
            String coords = String.format("XYZ  %d  %d  %d   [%s]", p.getBlockX(), p.getBlockY(), p.getBlockZ(), dir);
            int pillW = font.width(coords) + 16;
            int[] custom = st.hudPositions.get("coords");
            int px = custom != null ? custom[0] : (st.hudRightSide ? (sw - pillW - 8) : 8);
            if (custom == null) y = belowCompass(px, pillW, y, sw, st);
            int py = custom != null ? custom[1] : y;
            drawScaled(g, px, py, st.hudScales.getOrDefault("coords", 1.0f), () ->
                drawTacticalPill(g, font, 0, 0, pillW, 17, coords, false, st));
            if (custom == null) y += 21;
        }

        // 2b. Biome Pill
        if (st.hudBiome && mc.level != null) {
            String biome = getPlayerBiome(mc);
            if (!biome.isEmpty()) {
                String txt = "BIOME  " + biome;
                int pillW = font.width(txt) + 16;
                int[] custom = st.hudPositions.get("biome");
                int px = custom != null ? custom[0] : (st.hudRightSide ? (sw - pillW - 8) : 8);
                int py = custom != null ? custom[1] : y;
                drawScaled(g, px, py, st.hudScales.getOrDefault("biome", 1.0f), () ->
                    drawTacticalPill(g, font, 0, 0, pillW, 16, txt, false, st));
                if (custom == null) y += 19;
            }
        }

        // 2c. Real Clock + Session Timer Pill
        if (st.hudClock) {
            java.time.LocalTime now = java.time.LocalTime.now();
            long elapsedSec = Math.max(0, (System.currentTimeMillis() - st.sessionStartMs) / 1000L);
            String txt = String.format("%02d:%02d  ·  %02d:%02d", now.getHour(), now.getMinute(), elapsedSec / 60, elapsedSec % 60);
            int pillW = font.width(txt) + 16;
            int[] custom = st.hudPositions.get("clock");
            int px = custom != null ? custom[0] : (st.hudRightSide ? (sw - pillW - 8) : 8);
            int py = custom != null ? custom[1] : y;
            drawScaled(g, px, py, st.hudScales.getOrDefault("clock", 1.0f), () ->
                drawTacticalPill(g, font, 0, 0, pillW, 16, txt, false, st));
            if (custom == null) y += 19;
        }

        // 2d. Horizontal Compass (top center)
        // A message shown at the same place hides it for a moment.
        int[] compassPos = st.hudPositions.get("compass");
        boolean behindToast = (compassPos == null || compassPos[1] < 30) && !st.getActiveToast().isEmpty();
        if (st.hudCompass && !behindToast) {
            renderCompassHud(g, font, sw, mc.player.getYRot(), st);
        }

        // 3. Keystrokes Widget (Auto-adapts to AZERTY ZQSD or QWERTY WASD!)
        if (st.hudKeystrokes) {
            int kw = 64;
            int[] custom = st.hudPositions.get("keystrokes");
            int kx = custom != null ? custom[0] : (st.hudRightSide ? (sw - kw - 8) : 8);
            int ky = custom != null ? custom[1] : (y + 2);
            drawScaled(g, kx, ky, st.hudScales.getOrDefault("keystrokes", 1.0f), () ->
                renderKeystrokes(g, mc, font, 0, 0, st));
            if (custom == null) y += 82;
        }

        // 4. Active Potion Effects HUD
        if (st.modPotionHud && !mc.player.getActiveEffects().isEmpty()) {
            int[] custom = st.hudPositions.get("potions");
            int py = custom != null ? custom[1] : y;
            for (var eff : mc.player.getActiveEffects()) {
                int sec = Math.max(0, eff.getDuration() / 20);
                String time = String.format("%d:%02d", sec / 60, sec % 60);
                String name = eff.getEffect().value().getDisplayName().getString();
                String txt = name + " " + (eff.getAmplifier() + 1) + "  " + time;
                int pw = font.width(txt) + 16;
                int px = custom != null ? custom[0] : (st.hudRightSide ? (sw - pw - 8) : 8);
                drawTacticalPill(g, font, px, py, pw, 16, txt, false, st);
                py += 19;
            }
            if (custom == null) y = py;
        }

        // 5. Armor Durability HUD (beside hotbar or custom dragged position)
        if (st.hudArmor) {
            renderArmorHud(g, mc, font, sw, sh, st);
        }

        // 6. Solo Waypoints HUD
        if (st.hudWaypoints && !st.waypoints.isEmpty()) {
            renderWaypointsHud(g, mc, font, sw, st);
        }

        // 7. Custom Crosshair Overlay
        if (st.modCustomCrosshair) {
            renderCustomCrosshair(g, sw, sh, st);
        }
    }

    /** Text of the main bar, empty when every part of it is turned off. */
    static String statsLine(Minecraft mc, KzState st) {
        List<String> segments = new ArrayList<>();
        if (st.hudWatermark) {
            segments.add("KZ · " + st.themeLabel);
        }
        if (st.hudFps) {
            segments.add(mc.getFps() + " FPS");
        }
        if (st.hudCps) {
            segments.add(st.getLeftCps() + " | " + st.getRightCps() + " CPS");
        }
        if (st.hudPing) {
            int ping = getPlayerPing(mc);
            if (ping >= 0) {
                segments.add(ping + " ms");
            }
        }
        if (st.modFullbright) {
            segments.add("FB");
        }
        return String.join("  ·  ", segments);
    }

    /** Where a block of the top row goes: under the compass when it would touch it, else unchanged. */
    static int belowCompass(int x, int w, int y, int sw, KzState st) {
        if (!st.hudCompass || st.hudPositions.containsKey("compass")) return y;
        int left = (sw - COMPASS_W) / 2;
        boolean touches = x < left + COMPASS_W + 4 && x + w > left - 4;
        return touches ? Math.max(y, 8 + COMPASS_H + 6) : y;
    }

    private static void drawScaled(GuiGraphics g, int x, int y, float scale, Runnable drawFn) {
        g.pose().pushPose();
        g.pose().translate(x, y, 0);
        if (Math.abs(scale - 1.0f) > 0.01f) {
            g.pose().scale(scale, scale, 1.0f);
        }
        drawFn.run();
        g.pose().popPose();
    }

    private static void renderCompassHud(GuiGraphics g, Font font, int sw, float yawDeg, KzState st) {
        int[] custom = st.hudPositions.get("compass");
        int w = COMPASS_W;
        int h = COMPASS_H;
        int x = custom != null ? custom[0] : (sw - w) / 2;
        int y = custom != null ? custom[1] : 8;
        float scale = st.hudScales.getOrDefault("compass", 1.0f);
        // Normalize Minecraft yaw (0=S, 90=W, 180=N, 270=E) to [0, 360)
        float norm = ((yawDeg % 360f) + 360f) % 360f;
        int deg = Math.round(norm);
        String[] labels = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
        int idx = Math.round(norm / 45f) % 8;
        int leftIdx = (idx + 7) % 8;
        int rightIdx = (idx + 1) % 8;
        String bar = labels[leftIdx] + "  ·  " + labels[idx] + " (" + deg + "°)  ·  " + labels[rightIdx];

        drawScaled(g, x, y, scale, () -> {
            g.fill(0, 0, w, h, st.surface(st.hudOpacity));
            g.renderOutline(0, 0, w, h, KzState.argb(120, st.accentRgb));
            g.fill(w / 2 - 1, 0, w / 2 + 1, 2, st.accent(255));
            int tw = font.width(bar);
            g.drawString(font, bar, (w - tw) / 2, 4, 0xFFF3F4F6, true);
        });
    }

    public static void drawTacticalPill(
        GuiGraphics g,
        Font font,
        int x,
        int y,
        int w,
        int h,
        String text,
        boolean withEmblem,
        KzState st
    ) {
        int bg = st.surface(st.hudOpacity);
        int border = KzState.argb(120, st.accentRgb);
        g.fill(x, y, x + w, y + h, bg);
        g.renderOutline(x, y, w, h, border);
        // Left theme accent bar
        g.fill(x, y, x + 3, y + h, st.accent(255));

        int tx = x + 8;
        if (withEmblem) {
            g.fill(tx, y + 3, tx + 12, y + h - 3, st.accent(55));
            g.drawString(font, "K", tx + 3, y + (h - 8) / 2, st.accent(255), true);
            tx += 16;
        }
        g.drawString(font, text, tx, y + (h - 8) / 2, 0xFFF3F4F6, true);
    }

    private static void renderKeystrokes(GuiGraphics g, Minecraft mc, Font font, int x, int y, KzState st) {
        int box = 20;
        int gap = 2;

        String upLbl = shortKeyName(mc.options.keyUp.getTranslatedKeyMessage().getString(), "Z");
        String leftLbl = shortKeyName(mc.options.keyLeft.getTranslatedKeyMessage().getString(), "Q");
        String downLbl = shortKeyName(mc.options.keyDown.getTranslatedKeyMessage().getString(), "S");
        String rightLbl = shortKeyName(mc.options.keyRight.getTranslatedKeyMessage().getString(), "D");

        // Row 1: Forward key centered
        drawKeyBox(g, font, x + box + gap, y, box, box, upLbl, mc.options.keyUp.isDown(), st);

        // Row 2: Left / Back / Right
        int r2y = y + box + gap;
        drawKeyBox(g, font, x, r2y, box, box, leftLbl, mc.options.keyLeft.isDown(), st);
        drawKeyBox(g, font, x + box + gap, r2y, box, box, downLbl, mc.options.keyDown.isDown(), st);
        drawKeyBox(g, font, x + (box + gap) * 2, r2y, box, box, rightLbl, mc.options.keyRight.isDown(), st);

        // Row 3: LMB / RMB with live CPS
        int r3y = r2y + box + gap;
        int halfW = (box * 3 + gap * 2 - gap) / 2;
        drawKeyBox(g, font, x, r3y, halfW, 16, "G " + st.getLeftCps(), mc.options.keyAttack.isDown(), st);
        drawKeyBox(g, font, x + halfW + gap, r3y, halfW, 16, "D " + st.getRightCps(), mc.options.keyUse.isDown(), st);

        // Row 4: Spacebar
        int r4y = r3y + 16 + gap;
        int fullW = box * 3 + gap * 2;
        boolean jump = mc.options.keyJump.isDown();
        g.fill(x, r4y, x + fullW, r4y + 10, jump ? st.accent(210) : st.surface(195));
        g.renderOutline(x, r4y, fullW, 10, jump ? st.accent(255) : KzState.argb(85, st.accentRgb));
        g.fill(x + 14, r4y + 4, x + fullW - 14, r4y + 6, jump ? 0xFF0A0D0C : 0xFFD1D5DB);
    }

    private static void drawKeyBox(GuiGraphics g, Font font, int x, int y, int w, int h, String label, boolean pressed, KzState st) {
        int bg = pressed ? st.accent(215) : st.surface(195);
        int border = pressed ? st.accent(255) : KzState.argb(85, st.accentRgb);
        int fg = pressed ? 0xFF0B0D10 : 0xFFF3F4F6;
        g.fill(x, y, x + w, y + h, bg);
        g.renderOutline(x, y, w, h, border);
        int tw = font.width(label);
        g.drawString(font, label, x + (w - tw) / 2, y + (h - 8) / 2, fg, !pressed);
    }

    private static void renderArmorHud(GuiGraphics g, Minecraft mc, Font font, int sw, int sh, KzState st) {
        Player p = mc.player;
        if (p == null) return;
        EquipmentSlot[] slots = {
            EquipmentSlot.HEAD,
            EquipmentSlot.CHEST,
            EquipmentSlot.LEGS,
            EquipmentSlot.FEET
        };
        List<ItemStack> pieces = new ArrayList<>();
        for (EquipmentSlot slot : slots) {
            ItemStack stack = p.getItemBySlot(slot);
            if (!stack.isEmpty()) {
                pieces.add(stack);
            }
        }
        if (pieces.isEmpty()) return;

        int[] customArmor = st.hudPositions.get("armor");
        int baseX = customArmor != null ? customArmor[0] : (sw / 2 + 96);
        int baseY = customArmor != null ? customArmor[1] : (sh - 20 * pieces.size() - 4);
        for (int i = 0; i < pieces.size(); i++) {
            ItemStack item = pieces.get(i);
            int iy = baseY + i * 19;
            g.renderItem(item, baseX, iy);
            if (item.isDamageableItem()) {
                int rem = item.getMaxDamage() - item.getDamageValue();
                float ratio = (float) rem / Math.max(1, item.getMaxDamage());
                int col = ratio > 0.5f ? 0xFF86EFAC : (ratio > 0.2f ? 0xFFFDE047 : 0xFFFCA5A5);
                g.drawString(font, String.valueOf(rem), baseX + 19, iy + 5, col, true);
            }
        }
    }

    private static void renderWaypointsHud(GuiGraphics g, Minecraft mc, Font font, int sw, KzState st) {
        Player p = mc.player;
        if (p == null) return;
        int[] custom = st.hudPositions.get("waypoints");
        int wx = custom != null ? custom[0] : (st.hudRightSide ? 8 : (sw - 146));
        List<String> lines = new ArrayList<>();
        int widest = 0;
        for (KzState.Waypoint wp : st.waypoints.subList(0, Math.min(4, st.waypoints.size()))) {
            double dx = wp.x() - p.getX();
            double dz = wp.z() - p.getZ();
            int dist = (int) Math.round(Math.sqrt(dx * dx + dz * dz));
            String line = "◆ " + wp.name() + "  ·  " + dist + "m";
            lines.add(line);
            widest = Math.max(widest, font.width(line) + 16);
        }
        int wy = custom != null ? custom[1] : belowCompass(wx, widest, 8, sw, st);
        for (int i = 0; i < lines.size(); i++) {
            drawTacticalPill(g, font, wx, wy + i * 18, font.width(lines.get(i)) + 16, 16, lines.get(i), false, st);
        }
    }

    private static void renderCustomCrosshair(GuiGraphics g, int sw, int sh, KzState st) {
        int cx = sw / 2;
        int cy = sh / 2;
        int col = st.accent(255);
        int bg = 0xCC000000;
        // Crisp 1px dark outline + colored cross with center gap
        g.fill(cx - 6, cy - 1, cx - 1, cy + 2, bg);
        g.fill(cx + 2, cy - 1, cx + 7, cy + 2, bg);
        g.fill(cx - 1, cy - 6, cx + 2, cy - 1, bg);
        g.fill(cx - 1, cy + 2, cx + 2, cy + 7, bg);

        g.fill(cx - 5, cy, cx - 2, cy + 1, col);
        g.fill(cx + 3, cy, cx + 6, cy + 1, col);
        g.fill(cx, cy - 5, cx + 1, cy - 2, col);
        g.fill(cx, cy + 3, cx + 1, cy + 6, col);
        g.fill(cx, cy, cx + 1, cy + 1, 0xFFFFFFFF);
    }

    public static void renderToast(GuiGraphics g, Font font, int sw, KzState st) {
        String msg = st.getActiveToast();
        if (msg.isEmpty()) return;
        int w = font.width(msg) + 28;
        int x = (sw - w) / 2;
        int y = 10;
        g.fill(x, y, x + w, y + 20, st.surface(238));
        g.renderOutline(x, y, w, 20, st.accent(230));
        g.fill(x, y, x + 3, y + 20, st.accent(255));
        g.drawString(font, msg, x + 12, y + 6, 0xFFF9FAFB, true);
    }

    public static void renderDiscordProfilePill(GuiGraphics g, Font font, int rightX, int y, KzState st) {
        int w = computeDiscordPillWidth(font, st);
        renderDiscordProfilePillLeft(g, font, rightX - w, y, st);
    }

    public static void renderDiscordProfilePillLeft(GuiGraphics g, Font font, int x, int y, KzState st) {
        String full = formatDiscordPillText(st);
        int w = font.width(full) + 22;
        g.fill(x, y, x + w, y + 18, st.surface(225));
        g.renderOutline(x, y, w, 18, KzState.argb(120, st.accentRgb));

        int dotColor = switch (st.status) {
            case "idle" -> 0xFFF59E0B;
            case "dnd" -> 0xFFEF4444;
            case "offline" -> 0xFF71717A;
            default -> 0xFF22C55E;
        };
        g.fill(x + 6, y + 6, x + 12, y + 12, dotColor);
        g.drawString(font, full, x + 16, y + 5, 0xFFF3F4F6, true);
    }

    private static int computeDiscordPillWidth(Font font, KzState st) {
        return font.width(formatDiscordPillText(st)) + 22;
    }

    private static String formatDiscordPillText(KzState st) {
        String name = (st.playerName == null || st.playerName.isBlank())
            ? Minecraft.getInstance().getUser().getName()
            : st.playerName;
        String tag = (st.guildTag == null || st.guildTag.isBlank()) ? "" : "[" + st.guildTag + "] ";
        String sub = (st.customStatus == null || st.customStatus.isBlank()) ? "" : " · " + st.customStatus;
        return tag + name + sub;
    }

    private static String shortKeyName(String raw, String fallback) {
        if (raw == null || raw.isBlank()) return fallback;
        String trimmed = raw.trim().toUpperCase();
        return trimmed.length() > 2 ? trimmed.substring(0, 1) : trimmed;
    }

    private static int getPlayerPing(Minecraft mc) {
        if (mc.getConnection() == null || mc.player == null) {
            return -1;
        }
        var info = mc.getConnection().getPlayerInfo(mc.player.getUUID());
        return info != null ? info.getLatency() : -1;
    }

    private static String getPlayerBiome(Minecraft mc) {
        if (mc.level == null || mc.player == null) {
            return "";
        }
        return mc.level.getBiome(mc.player.blockPosition())
            .unwrapKey()
            .map(key -> {
                String path = key.location().getPath().replace('_', ' ');
                StringBuilder sb = new StringBuilder();
                for (String part : path.split(" ")) {
                    if (!part.isEmpty()) {
                        if (!sb.isEmpty()) sb.append(' ');
                        sb.append(Character.toUpperCase(part.charAt(0))).append(part.substring(1));
                    }
                }
                return sb.toString();
            })
            .orElse("");
    }

    private static String shortDirection(Direction d) {
        return switch (d) {
            case NORTH -> "N";
            case SOUTH -> "S";
            case WEST -> "O";
            case EAST -> "E";
            default -> "?";
        };
    }
}
