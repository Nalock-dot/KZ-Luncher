"""Pure-Python Minecraft NBT (Named Binary Tag) reader/writer for singleplayer level.dat."""

from __future__ import annotations

import gzip
import io
import os
import shutil
import struct
from pathlib import Path
from typing import Any

if os.name == "nt":
    import msvcrt
else:  # pragma: no cover
    msvcrt = None

TAG_END = 0
TAG_BYTE = 1
TAG_SHORT = 2
TAG_INT = 3
TAG_LONG = 4
TAG_FLOAT = 5
TAG_DOUBLE = 6
TAG_BYTE_ARRAY = 7
TAG_STRING = 8
TAG_LIST = 9
TAG_COMPOUND = 10
TAG_INT_ARRAY = 11
TAG_LONG_ARRAY = 12


class _NbtTag:
    """Typed wrapper to preserve exact NBT tag types during round-trip serialization."""

    __slots__ = ("tag_type", "value", "elem_type")

    def __init__(self, tag_type: int, value: Any, elem_type: int = TAG_END) -> None:
        self.tag_type = tag_type
        self.value = value
        self.elem_type = elem_type


def _read_str(buf: io.BytesIO) -> str:
    (length,) = struct.unpack(">H", buf.read(2))
    return buf.read(length).decode("utf-8", errors="replace")


def _write_str(buf: io.BytesIO, text: str) -> None:
    raw = text.encode("utf-8")
    buf.write(struct.pack(">H", len(raw)))
    buf.write(raw)


def _read_payload(buf: io.BytesIO, tag_type: int) -> _NbtTag:
    if tag_type == TAG_BYTE:
        return _NbtTag(TAG_BYTE, struct.unpack(">b", buf.read(1))[0])
    if tag_type == TAG_SHORT:
        return _NbtTag(TAG_SHORT, struct.unpack(">h", buf.read(2))[0])
    if tag_type == TAG_INT:
        return _NbtTag(TAG_INT, struct.unpack(">i", buf.read(4))[0])
    if tag_type == TAG_LONG:
        return _NbtTag(TAG_LONG, struct.unpack(">q", buf.read(8))[0])
    if tag_type == TAG_FLOAT:
        return _NbtTag(TAG_FLOAT, struct.unpack(">f", buf.read(4))[0])
    if tag_type == TAG_DOUBLE:
        return _NbtTag(TAG_DOUBLE, struct.unpack(">d", buf.read(8))[0])
    if tag_type == TAG_BYTE_ARRAY:
        (n,) = struct.unpack(">i", buf.read(4))
        return _NbtTag(TAG_BYTE_ARRAY, buf.read(n))
    if tag_type == TAG_STRING:
        return _NbtTag(TAG_STRING, _read_str(buf))
    if tag_type == TAG_LIST:
        (elem_type,) = struct.unpack(">b", buf.read(1))
        (n,) = struct.unpack(">i", buf.read(4))
        items = [_read_payload(buf, elem_type) for _ in range(max(0, n))]
        return _NbtTag(TAG_LIST, items, elem_type=elem_type)
    if tag_type == TAG_COMPOUND:
        out: dict[str, _NbtTag] = {}
        while True:
            raw_t = buf.read(1)
            if not raw_t:
                break
            (t,) = struct.unpack(">b", raw_t)
            if t == TAG_END:
                break
            name = _read_str(buf)
            out[name] = _read_payload(buf, t)
        return _NbtTag(TAG_COMPOUND, out)
    if tag_type == TAG_INT_ARRAY:
        (n,) = struct.unpack(">i", buf.read(4))
        return _NbtTag(TAG_INT_ARRAY, list(struct.unpack(f">{n}i", buf.read(4 * n))))
    if tag_type == TAG_LONG_ARRAY:
        (n,) = struct.unpack(">i", buf.read(4))
        return _NbtTag(TAG_LONG_ARRAY, list(struct.unpack(f">{n}q", buf.read(8 * n))))
    raise ValueError(f"Tag NBT inconnu : {tag_type}")


