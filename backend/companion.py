"""KZ-Luncher Companion Mod manager & live bi-directional state bridge (kz-client-sync.json)."""

from __future__ import annotations

import hashlib
import json
import shutil
import time
from pathlib import Path
from typing import Any

from backend.config import ConfigManager
from backend.cosmetics import CosmeticsLocker
from backend.profile import UserProfileManager

RESOURCES_DIR = Path(__file__).resolve().parent / "resources"
BUNDLED_COMPANION_JAR = RESOURCES_DIR / "kz-client-1.21.4.jar"
DEPLOYED_JAR_NAME = "kz-client-2.0.0+1.21.4.jar"

THEME_PALETTES: dict[str, dict[str, str]] = {
    "aurora": {"label": "KZ CARBON", "accent": "#22c55e", "surface": "#141a17"},
    "crimson": {"label": "CRIMSON", "accent": "#e11d48", "surface": "#1d1318"},
    "emerald": {"label": "COBALT", "accent": "#3b82f6", "surface": "#131b2e"},
    "nebula": {"label": "AMBER", "accent": "#f59e0b", "surface": "#1f1911"},
    "frost": {"label": "MONO", "accent": "#e4e4e7", "surface": "#17191f"},
    "cozy": {"label": "COZY", "accent": "#f9a8d4", "surface": "#2a2032"},
}

DEFAULT_HUD_CONFIG: dict[str, bool] = {
    "enabled": True,
    "fps": True,
    "cps": True,
    "coords": True,
    "keystrokes": True,
    "armor": True,
    "watermark": True,
}


def _sha1_bytes(data: bytes) -> str:
    return hashlib.sha1(data).hexdigest()


def sync_file_path(instance_dir: Path) -> Path:
    return instance_dir / "config" / "kz-client-sync.json"


def is_companion_installed(instance_dir: Path) -> bool:
    mods_dir = instance_dir / "mods"
    if not mods_dir.exists():
        return False
    return any(p.name.startswith("kz-client") and p.suffix == ".jar" for p in mods_dir.iterdir() if p.is_file())


def ensure_companion_mod(
    instance_dir: Path,
    loader: str,
    mc_version: str,
    enabled: bool = True,
) -> str | None:
    """Install, update, or disable the bundled KZ-Client Fabric companion mod for 1.21.4."""
    if loader not in ("fabric", "quilt"):
        return None
    mods_dir = instance_dir / "mods"
    mods_dir.mkdir(parents=True, exist_ok=True)

    if not enabled:
        disabled_any = False
        for jar in list(mods_dir.glob("kz-client*.jar")):
            target = jar.with_name(jar.name + ".disabled")
            if target.exists():
                jar.unlink(missing_ok=True)
            else:
                jar.rename(target)
            disabled_any = True
        return "Mod compagnon KZ-Client désactivé" if disabled_any else None

    if mc_version != "1.21.4" or not BUNDLED_COMPANION_JAR.exists():
        return None

    # Clean up any older or .disabled kz-client jars
    for old in list(mods_dir.glob("kz-client*")):
        if old.name != DEPLOYED_JAR_NAME:
            old.unlink(missing_ok=True)

    dest = mods_dir / DEPLOYED_JAR_NAME
    src_bytes = BUNDLED_COMPANION_JAR.read_bytes()
    if dest.exists() and _sha1_bytes(dest.read_bytes()) == _sha1_bytes(src_bytes):
        return None

    shutil.copy2(BUNDLED_COMPANION_JAR, dest)
    return f"Mod compagnon KZ-Client synchronisé ({DEPLOYED_JAR_NAME})"


