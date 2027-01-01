//! KZ-Luncher Companion Mod manager & live bi-directional state bridge (kz-client-sync.json).

use crate::config::ConfigManager;
use crate::cosmetics::CosmeticsLocker;
use crate::profile::UserProfileManager;
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEPLOYED_JAR_NAME: &str = "kz-client-2.0.0+1.21.4.jar";

/// Only Minecraft version the bundled mod is built for (KZ_CLIENT_MC in app.js).
pub const COMPANION_MC_VERSION: &str = "1.21.4";

/// True for the KZ-Client jar in a `mods` folder, enabled or not.
pub fn is_companion_file(filename: &str) -> bool {
    filename.starts_with("kz-client")
        && filename.strip_suffix(".disabled").unwrap_or(filename).ends_with(".jar")
}

/// Bundled Fabric 1.21.4 companion mod compiled directly into KZ-Luncher.exe!
pub const BUNDLED_COMPANION_JAR_BYTES: &[u8] =
    include_bytes!("../resources/kz-client-1.21.4.jar");

fn theme_palette(theme_key: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match theme_key {
        "crimson" => ("crimson", "CRIMSON", "#e11d48", "#1d1318"),
        "emerald" => ("emerald", "COBALT", "#3b82f6", "#131b2e"),
        "nebula" => ("nebula", "AMBER", "#f59e0b", "#1f1911"),
        "frost" => ("frost", "MONO", "#e4e4e7", "#17191f"),
        "cozy" => ("cozy", "COZY", "#f9a8d4", "#2a2032"),
        _ => ("aurora", "KZ CARBON", "#22c55e", "#141a17"),
    }
}

fn sha1_hex(data: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(data);
    hex::encode(h.finalize())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn sync_file_path(instance_dir: &Path) -> PathBuf {
    instance_dir.join("config").join("kz-client-sync.json")
}

pub fn is_companion_installed(instance_dir: &Path) -> bool {
    let mods_dir = instance_dir.join("mods");
    fs::read_dir(mods_dir)
        .ok()
        .map(|rd| {
            rd.flatten().any(|e| {
                let p = e.path();
                let n = e.file_name().to_string_lossy().to_string();
                p.is_file() && n.starts_with("kz-client") && n.ends_with(".jar")
            })
        })
        .unwrap_or(false)
}

/// True when KZ-Client is active here and its own display already shows the FPS.
pub fn companion_shows_fps(instance_dir: &Path) -> bool {
    let sync = fs::read_to_string(sync_file_path(instance_dir))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or(Value::Null);
    let on = |key: &str| sync["hud"][key].as_bool().unwrap_or(true);
    is_companion_installed(instance_dir) && on("enabled") && on("fps")
}

/// Make the `mods` folder match the player's choice. KZ-Client is also put aside when the instance
/// moved to a Minecraft version it was not built for.
pub fn ensure_companion_mod(
    instance_dir: &Path,
    loader: &str,
    mc_version: &str,
    enabled: bool,
) -> Option<String> {
    if loader != "fabric" && loader != "quilt" {
        return None;
    }
    let mods_dir = instance_dir.join("mods");
    let _ = fs::create_dir_all(&mods_dir);

    let supported = mc_version == COMPANION_MC_VERSION;
    if !enabled || !supported {
        let mut disabled_any = false;
        if let Ok(rd) = fs::read_dir(&mods_dir) {
            for e in rd.flatten() {
                let p = e.path();
                let n = e.file_name().to_string_lossy().to_string();
                if p.is_file() && n.starts_with("kz-client") && n.ends_with(".jar") {
                    let target = mods_dir.join(format!("{n}.disabled"));
                    disabled_any |= if target.exists() {
                        fs::remove_file(&p).is_ok()
                    } else {
                        fs::rename(&p, &target).is_ok()
                    };
                }
            }
        }
        return if enabled {
            Some(format!(
                "KZ-Client n'est pas disponible pour Minecraft {mc_version} ({COMPANION_MC_VERSION} seulement)"
            ))
        } else if disabled_any {
            Some("Mod compagnon KZ-Client désactivé".to_string())
        } else {
            None
        };
    }

    if BUNDLED_COMPANION_JAR_BYTES.is_empty() {
        return None;
    }

    if let Ok(rd) = fs::read_dir(&mods_dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("kz-client") && n != DEPLOYED_JAR_NAME {
                let _ = fs::remove_file(e.path());
            }
        }
    }

    let dest = mods_dir.join(DEPLOYED_JAR_NAME);
    if let Ok(existing_bytes) = fs::read(&dest) {
        if sha1_hex(&existing_bytes) == sha1_hex(BUNDLED_COMPANION_JAR_BYTES) {
            return None;
        }
    }

    if fs::write(&dest, BUNDLED_COMPANION_JAR_BYTES).is_ok() {
        Some(format!("Mod compagnon KZ-Client synchronisé ({DEPLOYED_JAR_NAME})"))
    } else {
        None
    }
}