def _write_payload(buf: io.BytesIO, tag: _NbtTag) -> None:
    t = tag.tag_type
    v = tag.value
    if t == TAG_BYTE:
        buf.write(struct.pack(">b", int(v)))
    elif t == TAG_SHORT:
        buf.write(struct.pack(">h", int(v)))
    elif t == TAG_INT:
        buf.write(struct.pack(">i", int(v)))
    elif t == TAG_LONG:
        buf.write(struct.pack(">q", int(v)))
    elif t == TAG_FLOAT:
        buf.write(struct.pack(">f", float(v)))
    elif t == TAG_DOUBLE:
        buf.write(struct.pack(">d", float(v)))
    elif t == TAG_BYTE_ARRAY:
        buf.write(struct.pack(">i", len(v)))
        buf.write(v)
    elif t == TAG_STRING:
        _write_str(buf, str(v))
    elif t == TAG_LIST:
        buf.write(struct.pack(">b", tag.elem_type))
        buf.write(struct.pack(">i", len(v)))
        for item in v:
            _write_payload(buf, item)
    elif t == TAG_COMPOUND:
        for k, child in v.items():
            buf.write(struct.pack(">b", child.tag_type))
            _write_str(buf, k)
            _write_payload(buf, child)
        buf.write(struct.pack(">b", TAG_END))
    elif t == TAG_INT_ARRAY:
        buf.write(struct.pack(">i", len(v)))
        if v:
            buf.write(struct.pack(f">{len(v)}i", *v))
    elif t == TAG_LONG_ARRAY:
        buf.write(struct.pack(">i", len(v)))
        if v:
            buf.write(struct.pack(f">{len(v)}q", *v))


def load_nbt_file(path: Path) -> tuple[str, _NbtTag]:
    raw = path.read_bytes()
    if raw[:2] == b"\x1f\x8b":
        raw = gzip.decompress(raw)
    buf = io.BytesIO(raw)
    (root_type,) = struct.unpack(">b", buf.read(1))
    if root_type != TAG_COMPOUND:
        raise ValueError("Fichier level.dat invalide (racine non Compound).")
    root_name = _read_str(buf)
    return root_name, _read_payload(buf, TAG_COMPOUND)


def save_nbt_file(path: Path, root_name: str, root_tag: _NbtTag) -> None:
    buf = io.BytesIO()
    buf.write(struct.pack(">b", TAG_COMPOUND))
    _write_str(buf, root_name)
    _write_payload(buf, root_tag)
    compressed = gzip.compress(buf.getvalue())
    path.write_bytes(compressed)


def _get_compound(parent: _NbtTag, key: str) -> dict[str, _NbtTag]:
    d = parent.value
    if key in d and d[key].tag_type == TAG_COMPOUND:
        return d[key].value
    return {}


def is_world_locked(world_dir: Path) -> bool:
    """Return True if Minecraft currently holds an OS lock on session.lock."""
    lock_file = world_dir / "session.lock"
    if not lock_file.exists():
        return False
    if msvcrt is None:
        return False
    try:
        with lock_file.open("r+b") as handle:
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
            msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
            return False
    except OSError:
        return True


def read_world_cheats(world_dir: Path) -> dict[str, Any]:
    """Read singleplayer cheats, gamemode, gamerules, weather, and player stats from level.dat."""
    level_dat = world_dir / "level.dat"
    if not level_dat.exists():
        raise FileNotFoundError("level.dat introuvable dans ce monde.")

    _, root = load_nbt_file(level_dat)
    data = _get_compound(root, "Data") or root.value
    rules = data["GameRules"].value if "GameRules" in data and data["GameRules"].tag_type == TAG_COMPOUND else {}
    player = data["Player"].value if "Player" in data and data["Player"].tag_type == TAG_COMPOUND else {}

    def rule_bool(name: str, default: bool) -> bool:
        if name in rules:
            return str(rules[name].value).lower() == "true"
        return default

    return {
        "world_name": str(data["LevelName"].value) if "LevelName" in data else world_dir.name,
        "world_locked": is_world_locked(world_dir),
        "allow_commands": bool(data["allowCommands"].value) if "allowCommands" in data else False,
        "game_type": int(data["GameType"].value) if "GameType" in data else 0,
        "day_time": int(data["DayTime"].value) if "DayTime" in data else 1000,
        "raining": bool(data["raining"].value) if "raining" in data else False,
        "thundering": bool(data["thundering"].value) if "thundering" in data else False,
        "keep_inventory": rule_bool("keepInventory", False),
        "mob_griefing": rule_bool("mobGriefing", True),
        "daylight_cycle": rule_bool("doDaylightCycle", True),
        "weather_cycle": rule_bool("doWeatherCycle", True),
        "fire_tick": rule_bool("doFireTick", True),
        "has_player": bool(player),
        "player_health": round(float(player["Health"].value), 1) if "Health" in player else 20.0,
        "player_food": int(player["foodLevel"].value) if "foodLevel" in player else 20,
        "player_xp_level": int(player["XpLevel"].value) if "XpLevel" in player else 0,
    }


