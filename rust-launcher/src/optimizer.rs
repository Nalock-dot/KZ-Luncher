//! KZ-Luncher Turbo Engine: FPS profiles, options.txt/Sodium/Iris tuning, and low-latency JVM optimizer.

use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::companion::companion_shows_fps;
use crate::display::primary_refresh_rate;

pub const ULTRA_FPS_MODS: &[(&str, &str)] = &[
    ("fabric-api", "Fabric API"),
    ("sodium", "Sodium (Moteur OpenGL ultra-rapide)"),
    ("lithium", "Lithium (Physique & ticks optimisés)"),
    ("ferrite-core", "FerriteCore (-45% RAM)"),
    ("immediatelyfast", "ImmediatelyFast (Entités & HUD)"),
    ("entityculling", "Entity Culling (Masquage hors-champ)"),
    ("modernfix", "ModernFix (Démarrage rapide)"),
    (
        "cubes-without-borders",
        "Cubes Without Borders (Plein écran sans bordure — Anti-bug Discord)",
    ),
    ("badoptimizations", "BadOptimizations (Micro-optimisations)"),
    ("sodium-extra", "Sodium Extra (Compteur FPS & options)"),
    ("reeses-sodium-options", "Reese's Sodium Options (Menu propre)"),
    ("iris", "Iris Shaders (Support Shaders haute perf)"),
    ("scalablelux", "ScalableLux (Calcul de la lumière)"),
    ("particle-core", "Particle Core (Particules allégées)"),
];

pub struct ProfileSpec {
    pub label: &'static str,
    pub description: &'static str,
    pub options: &'static [(&'static str, &'static str)],
    pub sodium_weather: &'static str,
    pub sodium_leaves: &'static str,
    pub sodium_vignette: bool,
    pub iris_max_shadow_distance: Option<u32>,
    pub show_fps: bool,
}

pub fn get_profile_spec(key: &str) -> Option<ProfileSpec> {
    match key {
        "esports" => Some(ProfileSpec {
            label: "Compétitif / Max FPS (PvP)",
            description: "Latence minimale, micro-freezes supprimés, FPS maximum et compteur FPS activé.",
            options: &[
                ("enableVsync", "false"),
                ("maxFps", "260"),
                ("renderDistance", "8"),
                ("simulationDistance", "6"),
                ("graphicsMode", "0"),
                ("renderClouds", "\"false\""),
                ("particles", "2"),
                ("ao", "false"),
                ("entityShadows", "false"),
                ("biomeBlendRadius", "0"),
                ("mipmapLevels", "2"),
                ("entityDistanceScaling", "0.75"),
                ("rawMouseInput", "true"),
                ("autoJump", "false"),
                ("bobView", "false"),
            ],
            sodium_weather: "FAST",
            sodium_leaves: "FAST",
            sodium_vignette: false,
            iris_max_shadow_distance: None,
            show_fps: true,
        }),
        "balanced" => Some(ProfileSpec {
            label: "Fluide & Beau",
            description: "Rendu propre, FPS réglés sur la fréquence de ton écran.",
            options: &[
                ("enableVsync", "false"),
                ("maxFps", "144"),
                ("renderDistance", "12"),
                ("simulationDistance", "8"),
                ("graphicsMode", "1"),
                ("renderClouds", "\"fast\""),
                ("particles", "1"),
                ("ao", "true"),
                ("entityShadows", "true"),
                ("biomeBlendRadius", "2"),
                ("mipmapLevels", "4"),
                ("entityDistanceScaling", "1.0"),
                ("rawMouseInput", "true"),
                ("autoJump", "false"),
            ],
            sodium_weather: "DEFAULT",
            sodium_leaves: "DEFAULT",
            sodium_vignette: true,
            iris_max_shadow_distance: Some(16),
            show_fps: true,
        }),
        "stream" => Some(ProfileSpec {
            label: "Mode Stream Discord (Anti-1 FPS)",
            description: "Garde 20-30% de GPU libre pour l'encodeur Discord même avec Shaders (60 FPS cap, ombres 8 chunks, render-ahead 1).",
            options: &[
                ("enableVsync", "false"),
                ("maxFps", "60"),
                ("renderDistance", "10"),
                ("simulationDistance", "8"),
                ("graphicsMode", "1"),
                ("renderClouds", "\"fast\""),
                ("particles", "1"),
                ("ao", "true"),
                ("entityShadows", "true"),
                ("biomeBlendRadius", "2"),
                ("mipmapLevels", "4"),
                ("entityDistanceScaling", "1.0"),
                ("rawMouseInput", "true"),
                ("autoJump", "false"),
            ],
            sodium_weather: "FAST",
            sodium_leaves: "DEFAULT",
            sodium_vignette: false,
            iris_max_shadow_distance: Some(8),
            show_fps: true,
        }),
        "ultra" => Some(ProfileSpec {
            label: "Cinématique Fluide (PC Puissant)",
            description: "Grande distance d'affichage (16 chunks) avec moteur Sodium optimisé multi-cœurs.",
            options: &[
                ("enableVsync", "false"),
                ("maxFps", "260"),
                ("renderDistance", "16"),
                ("simulationDistance", "10"),
                ("graphicsMode", "1"),
                ("renderClouds", "\"true\""),
                ("particles", "0"),
                ("ao", "true"),
                ("entityShadows", "true"),
                ("biomeBlendRadius", "3"),
                ("mipmapLevels", "4"),
                ("entityDistanceScaling", "1.25"),
                ("rawMouseInput", "true"),
                ("autoJump", "false"),
            ],
            sodium_weather: "FANCY",
            sodium_leaves: "FANCY",
            sodium_vignette: true,
            iris_max_shadow_distance: Some(32),
            show_fps: true,
        }),
        _ => None,
    }
}