pub fn sync_companion_state(
    instance_dir: &Path,
    config: &ConfigManager,
    cosmetics: &CosmeticsLocker,
    profile: &UserProfileManager,
) -> Value {
    let path = sync_file_path(instance_dir);
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }

    let existing = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));

    let (theme_key, theme_label, accent_hex, surface_hex) = theme_palette(&config.settings.theme);
    let active_acc = config.get_active_account();
    let player_name = if profile.data.display_name.is_empty() {
        active_acc.username.clone()
    } else {
        profile.data.display_name.clone()
    };

    let mut hud = Map::new();
    for (k, def) in [
        ("enabled", true),
        ("fps", true),
        ("cps", true),
        ("coords", true),
        ("keystrokes", true),
        ("armor", true),
        ("watermark", true),
        ("keystrokes", true),
        ("armor", true),
        ("toggle_sprint", true),
        ("potion_hud", true),
        ("zoom", true),
        ("fullbright", false),
        ("freelook", true),
        ("custom_crosshair", false),
        ("waypoints_hud", true),
        ("ping", true),
        ("biome", false),
        ("compass", true),
        ("clock", false),
        ("auto_gg", false),
    ] {
        let val = existing
            .get("hud")
            .and_then(|h| h.get(k))
            .and_then(|v| v.as_bool())
            .unwrap_or(def);
        hud.insert(k.to_string(), Value::Bool(val));
    }
    if let Some(existing_hud) = existing.get("hud").and_then(|h| h.as_object()) {
        for keep_key in ["positions", "scales", "opacity", "profile"] {
            if let Some(v) = existing_hud.get(keep_key) {
                hud.insert(keep_key.to_string(), v.clone());
            }
        }
    }

    let queue = existing
        .get("live_commands_queue")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let waypoints = existing
        .get("waypoints")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let payload = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "updated_at": now_ms(),
        "theme": theme_key,
        "theme_label": theme_label,
        "accent_hex": accent_hex,
        "surface_hex": surface_hex,
        "language": config.settings.language,
        "player_name": player_name,
        "account_username": active_acc.username,
        "guild_tag": profile.data.guild_tag,
        "custom_status": profile.data.custom_status,
        "status": profile.data.status,
        "cosmetics_api_url": config.settings.cosmetics_api_url,
        "saved_servers": config.settings.saved_servers,
        "cosmetics": {
            "color": cosmetics.color,
            "equipped": cosmetics.equipped,
        },
        "hud": hud,
        "waypoints": waypoints,
        "live_commands_queue": queue,
    });
    if let Ok(s) = serde_json::to_string_pretty(&payload) {
        let _ = fs::write(&path, s);
    }
    payload
}

pub fn read_companion_cosmetics_back(instance_dir: &Path, cosmetics: &mut CosmeticsLocker) -> bool {
    let path = sync_file_path(instance_dir);
    let Ok(txt) = fs::read_to_string(&path) else {
        return false;
    };
    let Ok(raw) = serde_json::from_str::<Value>(&txt) else {
        return false;
    };
    let Some(eq) = raw
        .get("cosmetics")
        .and_then(|c| c.get("equipped"))
        .and_then(|v| v.as_object())
    else {
        return false;
    };
    let mut changed = false;
    for (slot, val) in eq {
        let Some(item_id) = val.as_str() else { continue };
        if let Some(cur) = cosmetics.equipped.get(slot).cloned() {
            if cur != item_id {
                if item_id.is_empty() {
                    cosmetics.unequip_slot(slot);
                    changed = true;
                } else if cosmetics.equip(item_id).is_ok() {
                    changed = true;
                }
            }
        }
    }
    changed
}

pub fn queue_live_world_commands(
    instance_dir: &Path,
    updates: &Map<String, Value>,
) -> Vec<String> {
    let path = sync_file_path(instance_dir);
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }
    let mut data = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));
    if !data.is_object() {
        data = json!({});
    }

    let mut queue = data
        .get("live_commands_queue")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut queued_labels = Vec::new();
    let ts = now_ms();

    if let Some(gt_raw) = updates.get("game_type").and_then(|v| v.as_i64()) {
        let gt = gt_raw.clamp(0, 3);
        queue.push(json!({"id": format!("{ts}-gt"), "action": "game_type", "value": gt}));
        queued_labels.push(format!("gamemode={gt}"));
    }
    if let Some(dt_raw) = updates.get("day_time").and_then(|v| v.as_i64()) {
        let dt = dt_raw.max(0);
        queue.push(json!({"id": format!("{ts}-dt"), "action": "day_time", "value": dt}));
        queued_labels.push(format!("time={dt}"));
    }
    if updates.get("clear_weather").and_then(|v| v.as_bool()).unwrap_or(false) {
        queue.push(json!({"id": format!("{ts}-cw"), "action": "clear_weather"}));
        queued_labels.push("weather=clear".to_string());
    }
    if updates.get("heal_player").and_then(|v| v.as_bool()).unwrap_or(false) {
        queue.push(json!({"id": format!("{ts}-hp"), "action": "heal_player"}));
        queued_labels.push("heal".to_string());
    }
    if let Some(xp) = updates.get("add_xp_levels").and_then(|v| v.as_i64()) {
        queue.push(json!({"id": format!("{ts}-xp"), "action": "add_xp_levels", "value": xp}));
        queued_labels.push(format!("xp+{xp}"));
    }

    let rule_map = [
        ("keep_inventory", "keepInventory"),
        ("mob_griefing", "mobGriefing"),
        ("daylight_cycle", "doDaylightCycle"),
        ("weather_cycle", "doWeatherCycle"),
        ("fire_tick", "doFireTick"),
    ];
    for (key, rule_name) in rule_map {
        if let Some(val) = updates.get(key).and_then(|v| v.as_bool()) {
            queue.push(json!({
                "id": format!("{ts}-{rule_name}"),
                "action": "gamerule",
                "rule": rule_name,
                "value": val,
            }));
            queued_labels.push(format!("{rule_name}={val}"));
        }
    }

    if queue.len() > 30 {
        let drop_n = queue.len() - 30;
        queue.drain(0..drop_n);
    }
    if let Some(obj) = data.as_object_mut() {
        obj.insert("live_commands_queue".into(), Value::Array(queue));
        obj.insert("updated_at".into(), Value::from(ts));
    }
    if let Ok(s) = serde_json::to_string_pretty(&data) {
        let _ = fs::write(&path, s);
    }
    queued_labels
}