def write_world_cheats(world_dir: Path, updates: dict[str, Any]) -> dict[str, Any]:
    """Update singleplayer cheats in level.dat (creates level.dat.bak safety backup once)."""
    level_dat = world_dir / "level.dat"
    if not level_dat.exists():
        raise FileNotFoundError("level.dat introuvable dans ce monde.")

    if is_world_locked(world_dir):
        raise RuntimeError(
            "Ce monde est actuellement ouvert dans Minecraft ! "
            "Quitte d'abord le monde (retour au menu Solo) avant d'appliquer les commandes."
        )

    backup_path = world_dir / "level.dat.bak"
    if not backup_path.exists():
        shutil.copy2(level_dat, backup_path)

    root_name, root = load_nbt_file(level_dat)
    data = _get_compound(root, "Data") or root.value

    if "allow_commands" in updates:
        data["allowCommands"] = _NbtTag(TAG_BYTE, 1 if updates["allow_commands"] else 0)
    if "game_type" in updates:
        gt = max(0, min(3, int(updates["game_type"])))
        data["GameType"] = _NbtTag(TAG_INT, gt)
        if "Player" in data and data["Player"].tag_type == TAG_COMPOUND:
            player = data["Player"].value
            player["playerGameType"] = _NbtTag(TAG_INT, gt)
            if "abilities" in player and player["abilities"].tag_type == TAG_COMPOUND:
                ab = player["abilities"].value
                ab["mayfly"] = _NbtTag(TAG_BYTE, 1 if gt in (1, 3) else 0)
                ab["instabuild"] = _NbtTag(TAG_BYTE, 1 if gt == 1 else 0)
                ab["invulnerable"] = _NbtTag(TAG_BYTE, 1 if gt in (1, 3) else 0)
                ab["mayBuild"] = _NbtTag(TAG_BYTE, 0 if gt in (2, 3) else 1)
                if gt == 3:
                    ab["flying"] = _NbtTag(TAG_BYTE, 1)
                elif gt in (0, 2):
                    ab["flying"] = _NbtTag(TAG_BYTE, 0)
    if "day_time" in updates:
        data["DayTime"] = _NbtTag(TAG_LONG, max(0, int(updates["day_time"])))
    if updates.get("clear_weather"):
        data["raining"] = _NbtTag(TAG_BYTE, 0)
        data["thundering"] = _NbtTag(TAG_BYTE, 0)
        data["rainTime"] = _NbtTag(TAG_INT, 120000)
        data["thunderTime"] = _NbtTag(TAG_INT, 120000)
        if "clearWeatherTime" in data:
            data["clearWeatherTime"] = _NbtTag(TAG_INT, 120000)

    # GameRules
    if "GameRules" not in data or data["GameRules"].tag_type != TAG_COMPOUND:
        data["GameRules"] = _NbtTag(TAG_COMPOUND, {})
    rules = data["GameRules"].value
    rule_map = {
        "keep_inventory": "keepInventory",
        "mob_griefing": "mobGriefing",
        "daylight_cycle": "doDaylightCycle",
        "weather_cycle": "doWeatherCycle",
        "fire_tick": "doFireTick",
    }
    for key, nbt_key in rule_map.items():
        if key in updates:
            rules[nbt_key] = _NbtTag(TAG_STRING, "true" if updates[key] else "false")

    # Singleplayer Player stats
    if "Player" in data and data["Player"].tag_type == TAG_COMPOUND:
        player = data["Player"].value
        if updates.get("heal_player"):
            player["Health"] = _NbtTag(TAG_FLOAT, 20.0)
            player["foodLevel"] = _NbtTag(TAG_INT, 20)
            player["foodSaturationLevel"] = _NbtTag(TAG_FLOAT, 5.0)
        if "add_xp_levels" in updates:
            cur = int(player["XpLevel"].value) if "XpLevel" in player else 0
            player["XpLevel"] = _NbtTag(TAG_INT, max(0, cur + int(updates["add_xp_levels"])))

    save_nbt_file(level_dat, root_name, root)
    return read_world_cheats(world_dir)
