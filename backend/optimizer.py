"""Aurora Turbo Engine: FPS profiles, options.txt/Sodium tuning, and low-latency JVM optimizer."""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

# Curated battle-tested FPS optimization mods on Modrinth (Fabric/Quilt)
ULTRA_FPS_MODS: list[tuple[str, str]] = [
    ("fabric-api", "Fabric API"),
    ("sodium", "Sodium (Moteur OpenGL ultra-rapide)"),
    ("lithium", "Lithium (Physique & ticks optimisés)"),
    ("ferrite-core", "FerriteCore (-45% RAM)"),
    ("immediatelyfast", "ImmediatelyFast (Entités & HUD)"),
    ("entityculling", "Entity Culling (Masquage hors-champ)"),
    ("modernfix", "ModernFix (Démarrage rapide)"),
    ("cubes-without-borders", "Cubes Without Borders (Plein écran sans bordure — Anti-bug Discord)"),
    ("badoptimizations", "BadOptimizations (Micro-optimisations)"),
    ("sodium-extra", "Sodium Extra (Compteur FPS & options)"),
    ("reeses-sodium-options", "Reese's Sodium Options (Menu propre)"),
    ("iris", "Iris Shaders (Support Shaders haute perf)"),
]

PERFORMANCE_PROFILES: dict[str, dict[str, Any]] = {
    "esports": {
        "label": "Compétitif / Max FPS (PvP)",
        "description": "Latence minimale, micro-freezes supprimés, FPS maximum et compteur FPS activé.",
        "options": {
            "enableVsync": "false",
            "maxFps": "260",
            "renderDistance": "8",
            "simulationDistance": "6",
            "graphicsMode": "0",  # Fast
            "renderClouds": '"false"',
            "particles": "2",  # Minimal
            "ao": "false",
            "entityShadows": "false",
            "biomeBlendRadius": "0",
            "mipmapLevels": "2",
            "entityDistanceScaling": "0.75",
            "rawMouseInput": "true",
            "autoJump": "false",
            "bobView": "false",
        },
        "sodium": {
            "quality": {
                "weather_quality": "FAST",
                "leaves_quality": "FAST",
                "enable_vignette": False,
            },
            "performance": {
                "chunk_builder_threads": 0,
                "always_defer_chunk_updates_v2": True,
                "animate_only_visible_textures": True,
                "use_entity_culling": True,
                "use_fog_occlusion": True,
                "use_block_face_culling": True,
                "use_no_error_g_l_context": False,
            },
        },
        "show_fps": True,
    },
    "balanced": {
        "label": "Fluide & Beau (Compatible Stream)",
        "description": "Équilibre parfait (144 FPS cap pour garder du GPU libre pour Discord/OBS).",
        "options": {
            "enableVsync": "false",
            "maxFps": "144",
            "renderDistance": "12",
            "simulationDistance": "8",
            "graphicsMode": "1",  # Fancy
            "renderClouds": '"fast"',
            "particles": "1",  # Decreased
            "ao": "true",
            "entityShadows": "true",
            "biomeBlendRadius": "2",
            "mipmapLevels": "4",
            "entityDistanceScaling": "1.0",
            "rawMouseInput": "true",
            "autoJump": "false",
        },
        "sodium": {
            "quality": {
                "weather_quality": "DEFAULT",
                "leaves_quality": "DEFAULT",
                "enable_vignette": True,
            },
            "performance": {
                "chunk_builder_threads": 0,
                "always_defer_chunk_updates_v2": True,
                "animate_only_visible_textures": True,
                "use_entity_culling": True,
                "use_fog_occlusion": True,
                "use_block_face_culling": True,
                "use_no_error_g_l_context": False,
            },
        },
        "show_fps": True,
    },
    "stream": {
        "label": "Mode Stream Discord (Anti-1 FPS)",
        "description": "Garde 20-30% de GPU libre pour l'encodeur Discord même avec Shaders (60 FPS cap, ombres 8 chunks, render-ahead 1).",
        "options": {
            "enableVsync": "false",
            "maxFps": "60",
            "renderDistance": "10",
            "simulationDistance": "8",
            "graphicsMode": "1",
            "renderClouds": '"fast"',
            "particles": "1",
            "ao": "true",
            "entityShadows": "true",
            "biomeBlendRadius": "2",
            "mipmapLevels": "4",
            "entityDistanceScaling": "1.0",
            "rawMouseInput": "true",
            "autoJump": "false",
        },
        "sodium": {
            "quality": {
                "weather_quality": "FAST",
                "leaves_quality": "DEFAULT",
                "enable_vignette": False,
            },
            "performance": {
                "chunk_builder_threads": 4,
                "always_defer_chunk_updates_v2": True,
                "animate_only_visible_textures": True,
                "use_entity_culling": True,
                "use_fog_occlusion": True,
                "use_block_face_culling": True,
                "use_no_error_g_l_context": False,
            },
            "advanced": {
                "cpu_render_ahead_limit": 1,
            },
        },
        "iris_max_shadow_distance": 8,
        "show_fps": True,
    },
    "ultra": {
        "label": "Cinématique Fluide (PC Puissant)",
        "description": "Grande distance d'affichage (16 chunks) avec moteur Sodium optimisé multi-cœurs.",
        "options": {
            "enableVsync": "false",
            "maxFps": "260",
            "renderDistance": "16",
            "simulationDistance": "10",
            "graphicsMode": "1",
            "renderClouds": '"true"',
            "particles": "0",  # All
            "ao": "true",
            "entityShadows": "true",
            "biomeBlendRadius": "3",
            "mipmapLevels": "4",
            "entityDistanceScaling": "1.25",
            "rawMouseInput": "true",
            "autoJump": "false",
        },
        "sodium": {
            "quality": {
                "weather_quality": "FANCY",
                "leaves_quality": "FANCY",
                "enable_vignette": True,
            },
            "performance": {
                "chunk_builder_threads": 0,
                "always_defer_chunk_updates_v2": True,
                "animate_only_visible_textures": True,
                "use_entity_culling": True,
                "use_fog_occlusion": True,
                "use_block_face_culling": True,
                "use_no_error_g_l_context": False,
            },
        },
        "show_fps": True,
    },
}