def sync_companion_state(
    instance_dir: Path,
    config: ConfigManager,
    cosmetics: CosmeticsLocker,
    profile: UserProfileManager,
) -> dict[str, Any]:
    """Write live launcher theme, profile, servers, and K4ZOKU cosmetics to kz-client-sync.json."""
    path = sync_file_path(instance_dir)
    path.parent.mkdir(parents=True, exist_ok=True)

    existing: dict[str, Any] = {}
    if path.exists():
        try:
            existing = json.loads(path.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            existing = {}

    theme_key = config.settings.theme if config.settings.theme in THEME_PALETTES else "aurora"
    palette = THEME_PALETTES[theme_key]
    active_acc = config.get_active_account()
    prof_data = profile.data

    hud = dict(DEFAULT_HUD_CONFIG)
    if isinstance(existing.get("hud"), dict):
        for k in hud:
            if k in existing["hud"]:
                hud[k] = bool(existing["hud"][k])

    queue = existing.get("live_commands_queue")
    if not isinstance(queue, list):
        queue = []

    payload: dict[str, Any] = {
        "version": "2.0.0",
        "updated_at": int(time.time() * 1000),
        "theme": theme_key,
        "theme_label": palette["label"],
        "accent_hex": palette["accent"],
        "surface_hex": palette["surface"],
        "language": config.settings.language,
        "player_name": prof_data.get("display_name") or active_acc.username,
        "account_username": active_acc.username,
        "guild_tag": prof_data.get("guild_tag", "K4ZK"),
        "custom_status": prof_data.get("custom_status", "/K4ZOKU"),
        "status": prof_data.get("status", "online"),
        "saved_servers": [dict(s) for s in config.settings.saved_servers],
        "cosmetics": {
            "color": cosmetics.color,
            "equipped": dict(cosmetics.equipped),
        },
        "hud": hud,
        "live_commands_queue": queue,
    }
    path.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")
    return payload


def read_companion_cosmetics_back(instance_dir: Path, cosmetics: CosmeticsLocker) -> bool:
    """Import any in-game cosmetic changes saved by kz-client back into CosmeticsLocker."""
    path = sync_file_path(instance_dir)
    if not path.exists():
        return False
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
        cos = raw.get("cosmetics", {})
        eq = cos.get("equipped", {})
        if not isinstance(eq, dict):
            return False
        changed = False
        for slot, item_id in eq.items():
            if slot in cosmetics.equipped and isinstance(item_id, str) and cosmetics.equipped[slot] != item_id:
                if item_id:
                    cosmetics.equip(item_id)
                else:
                    cosmetics.unequip_slot(slot)
                changed = True
        return changed
    except (json.JSONDecodeError, OSError, ValueError):
        return False


def queue_live_world_commands(instance_dir: Path, updates: dict[str, Any]) -> list[str]:
    """Append live singleplayer commands into kz-client-sync.json for immediate execution in-game."""
    path = sync_file_path(instance_dir)
    path.parent.mkdir(parents=True, exist_ok=True)
    data: dict[str, Any] = {}
    if path.exists():
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            data = {}

    queue = data.get("live_commands_queue")
    if not isinstance(queue, list):
        queue = []

    queued_labels: list[str] = []
    ts = int(time.time() * 1000)

    if "game_type" in updates:
        gt = max(0, min(3, int(updates["game_type"])))
        queue.append({"id": f"{ts}-gt", "action": "game_type", "value": gt})
        queued_labels.append(f"gamemode={gt}")
    if "day_time" in updates:
        dt = max(0, int(updates["day_time"]))
        queue.append({"id": f"{ts}-dt", "action": "day_time", "value": dt})
        queued_labels.append(f"time={dt}")
    if updates.get("clear_weather"):
        queue.append({"id": f"{ts}-cw", "action": "clear_weather"})
        queued_labels.append("weather=clear")
    if updates.get("heal_player"):
        queue.append({"id": f"{ts}-hp", "action": "heal_player"})
        queued_labels.append("heal")
    if "add_xp_levels" in updates:
        xp = int(updates["add_xp_levels"])
        queue.append({"id": f"{ts}-xp", "action": "add_xp_levels", "value": xp})
        queued_labels.append(f"xp+{xp}")

    rule_map = {
        "keep_inventory": "keepInventory",
        "mob_griefing": "mobGriefing",
        "daylight_cycle": "doDaylightCycle",
        "weather_cycle": "doWeatherCycle",
        "fire_tick": "doFireTick",
    }
    for key, rule_name in rule_map.items():
        if key in updates:
            val = bool(updates[key])
            queue.append({"id": f"{ts}-{rule_name}", "action": "gamerule", "rule": rule_name, "value": val})
            queued_labels.append(f"{rule_name}={val}")

    data["live_commands_queue"] = queue[-30:]
    data["updated_at"] = ts
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8")
    return queued_labels