pub fn performance_profiles_summary() -> Value {
    let mut out = Map::new();
    for key in ["esports", "balanced", "stream", "ultra"] {
        if let Some(p) = get_profile_spec(key) {
            out.insert(
                key.to_string(),
                json!({
                    "label": p.label,
                    "description": p.description,
                }),
            );
        }
    }
    Value::Object(out)
}

pub fn compute_optimal_jvm_args(java_major: u32, ram_mb: u32) -> Vec<String> {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let gc_threads = (cores / 4).clamp(1, 4);

    if java_major >= 21 {
        vec![
            "-XX:+UseZGC".into(),
            "-XX:+ZGenerational".into(),
            "-XX:+UnlockExperimentalVMOptions".into(),
            "-XX:+DisableExplicitGC".into(),
            "-XX:+AlwaysPreTouch".into(),
            format!("-XX:ConcGCThreads={gc_threads}"),
            "-XX:+PerfDisableSharedMem".into(),
        ]
    } else if java_major >= 17 {
        let region_size = if ram_mb >= 6144 { "16M" } else { "8M" };
        vec![
            "-XX:+UseG1GC".into(),
            "-XX:+ParallelRefProcEnabled".into(),
            "-XX:MaxGCPauseMillis=25".into(),
            "-XX:+UnlockExperimentalVMOptions".into(),
            "-XX:+DisableExplicitGC".into(),
            "-XX:+AlwaysPreTouch".into(),
            "-XX:G1NewSizePercent=30".into(),
            "-XX:G1MaxNewSizePercent=40".into(),
            format!("-XX:G1HeapRegionSize={region_size}"),
            "-XX:G1ReservePercent=20".into(),
            "-XX:InitiatingHeapOccupancyPercent=15".into(),
            "-XX:+PerfDisableSharedMem".into(),
        ]
    } else {
        vec![
            "-XX:+UseG1GC".into(),
            "-XX:MaxGCPauseMillis=50".into(),
            "-XX:+UnlockExperimentalVMOptions".into(),
            "-XX:G1NewSizePercent=20".into(),
            "-XX:G1ReservePercent=20".into(),
        ]
    }
}

