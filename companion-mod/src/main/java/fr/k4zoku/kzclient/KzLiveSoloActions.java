package fr.k4zoku.kzclient;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import net.minecraft.client.Minecraft;
import net.minecraft.client.server.IntegratedServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.GameRules;
import net.minecraft.world.level.GameType;

import java.util.UUID;

/**
 * Executes singleplayer commands directly on the IntegratedServer (works live in-game without /cheats).
 */
public final class KzLiveSoloActions {
    private KzLiveSoloActions() {}

    public static void setDayTime(long time, String toast) {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        srv.execute(() -> {
            for (ServerLevel lvl : srv.getAllLevels()) {
                lvl.setDayTime(time);
            }
        });
        if (toast != null) KzState.INSTANCE.showToast(toast);
    }

    public static void clearWeather() {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        srv.execute(() -> {
            ServerLevel overworld = srv.overworld();
            if (overworld != null) {
                overworld.setWeatherParameters(120000, 0, false, false);
            }
        });
        KzState.INSTANCE.showToast("Météo : Temps clair !");
    }

    public static void setGameMode(int id) {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        GameType gt = GameType.byId(Math.max(0, Math.min(3, id)));
        srv.execute(() -> {
            ServerPlayer sp = getLocalServerPlayer(srv);
            if (sp != null) {
                sp.setGameMode(gt);
            }
        });
        String label = switch (gt) {
            case CREATIVE -> "Créatif";
            case ADVENTURE -> "Aventure";
            case SPECTATOR -> "Spectateur";
            default -> "Survie";
        };
        KzState.INSTANCE.showToast("Mode de jeu : " + label);
    }

    public static void healPlayer() {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        srv.execute(() -> {
            ServerPlayer sp = getLocalServerPlayer(srv);
            if (sp != null) {
                sp.setHealth(sp.getMaxHealth());
                sp.getFoodData().setFoodLevel(20);
                sp.getFoodData().setSaturation(5.0F);
                sp.clearFire();
            }
        });
        KzState.INSTANCE.showToast("Joueur soigné (20❤ + Faim max) !");
    }

    public static void addXpLevels(int levels) {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        srv.execute(() -> {
            ServerPlayer sp = getLocalServerPlayer(srv);
            if (sp != null) {
                sp.giveExperienceLevels(levels);
            }
        });
        KzState.INSTANCE.showToast("+" + levels + " niveaux d'XP ajoutés !");
    }

    public static boolean getKeepInventory() {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        return srv != null && srv.getGameRules().getBoolean(GameRules.RULE_KEEPINVENTORY);
    }

    public static void toggleKeepInventory() {
        setBooleanRule(GameRules.RULE_KEEPINVENTORY, !getKeepInventory(), "KeepInventory");
    }

    public static boolean getDaylightCycle() {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        return srv == null || srv.getGameRules().getBoolean(GameRules.RULE_DAYLIGHT);
    }

    public static void toggleDaylightCycle() {
        setBooleanRule(GameRules.RULE_DAYLIGHT, !getDaylightCycle(), "Cycle Jour/Nuit");
    }

    public static boolean getMobGriefing() {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        return srv == null || srv.getGameRules().getBoolean(GameRules.RULE_MOBGRIEFING);
    }

    public static void toggleMobGriefing() {
        setBooleanRule(GameRules.RULE_MOBGRIEFING, !getMobGriefing(), "MobGriefing");
    }

    public static void setBooleanRule(GameRules.Key<GameRules.BooleanValue> key, boolean value, String label) {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return;
        srv.execute(() -> srv.getGameRules().getRule(key).set(value, srv));
        if (label != null) {
            KzState.INSTANCE.showToast(label + " : " + (value ? "ACTIF" : "OFF"));
        }
    }

    public static int drainQueue(JsonArray queue) {
        IntegratedServer srv = Minecraft.getInstance().getSingleplayerServer();
        if (srv == null) return 0;
        int count = 0;
        for (JsonElement el : queue) {
            if (!el.isJsonObject()) continue;
            JsonObject cmd = el.getAsJsonObject();
            String action = cmd.has("action") ? cmd.get("action").getAsString() : "";
            switch (action) {
                case "day_time" -> {
                    long t = cmd.has("value") ? cmd.get("value").getAsLong() : 1000L;
                    setDayTime(t, null);
                    count++;
                }
                case "clear_weather" -> {
                    clearWeather();
                    count++;
                }
                case "game_type" -> {
                    int gt = cmd.has("value") ? cmd.get("value").getAsInt() : 0;
                    setGameMode(gt);
                    count++;
                }
                case "heal_player" -> {
                    healPlayer();
                    count++;
                }
                case "add_xp_levels" -> {
                    int xp = cmd.has("value") ? cmd.get("value").getAsInt() : 30;
                    addXpLevels(xp);
                    count++;
                }
                case "gamerule" -> {
                    String rule = cmd.has("rule") ? cmd.get("rule").getAsString() : "";
                    boolean val = cmd.has("value") && cmd.get("value").getAsBoolean();
                    switch (rule) {
                        case "keepInventory" -> { setBooleanRule(GameRules.RULE_KEEPINVENTORY, val, null); count++; }
                        case "mobGriefing" -> { setBooleanRule(GameRules.RULE_MOBGRIEFING, val, null); count++; }
                        case "doDaylightCycle" -> { setBooleanRule(GameRules.RULE_DAYLIGHT, val, null); count++; }
                        case "doWeatherCycle" -> { setBooleanRule(GameRules.RULE_WEATHER_CYCLE, val, null); count++; }
                        case "doFireTick" -> { setBooleanRule(GameRules.RULE_DOFIRETICK, val, null); count++; }
                        default -> {}
                    }
                }
                default -> {}
            }
        }
        return count;
    }

    private static ServerPlayer getLocalServerPlayer(IntegratedServer srv) {
        Minecraft mc = Minecraft.getInstance();
        if (mc.player != null) {
            UUID uuid = mc.player.getUUID();
            ServerPlayer byId = srv.getPlayerList().getPlayer(uuid);
            if (byId != null) return byId;
        }
        var all = srv.getPlayerList().getPlayers();
        return all.isEmpty() ? null : all.getFirst();
    }
}