def compute_optimal_jvm_args(java_major: int, ram_mb: int) -> list[str]:
    """Select the lowest-latency JVM flags for the detected Java version and RAM.

    Java 21+ uses Generational ZGC (<0.5ms GC pauses — eliminates stutter spikes).
    Java 17 uses low-pause tuned G1GC.
    Java 8 uses conservative GC flags compatible with legacy clients.
    """
    cores = os.cpu_count() or 4
    gc_threads = max(1, min(4, cores // 4))

    if java_major >= 21:
        return [
            "-XX:+UseZGC",
            "-XX:+ZGenerational",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:+AlwaysPreTouch",
            f"-XX:ConcGCThreads={gc_threads}",
            "-XX:+PerfDisableSharedMem",
        ]
    if java_major >= 17:
        region_size = "16M" if ram_mb >= 6144 else "8M"
        return [
            "-XX:+UseG1GC",
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=25",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:+AlwaysPreTouch",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            f"-XX:G1HeapRegionSize={region_size}",
            "-XX:G1ReservePercent=20",
            "-XX:InitiatingHeapOccupancyPercent=15",
            "-XX:+PerfDisableSharedMem",
        ]
    return [
        "-XX:+UseG1GC",
        "-XX:MaxGCPauseMillis=50",
        "-XX:+UnlockExperimentalVMOptions",
        "-XX:G1NewSizePercent=20",
        "-XX:G1ReservePercent=20",
    ]


def merge_minecraft_options(options_file: Path, updates: dict[str, str]) -> None:
    """Safely merge performance settings into options.txt while preserving keybinds & audio."""
    existing: dict[str, str] = {}
    order: list[str] = []

    if options_file.exists():
        for raw_line in options_file.read_text(encoding="utf-8", errors="replace").splitlines():
            if ":" in raw_line:
                key, value = raw_line.split(":", 1)
                if key not in existing:
                    order.append(key)
                existing[key] = value

    for key, value in updates.items():
        if key not in existing:
            order.append(key)
        existing[key] = value

    options_file.parent.mkdir(parents=True, exist_ok=True)
    content = "\n".join(f"{k}:{existing[k]}" for k in order) + "\n"
    options_file.write_text(content, encoding="utf-8")


def _deep_merge(base: dict[str, Any], overlay: dict[str, Any]) -> dict[str, Any]:
    out = dict(base)
    for k, v in overlay.items():
        if isinstance(v, dict) and isinstance(out.get(k), dict):
            out[k] = _deep_merge(out[k], v)
        else:
            out[k] = v
    return out


def apply_performance_profile(instance_dir: Path, profile_key: str = "balanced") -> dict[str, Any]:
    """Write tuned options.txt, sodium-options.json, and sodium-extra-options.json for an instance."""
    if profile_key not in PERFORMANCE_PROFILES:
        raise ValueError(f"Profil inconnu : {profile_key}")

    profile = PERFORMANCE_PROFILES[profile_key]
    instance_dir.mkdir(parents=True, exist_ok=True)
    config_dir = instance_dir / "config"
    config_dir.mkdir(parents=True, exist_ok=True)

    # 1. Tune options.txt (preserves user's keybinds & language)
    merge_minecraft_options(instance_dir / "options.txt", profile["options"])

    # 2. Tune Sodium config (pick smart chunk builder thread count)
    sodium_path = config_dir / "sodium-options.json"
    sodium_existing: dict[str, Any] = {}
    if sodium_path.exists():
        try:
            sodium_existing = json.loads(sodium_path.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            sodium_existing = {}

    sodium_cfg = _deep_merge(sodium_existing, profile["sodium"])
    cores = os.cpu_count() or 4
    default_threads = 4 if profile_key == "stream" else max(2, min(6, cores // 2))
    sodium_cfg.setdefault("performance", {})["chunk_builder_threads"] = default_threads
    sodium_cfg.setdefault("performance", {})["use_no_error_g_l_context"] = False
    sodium_cfg.setdefault("advanced", {})["cpu_render_ahead_limit"] = 1 if profile_key == "stream" else 2
    sodium_path.write_text(json.dumps(sodium_cfg, indent=2), encoding="utf-8")

    # 2b. Tune Iris shadow distance when requested (prevents 99% GPU saturation during Discord stream)
    iris_path = config_dir / "iris.properties"
    shadow_cap = profile.get("iris_max_shadow_distance")
    if shadow_cap is not None and iris_path.exists():
        _set_properties_key(iris_path, "maxShadowRenderDistance", str(shadow_cap))

    # 3. Tune Sodium Extra (enable crisp FPS HUD like Lunar/Badlion)
    extra_path = config_dir / "sodium-extra-options.json"
    extra_existing: dict[str, Any] = {}
    if extra_path.exists():
        try:
            extra_existing = json.loads(extra_path.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            extra_existing = {}
    extra_cfg = _deep_merge(
        extra_existing,
        {
            "extra_settings": {
                "show_fps": profile.get("show_fps", True),
                "show_fps_extended": True,
                "overlay_corner": "TOP_LEFT",
                "text_contrast": "SHADOW",
            }
        },
    )
    extra_path.write_text(json.dumps(extra_cfg, indent=2), encoding="utf-8")

    return {
        "profile": profile_key,
        "label": profile["label"],
        "chunk_threads": sodium_cfg["performance"]["chunk_builder_threads"],
    }


def _set_properties_key(path: Path, key: str, value: str) -> bool:
    """Update or append a key=value line in a Java .properties file. Returns True if changed."""
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    prefix = f"{key}="
    found = False
    changed = False
    out: list[str] = []
    for line in lines:
        if line.startswith(prefix):
            found = True
            if line != f"{prefix}{value}":
                out.append(f"{prefix}{value}")
                changed = True
            else:
                out.append(line)
        else:
            out.append(line)
    if not found:
        out.append(f"{prefix}{value}")
        changed = True
    if changed:
        path.write_text("\n".join(out) + "\n", encoding="utf-8")
    return changed


def ensure_stream_compatible_config(instance_dir: Path) -> list[str]:
    """Auto-fix known OpenGL / Discord screen-share 1-FPS issues before launching an instance.

    1. Forces Sodium `use_no_error_g_l_context = False` and caps `cpu_render_ahead_limit <= 2`
       (GL_KHR_no_error breaks Discord/OBS OpenGL capture hooks on Windows).
    2. Disables `dynamic-fps*.jar` if present (its default 1-FPS unfocused throttle drops
       Discord screen shares to 1 FPS whenever Discord interacts with the game window).
    """
    applied: list[str] = []
    mods_dir = instance_dir / "mods"
    config_dir = instance_dir / "config"

    has_sodium = False
    if mods_dir.exists():
        for jar in mods_dir.glob("*.jar"):
            low = jar.name.lower()
            if "sodium" in low and "extra" not in low and "reeses" not in low:
                has_sodium = True
            if low.startswith("dynamic-fps"):
                disabled_path = jar.with_name(jar.name + ".disabled")
                try:
                    if disabled_path.exists():
                        jar.unlink()
                    else:
                        jar.rename(disabled_path)
                    applied.append(f"Dynamic FPS désactivé ({jar.name}) pour éviter le blocage 1 FPS sur Discord")
                except OSError:
                    pass

    sodium_path = config_dir / "sodium-options.json"
    if sodium_path.exists() or has_sodium:
        sodium_cfg: dict[str, Any] = {}
        if sodium_path.exists():
            try:
                sodium_cfg = json.loads(sodium_path.read_text(encoding="utf-8"))
            except (json.JSONDecodeError, OSError):
                sodium_cfg = {}
        perf = sodium_cfg.setdefault("performance", {})
        adv = sodium_cfg.setdefault("advanced", {})
        changed = False
        if perf.get("use_no_error_g_l_context", True) is not False:
            perf["use_no_error_g_l_context"] = False
            changed = True
        if int(adv.get("cpu_render_ahead_limit", 3)) > 1:
            adv["cpu_render_ahead_limit"] = 1
            changed = True
        if changed or not sodium_path.exists():
            config_dir.mkdir(parents=True, exist_ok=True)
            sodium_path.write_text(json.dumps(sodium_cfg, indent=2), encoding="utf-8")
            applied.append("Sodium patché (use_no_error_g_l_context=false, render_ahead=1) pour capture Discord fluide")

    iris_path = config_dir / "iris.properties"
    if iris_path.exists():
        try:
            text = iris_path.read_text(encoding="utf-8", errors="replace")
            for line in text.splitlines():
                if line.startswith("maxShadowRenderDistance="):
                    cur_shadow = int(line.split("=", 1)[1].strip())
                    if cur_shadow > 12:
                        _set_properties_key(iris_path, "maxShadowRenderDistance", "8")
                        applied.append(
                            f"Iris ombres réduites ({cur_shadow} → 8 chunks) pour éviter la saturation GPU sur Discord"
                        )
                    break
        except (ValueError, OSError):
            pass

    return applied