pub fn merge_minecraft_options(options_file: &Path, updates: &HashMap<String, String>) {
    let mut existing: HashMap<String, String> = HashMap::new();
    let mut order: Vec<String> = Vec::new();

    if let Ok(raw) = fs::read_to_string(options_file) {
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if !existing.contains_key(k) {
                    order.push(k.to_string());
                }
                existing.insert(k.to_string(), v.to_string());
            }
        }
    }

    let mut sorted_keys: Vec<&String> = updates.keys().collect();
    sorted_keys.sort();
    for k in sorted_keys {
        if !existing.contains_key(k) {
            order.push(k.clone());
        }
        existing.insert(k.clone(), updates[k].clone());
    }

    if let Some(parent) = options_file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut out = String::new();
    for k in order {
        if let Some(v) = existing.get(&k) {
            out.push_str(&k);
            out.push(':');
            out.push_str(v);
            out.push('\n');
        }
    }
    let _ = fs::write(options_file, out);
}

fn deep_merge(base: Value, overlay: Value) -> Value {
    match (base, overlay) {
        (Value::Object(mut b), Value::Object(o)) => {
            for (k, v) in o {
                let next = match b.remove(&k) {
                    Some(existing) => deep_merge(existing, v),
                    None => v,
                };
                b.insert(k, next);
            }
            Value::Object(b)
        }
        (_, o) => o,
    }
}

fn set_properties_key(path: &Path, key: &str, value: &str) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let prefix = format!("{key}=");
    let desired = format!("{prefix}{value}");
    let mut found = false;
    let mut changed = false;
    let mut out: Vec<String> = Vec::new();
    for line in raw.lines() {
        if line.starts_with(&prefix) {
            found = true;
            if line != desired {
                out.push(desired.clone());
                changed = true;
            } else {
                out.push(line.to_string());
            }
        } else {
            out.push(line.to_string());
        }
    }
    if !found {
        out.push(desired);
        changed = true;
    }
    if changed {
        let _ = fs::write(path, format!("{}\n", out.join("\n")));
    }
    changed
}

/// Closest FPS limit Minecraft accepts (steps of 10, up to 260) for a screen's refresh rate.
pub fn fps_cap_for(refresh_hz: Option<u32>) -> u32 {
    ((refresh_hz.unwrap_or(144) + 1) / 10 * 10).clamp(60, 260)
}

pub fn apply_performance_profile(instance_dir: &Path, profile_key: &str) -> Result<Value, String> {
    let Some(profile) = get_profile_spec(profile_key) else {
        return Err(format!("Profil inconnu : {profile_key}"));
    };

    let _ = fs::create_dir_all(instance_dir);
    let config_dir = instance_dir.join("config");
    let _ = fs::create_dir_all(&config_dir);

    let mut opts = HashMap::new();
    for (k, v) in profile.options {
        opts.insert((*k).to_string(), (*v).to_string());
    }
    if profile_key == "balanced" {
        opts.insert("maxFps".into(), fps_cap_for(primary_refresh_rate()).to_string());
    }
    merge_minecraft_options(&instance_dir.join("options.txt"), &opts);

    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let default_threads = if profile_key == "stream" {
        4
    } else {
        (cores / 2).clamp(2, 6)
    };
    let render_ahead = if profile_key == "stream" { 1 } else { 2 };

    let sodium_path = config_dir.join("sodium-options.json");
    let sodium_existing = fs::read_to_string(&sodium_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));

    let sodium_overlay = json!({
        "quality": {
            "weather_quality": profile.sodium_weather,
            "leaves_quality": profile.sodium_leaves,
            "enable_vignette": profile.sodium_vignette,
        },
        "performance": {
            "chunk_builder_threads": default_threads,
            "always_defer_chunk_updates_v2": true,
            "animate_only_visible_textures": true,
            "use_entity_culling": true,
            "use_fog_occlusion": true,
            "use_block_face_culling": true,
            "use_no_error_g_l_context": false,
        },
        "advanced": {
            "cpu_render_ahead_limit": render_ahead,
        }
    });
    let sodium_cfg = deep_merge(sodium_existing, sodium_overlay);
    if let Ok(s) = serde_json::to_string_pretty(&sodium_cfg) {
        let _ = fs::write(&sodium_path, s);
    }

    let iris_path = config_dir.join("iris.properties");
    if let Some(cap) = profile.iris_max_shadow_distance {
        if iris_path.exists() {
            set_properties_key(&iris_path, "maxShadowRenderDistance", &cap.to_string());
        }
    }

    let extra_path = config_dir.join("sodium-extra-options.json");
    let extra_existing = fs::read_to_string(&extra_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));
    let extra_cfg = deep_merge(
        extra_existing,
        json!({
            "extra_settings": {
                // One FPS counter is enough.
                "show_fps": profile.show_fps && !companion_shows_fps(instance_dir),
                "show_f_p_s_extended": true,
                "overlay_corner": "TOP_LEFT",
                "text_contrast": "SHADOW",
            }
        }),
    );
    if let Ok(s) = serde_json::to_string_pretty(&extra_cfg) {
        let _ = fs::write(&extra_path, s);
    }

    Ok(json!({
        "profile": profile_key,
        "label": profile.label,
        "chunk_threads": default_threads,
    }))
}

pub fn ensure_stream_compatible_config(instance_dir: &Path) -> Vec<String> {
    let mut applied = Vec::new();
    let mods_dir = instance_dir.join("mods");
    let config_dir = instance_dir.join("config");

    let mut has_sodium = false;
    if let Ok(entries) = fs::read_dir(&mods_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let low = name.to_ascii_lowercase();
            if !low.ends_with(".jar") {
                continue;
            }
            if low.contains("sodium") && !low.contains("extra") && !low.contains("reeses") {
                has_sodium = true;
            }
            if low.starts_with("dynamic-fps") {
                let disabled = path.with_file_name(format!("{name}.disabled"));
                let ok = if disabled.exists() {
                    fs::remove_file(&path).is_ok()
                } else {
                    fs::rename(&path, &disabled).is_ok()
                };
                if ok {
                    applied.push(format!(
                        "Dynamic FPS désactivé ({name}) pour éviter le blocage 1 FPS sur Discord"
                    ));
                }
            }
        }
    }

    let sodium_path = config_dir.join("sodium-options.json");
    if sodium_path.exists() || has_sodium {
        let mut sodium_cfg = fs::read_to_string(&sodium_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .unwrap_or_else(|| json!({}));

        if !sodium_cfg.is_object() {
            sodium_cfg = json!({});
        }
        let obj = sodium_cfg.as_object_mut().unwrap();
        if !obj.get("performance").map(|v| v.is_object()).unwrap_or(false) {
            obj.insert("performance".into(), json!({}));
        }
        if !obj.get("advanced").map(|v| v.is_object()).unwrap_or(false) {
            obj.insert("advanced".into(), json!({}));
        }

        let mut changed = false;
        let perf = obj.get_mut("performance").unwrap().as_object_mut().unwrap();
        if perf.get("use_no_error_g_l_context") != Some(&Value::Bool(false)) {
            perf.insert("use_no_error_g_l_context".into(), Value::Bool(false));
            changed = true;
        }
        let adv = obj.get_mut("advanced").unwrap().as_object_mut().unwrap();
        let cur_ahead = adv
            .get("cpu_render_ahead_limit")
            .and_then(|v| v.as_i64())
            .unwrap_or(3);
        if cur_ahead > 1 {
            adv.insert("cpu_render_ahead_limit".into(), Value::from(1));
            changed = true;
        }
        if changed || !sodium_path.exists() {
            let _ = fs::create_dir_all(&config_dir);
            if let Ok(s) = serde_json::to_string_pretty(&sodium_cfg) {
                let _ = fs::write(&sodium_path, s);
                applied.push(
                    "Sodium patché (use_no_error_g_l_context=false, render_ahead=1) pour capture Discord fluide"
                        .to_string(),
                );
            }
        }
    }

    let iris_path = config_dir.join("iris.properties");
    if let Ok(text) = fs::read_to_string(&iris_path) {
        for line in text.lines() {
            if let Some(val) = line.strip_prefix("maxShadowRenderDistance=") {
                if let Ok(cur_shadow) = val.trim().parse::<i32>() {
                    if cur_shadow > 12 {
                        set_properties_key(&iris_path, "maxShadowRenderDistance", "8");
                        applied.push(format!(
                            "Iris ombres réduites ({cur_shadow} → 8 chunks) pour éviter la saturation GPU sur Discord"
                        ));
                    }
                }
                break;
            }
        }
    }

    applied
}
