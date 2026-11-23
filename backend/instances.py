"""Multi-instance management, Fabric & Quilt loader integration, playtime and screenshots."""

from __future__ import annotations

import base64
import json
import platform
import re
import shutil
import subprocess
import zipfile
from dataclasses import asdict, dataclass
from datetime import datetime
from pathlib import Path
from typing import Any

from backend.mojang_api import create_http_session
from backend.nbt import read_world_cheats, write_world_cheats
from backend.optimizer import merge_minecraft_options
from backend.security import is_safe_filename, redact_sensitive_text, scan_mod_jar

FABRIC_META_URL = "https://meta.fabricmc.net/v2"
QUILT_META_URL = "https://meta.quiltmc.org/v3"

_SESSION = create_http_session(pool_size=8)


@dataclass
class GameInstance:
    """Represents an isolated Minecraft profile/instance."""

    id: str
    name: str
    mc_version: str
    loader: str = "vanilla"  # "vanilla" | "fabric" | "quilt"
    loader_version: str = ""
    ram_mb: int = 0  # 0 = use global setting
    icon: str = "aurora"
    accent: str = "#38bdf8"
    last_played: str = ""
    playtime_seconds: int = 0
    modpack_source: str = ""

    @property
    def is_modded(self) -> bool:
        return self.loader != "vanilla"


def slugify(name: str) -> str:
    """Create a filesystem-safe instance ID."""
    cleaned = re.sub(r"[^a-zA-Z0-9_-]+", "-", name.strip().lower()).strip("-")
    return cleaned or "instance"


def _extract_jar_icon(zf: zipfile.ZipFile, icon_ref: Any) -> str:
    """Safely extract an embedded PNG icon from a mod JAR as a base64 data URI."""
    candidates: list[str] = []
    if isinstance(icon_ref, str) and icon_ref.strip():
        candidates.append(icon_ref.strip().lstrip("/"))
    elif isinstance(icon_ref, dict):
        # Pick largest or 64px icon from size map
        for pref in ("64", "128", "48", "32", "256"):
            if pref in icon_ref and isinstance(icon_ref[pref], str):
                candidates.append(icon_ref[pref].strip().lstrip("/"))
        for val in icon_ref.values():
            if isinstance(val, str):
                candidates.append(val.strip().lstrip("/"))

    for cand in candidates:
        if not cand.lower().endswith(".png"):
            continue
        try:
            info = zf.getinfo(cand)
            if info.file_size <= 0 or info.file_size > 262_144:
                continue
            raw = zf.read(info)
            return "data:image/png;base64," + base64.b64encode(raw).decode("ascii")
        except (KeyError, OSError, zipfile.BadZipFile):
            continue
    return ""


def _format_authors(raw_authors: Any) -> str:
    if isinstance(raw_authors, str):
        return raw_authors.strip() or "—"
    if isinstance(raw_authors, dict):
        names = [str(k).strip() for k in raw_authors.keys() if str(k).strip()]
        return ", ".join(names[:2]) if names else "—"
    if isinstance(raw_authors, list):
        names: list[str] = []
        for entry in raw_authors:
            if isinstance(entry, str) and entry.strip():
                names.append(entry.strip())
            elif isinstance(entry, dict) and entry.get("name"):
                names.append(str(entry["name"]).strip())
        return ", ".join(names[:2]) if names else "—"
    return "—"


def _inspect_mod_jar(jar_path: Path) -> dict[str, Any]:
    """Read real CurseForge-style metadata (name, icon, author, version, env) from a mod JAR."""
    stem = jar_path.name
    for suffix in (".jar.disabled", ".jar"):
        if stem.endswith(suffix):
            stem = stem[: -len(suffix)]
            break
    fallback_name = re.sub(r"[_-]+", " ", stem).strip() or jar_path.name
    meta: dict[str, Any] = {
        "filename": jar_path.name,
        "enabled": jar_path.name.endswith(".jar"),
        "size_kb": max(1, jar_path.stat().st_size // 1024),
        "display_name": fallback_name,
        "version": "",
        "author": "—",
        "description": "",
        "environment": "both",  # "client" | "server" | "both"
        "icon_data_url": "",
    }
    try:
        with zipfile.ZipFile(jar_path, "r") as zf:
            names = set(zf.namelist())
            if "fabric.mod.json" in names:
                raw = json.loads(zf.read("fabric.mod.json").decode("utf-8", errors="replace"))
                if isinstance(raw, dict):
                    meta["display_name"] = str(raw.get("name") or fallback_name).strip()
                    meta["version"] = str(raw.get("version") or "").strip()
                    meta["author"] = _format_authors(raw.get("authors"))
                    meta["description"] = " ".join(str(raw.get("description") or "").split())[:180]
                    env = str(raw.get("environment") or "*").lower().strip()
                    meta["environment"] = env if env in ("client", "server") else "both"
                    meta["icon_data_url"] = _extract_jar_icon(zf, raw.get("icon"))
            elif "quilt.mod.json" in names:
                raw = json.loads(zf.read("quilt.mod.json").decode("utf-8", errors="replace"))
                ql = raw.get("quilt_loader", {}) if isinstance(raw, dict) else {}
                md = ql.get("metadata", {}) if isinstance(ql, dict) else {}
                meta["display_name"] = str(md.get("name") or fallback_name).strip()
                meta["version"] = str(ql.get("version") or "").strip()
                meta["author"] = _format_authors(md.get("contributors"))
                meta["description"] = " ".join(str(md.get("description") or "").split())[:180]
                meta["icon_data_url"] = _extract_jar_icon(zf, md.get("icon"))
            else:
                toml_name = next(
                    (c for c in ("META-INF/neoforge.mods.toml", "META-INF/mods.toml") if c in names),
                    None,
                )
                if toml_name:
                    text = zf.read(toml_name).decode("utf-8", errors="replace")
                    m_name = re.search(r'displayName\s*=\s*"([^"]+)"', text)
                    m_ver = re.search(r'version\s*=\s*"([^"]+)"', text)
                    m_auth = re.search(r'authors\s*=\s*"([^"]+)"', text)
                    m_logo = re.search(r'logoFile\s*=\s*"([^"]+)"', text)
                    if m_name:
                        meta["display_name"] = m_name.group(1).strip()
                    if m_ver and "${" not in m_ver.group(1):
                        meta["version"] = m_ver.group(1).strip()
                    if m_auth:
                        meta["author"] = m_auth.group(1).strip()
                    if m_logo:
                        meta["icon_data_url"] = _extract_jar_icon(zf, m_logo.group(1))
    except (zipfile.BadZipFile, json.JSONDecodeError, OSError, KeyError):
        pass
    return meta


def _load_instance_dataclass(raw: dict[str, Any]) -> GameInstance:
    valid_keys = {f.name for f in GameInstance.__dataclass_fields__.values()}
    filtered = {k: v for k, v in raw.items() if k in valid_keys}
    return GameInstance(**filtered)


class InstanceManager:
    """Manages isolated game instances inside the launcher directory."""

    def __init__(self, instances_dir: Path) -> None:
        self.instances_dir = instances_dir
        self.instances_dir.mkdir(parents=True, exist_ok=True)
        self._ensure_default_instance()

    def _instance_meta_path(self, instance_id: str) -> Path:
        return self.instances_dir / instance_id / "instance.json"

    def instance_game_dir(self, instance_id: str) -> Path:
        return self.instances_dir / instance_id

    def _ensure_default_instance(self) -> None:
        if not list(self.instances_dir.glob("*/instance.json")):
            default = GameInstance(
                id="default-vanilla",
                name="Survie Vanilla",
                mc_version="1.21.4",
                loader="vanilla",
                icon="aurora",
                accent="#38bdf8",
            )
            self.save_instance(default)

    def _unique_id(self, name: str) -> str:
        base_id = slugify(name)
        candidate = base_id
        counter = 2
        while self._instance_meta_path(candidate).exists():
            candidate = f"{base_id}-{counter}"
            counter += 1
        return candidate

    def list_instances(self) -> list[dict[str, Any]]:
        """Return all saved instances as enriched dicts."""
        result: list[dict[str, Any]] = []
        for meta_file in sorted(self.instances_dir.glob("*/instance.json")):
            try:
                data = json.loads(meta_file.read_text(encoding="utf-8"))
                inst = _load_instance_dataclass(data)
                d = asdict(inst)
                game_dir = meta_file.parent
                mods_dir = game_dir / "mods"
                rp_dir = game_dir / "resourcepacks"
                sh_dir = game_dir / "shaderpacks"
                d["mods_count"] = len(list(mods_dir.glob("*.jar"))) if mods_dir.exists() else 0
                d["resourcepacks_count"] = len(list(rp_dir.glob("*"))) if rp_dir.exists() else 0
                d["shaders_count"] = len(list(sh_dir.glob("*"))) if sh_dir.exists() else 0
                d["icon_data_url"] = self._load_custom_icon_data_url(game_dir, inst.icon)
                result.append(d)
            except (json.JSONDecodeError, TypeError, OSError):
                continue
        return result

    def _load_custom_icon_data_url(self, game_dir: Path, icon_value: str) -> str:
        """If instance uses a custom uploaded icon file, encode it as a base64 data URI."""
        if not icon_value.startswith("custom:"):
            return ""
        filename = icon_value[len("custom:") :]
        if not is_safe_filename(filename):
            return ""
        path = game_dir / filename
        if not path.exists():
            return ""
        ext = path.suffix.lower().lstrip(".")
        mime = "image/jpeg" if ext in ("jpg", "jpeg") else ("image/webp" if ext == "webp" else "image/png")
        try:
            return f"data:{mime};base64," + base64.b64encode(path.read_bytes()).decode("ascii")
        except OSError:
            return ""

    def set_instance_custom_icon(self, instance_id: str, image_path: Path) -> dict[str, Any]:
        """Copy a local PNG/JPG/WEBP image into an instance as its custom logo."""
        inst = self.get_instance(instance_id)
        if not inst:
            raise ValueError(f"Instance introuvable : {instance_id}")
        if not image_path.exists():
            raise FileNotFoundError(f"Image introuvable : {image_path}")
        ext = image_path.suffix.lower()
        if ext not in (".png", ".jpg", ".jpeg", ".webp"):
            raise ValueError("Format non supporté (utilise PNG, JPG ou WEBP).")
        game_dir = self.instance_game_dir(instance_id)
        for old in game_dir.glob("custom_icon.*"):
            old.unlink(missing_ok=True)
        dest_name = f"custom_icon{ext}"
        shutil.copy2(image_path, game_dir / dest_name)
        inst.icon = f"custom:{dest_name}"
        self.save_instance(inst)
        return asdict(inst)

    def get_instance(self, instance_id: str) -> GameInstance | None:
        """Load a single instance by ID."""
        meta_file = self._instance_meta_path(instance_id)
        if not meta_file.exists():
            return None
        try:
            return _load_instance_dataclass(json.loads(meta_file.read_text(encoding="utf-8")))
        except (json.JSONDecodeError, TypeError, OSError):
            return None

    def save_instance(self, instance: GameInstance) -> GameInstance:
        """Persist instance metadata and ensure standard subdirectories exist."""
        game_dir = self.instance_game_dir(instance.id)
        for sub in ("mods", "resourcepacks", "shaderpacks", "screenshots", "saves"):
            (game_dir / sub).mkdir(parents=True, exist_ok=True)
        meta_path = self._instance_meta_path(instance.id)
        tmp = meta_path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(asdict(instance), indent=2), encoding="utf-8")
        tmp.replace(meta_path)
        return instance

    def create_instance(
        self,
        name: str,
        mc_version: str,
        loader: str = "vanilla",
        icon: str = "aurora",
        ram_mb: int = 0,
        accent: str = "#38bdf8",
        loader_version: str = "",
        modpack_source: str = "",
    ) -> dict[str, Any]:
        """Create a new unique instance, resolving latest Fabric/Quilt loader if requested."""
        candidate = self._unique_id(name)

        resolved_loader_version = loader_version
        if not resolved_loader_version:
            if loader == "fabric":
                resolved_loader_version = get_latest_fabric_loader(mc_version)
            elif loader == "quilt":
                resolved_loader_version = get_latest_quilt_loader(mc_version)

        inst = GameInstance(
            id=candidate,
            name=name.strip() or candidate,
            mc_version=mc_version,
            loader=loader,
            loader_version=resolved_loader_version,
            ram_mb=ram_mb,
            icon=icon,
            accent=accent,
            modpack_source=modpack_source,
        )
        self.save_instance(inst)
        d = asdict(inst)
        d["mods_count"] = 0
        return d

    def update_instance(self, instance_id: str, updates: dict[str, Any]) -> dict[str, Any]:
        """Update editable instance properties (name, ram_mb, accent, icon)."""
        inst = self.get_instance(instance_id)
        if not inst:
            raise ValueError(f"Instance introuvable : {instance_id}")
        for key in ("name", "ram_mb", "accent", "icon"):
            if key in updates:
                setattr(inst, key, updates[key])
        self.save_instance(inst)
        return asdict(inst)

    def duplicate_instance(self, instance_id: str) -> dict[str, Any]:
        """Clone an existing instance including its mods and config."""
        src = self.get_instance(instance_id)
        if not src:
            raise ValueError(f"Instance introuvable : {instance_id}")
        new_name = f"{src.name} (Copie)"
        new_id = self._unique_id(new_name)
        shutil.copytree(self.instance_game_dir(instance_id), self.instance_game_dir(new_id))
        cloned = GameInstance(
            id=new_id,
            name=new_name,
            mc_version=src.mc_version,
            loader=src.loader,
            loader_version=src.loader_version,
            ram_mb=src.ram_mb,
            icon=src.icon,
            accent=src.accent,
            modpack_source=src.modpack_source,
        )
        self.save_instance(cloned)
        return asdict(cloned)

    def add_playtime(self, instance_id: str, elapsed_seconds: int) -> None:
        """Accumulate recorded playtime for an instance."""
        if elapsed_seconds <= 0:
            return
        inst = self.get_instance(instance_id)
        if not inst:
            return
        inst.playtime_seconds += elapsed_seconds
        self.save_instance(inst)

    def upgrade_to_fabric(self, instance_id: str) -> GameInstance:
        """Convert a Vanilla instance to Fabric in-place while keeping all saves and configs."""
        inst = self.get_instance(instance_id)
        if not inst:
            raise ValueError(f"Instance introuvable : {instance_id}")
        if inst.loader == "vanilla":
            inst.loader = "fabric"
            inst.loader_version = get_latest_fabric_loader(inst.mc_version)
            self.save_instance(inst)
        return inst

    def delete_instance(self, instance_id: str) -> bool:
        """Delete an instance directory if more than one instance exists."""
        if len(self.list_instances()) <= 1:
            return False
        target = self.instance_game_dir(instance_id)
        if target.exists():
            shutil.rmtree(target, ignore_errors=True)
            return True
        return False

    def list_installed_mods(self, instance_id: str) -> list[dict[str, Any]]:
        """List .jar and .jar.disabled files inside an instance's mods directory with JAR metadata."""
        mods_dir = self.instance_game_dir(instance_id) / "mods"
        if not mods_dir.exists():
            return []
        mods = []
        for jar in sorted(mods_dir.glob("*.jar*"), key=lambda p: p.name.lower()):
            if not (jar.name.endswith(".jar") or jar.name.endswith(".jar.disabled")):
                continue
            mods.append(_inspect_mod_jar(jar))
        return mods

    def toggle_mod(self, instance_id: str, filename: str) -> bool:
        """Enable or disable a mod by renaming between .jar and .jar.disabled."""
        if not is_safe_filename(filename):
            return False
        mods_dir = self.instance_game_dir(instance_id) / "mods"
        src = mods_dir / filename
        if not src.exists():
            return False
        if filename.endswith(".disabled"):
            dst = mods_dir / filename[: -len(".disabled")]
        else:
            dst = mods_dir / f"{filename}.disabled"
        src.rename(dst)
        return True

    def delete_mod(self, instance_id: str, filename: str) -> bool:
        """Remove a mod file from the instance."""
        if not is_safe_filename(filename):
            return False
        target = self.instance_game_dir(instance_id) / "mods" / filename
        if target.exists():
            target.unlink()
            return True
        return False

    def scan_instance_mods(self, instance_id: str) -> list[dict[str, Any]]:
        """Run heuristic security scan on all mods in an instance."""
        mods_dir = self.instance_game_dir(instance_id) / "mods"
        if not mods_dir.exists():
            return []
        return [scan_mod_jar(jar) for jar in sorted(mods_dir.glob("*.jar"))]

    # --- Worlds (Saves) & Backups ---
    def list_worlds(self, instance_id: str) -> list[dict[str, Any]]:
        """List Minecraft saves in an instance with size and last modified date."""
        saves_dir = self.instance_game_dir(instance_id) / "saves"
        if not saves_dir.exists():
            return []
        worlds: list[dict[str, Any]] = []
        for entry in sorted(saves_dir.iterdir(), key=lambda p: p.stat().st_mtime, reverse=True):
            if not entry.is_dir():
                continue
            total_bytes = sum(f.stat().st_size for f in entry.rglob("*") if f.is_file())
            mtime = entry.stat().st_mtime
            worlds.append(
                {
                    "folder": entry.name,
                    "size_mb": round(total_bytes / (1024 * 1024), 2),
                    "last_modified": datetime.fromtimestamp(mtime).strftime("%d/%m/%Y %H:%M"),
                    "path": str(entry),
                }
            )
        return worlds

    def backup_world(self, instance_id: str, world_folder: str) -> dict[str, Any]:
        """Create a timestamped .zip backup of a world inside instance/backups/."""
        if not is_safe_filename(world_folder):
            raise ValueError("Nom de monde invalide.")
        game_dir = self.instance_game_dir(instance_id)
        world_dir = game_dir / "saves" / world_folder
        if not world_dir.exists() or not world_dir.is_dir():
            raise FileNotFoundError(f"Monde introuvable : {world_folder}")

        backups_dir = game_dir / "backups"
        backups_dir.mkdir(parents=True, exist_ok=True)
        stamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        zip_path = backups_dir / f"{world_folder}_{stamp}.zip"

        with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
            for item in world_dir.rglob("*"):
                if item.is_file():
                    zf.write(item, arcname=str(Path(world_folder) / item.relative_to(world_dir)))

        return {
            "filename": zip_path.name,
            "path": str(zip_path),
            "size_mb": round(zip_path.stat().st_size / (1024 * 1024), 2),
        }

    def delete_world(self, instance_id: str, world_folder: str) -> bool:
        """Delete a world folder safely."""
        if not is_safe_filename(world_folder):
            return False
        world_dir = self.instance_game_dir(instance_id) / "saves" / world_folder
        if world_dir.exists() and world_dir.is_dir():
            shutil.rmtree(world_dir, ignore_errors=True)
            return True
        return False

    def get_world_cheats(self, instance_id: str, world_folder: str) -> dict[str, Any]:
        if not is_safe_filename(world_folder):
            raise ValueError("Nom de monde invalide.")
        world_dir = self.instance_game_dir(instance_id) / "saves" / world_folder
        if not world_dir.exists():
            raise FileNotFoundError(f"Monde introuvable : {world_folder}")
        return read_world_cheats(world_dir)

    def save_world_cheats(self, instance_id: str, world_folder: str, updates: dict[str, Any]) -> dict[str, Any]:
        if not is_safe_filename(world_folder):
            raise ValueError("Nom de monde invalide.")
        world_dir = self.instance_game_dir(instance_id) / "saves" / world_folder
        if not world_dir.exists():
            raise FileNotFoundError(f"Monde introuvable : {world_folder}")
        return write_world_cheats(world_dir, updates)

    # --- Resource Packs, Shader Packs & Data Packs ---
    @staticmethod
    def _pack_folder_name(kind: str) -> str:
        if kind == "shaderpacks":
            return "shaderpacks"
        if kind == "datapacks":
            return "datapacks"
        return "resourcepacks"

    def list_packs(self, instance_id: str, kind: str = "resourcepacks") -> list[dict[str, Any]]:
        """List installed resourcepacks, shaderpacks, or datapacks for an instance."""
        folder_name = self._pack_folder_name(kind)
        packs_dir = self.instance_game_dir(instance_id) / folder_name
        if not packs_dir.exists():
            return []
        items: list[dict[str, Any]] = []
        for entry in sorted(packs_dir.iterdir()):
            if entry.name.startswith("."):
                continue
            size_bytes = (
                entry.stat().st_size
                if entry.is_file()
                else sum(f.stat().st_size for f in entry.rglob("*") if f.is_file())
            )
            items.append(
                {
                    "filename": entry.name,
                    "is_dir": entry.is_dir(),
                    "size_kb": max(1, size_bytes // 1024),
                }
            )
        return items

    def delete_pack(self, instance_id: str, kind: str, filename: str) -> bool:
        """Remove a resource pack, shader pack, or data pack safely."""
        if not is_safe_filename(filename):
            return False
        folder_name = self._pack_folder_name(kind)
        target = self.instance_game_dir(instance_id) / folder_name / filename
        if not target.exists():
            return False
        if target.is_dir():
            shutil.rmtree(target, ignore_errors=True)
        else:
            target.unlink()
        return True

    def get_instance_overview(self, instance_id: str) -> dict[str, Any]:
        """Return CurseForge-style summary counts and disk telemetry for an instance."""
        inst = self.get_instance(instance_id)
        if not inst:
            raise ValueError(f"Instance introuvable : {instance_id}")
        game_dir = self.instance_game_dir(instance_id)
        mods_dir = game_dir / "mods"
        mods_all = (
            [p for p in mods_dir.glob("*.jar*") if p.name.endswith(".jar") or p.name.endswith(".jar.disabled")]
            if mods_dir.exists()
            else []
        )
        mods_enabled = sum(1 for p in mods_all if p.name.endswith(".jar"))
        rp_count = len(self.list_packs(instance_id, "resourcepacks"))
        sh_count = len(self.list_packs(instance_id, "shaderpacks"))
        dp_count = len(self.list_packs(instance_id, "datapacks"))
        saves_dir = game_dir / "saves"
        worlds_count = len([p for p in saves_dir.iterdir() if p.is_dir()]) if saves_dir.exists() else 0
        ss_dir = game_dir / "screenshots"
        ss_count = len(list(ss_dir.glob("*.png"))) if ss_dir.exists() else 0
        total_bytes = sum(f.stat().st_size for f in game_dir.rglob("*") if f.is_file()) if game_dir.exists() else 0
        return {
            "id": inst.id,
            "mods_count": len(mods_all),
            "mods_enabled_count": mods_enabled,
            "datapacks_count": dp_count,
            "resourcepacks_count": rp_count,
            "shaders_count": sh_count,
            "worlds_count": worlds_count,
            "screenshots_count": ss_count,
            "total_content_count": len(mods_all) + dp_count + rp_count + sh_count + worlds_count,
            "disk_mb": round(total_bytes / (1024 * 1024), 1),
        }

    def read_instance_latest_log(self, instance_id: str, max_lines: int = 350) -> dict[str, Any]:
        """Read the tail of an instance's logs/latest.log with sensitive token redaction."""
        log_file = self.instance_game_dir(instance_id) / "logs" / "latest.log"
        if not log_file.exists():
            return {"exists": False, "path": str(log_file), "lines": [], "updated_at": ""}
        try:
            raw = log_file.read_text(encoding="utf-8", errors="replace")
            all_lines = raw.splitlines()
            tail = [redact_sensitive_text(line) for line in all_lines[-max_lines:]]
            updated = datetime.fromtimestamp(log_file.stat().st_mtime).strftime("%d/%m/%Y %H:%M")
            return {
                "exists": True,
                "path": str(log_file),
                "lines": tail,
                "total_lines": len(all_lines),
                "updated_at": updated,
            }
        except OSError:
            return {"exists": False, "path": str(log_file), "lines": [], "updated_at": ""}

    def list_instance_screenshots(self, instance_id: str, limit: int = 60) -> list[dict[str, Any]]:
        """List Minecraft screenshots belonging to a specific instance."""
        inst = self.get_instance(instance_id)
        if not inst:
            return []
        ss_dir = self.instance_game_dir(instance_id) / "screenshots"
        if not ss_dir.exists():
            return []
        items: list[tuple[float, dict[str, Any]]] = []
        for img in ss_dir.glob("*.png"):
            try:
                stat = img.stat()
                items.append(
                    (
                        stat.st_mtime,
                        {
                            "instance_id": inst.id,
                            "instance_name": inst.name,
                            "filename": img.name,
                            "path": str(img),
                            "size_kb": max(1, stat.st_size // 1024),
                            "mtime": stat.st_mtime,
                        },
                    )
                )
            except OSError:
                continue
        items.sort(key=lambda pair: pair[0], reverse=True)
        selected = [entry for _, entry in items[:limit]]
        for entry in selected:
            try:
                raw = Path(entry["path"]).read_bytes()
                entry["data_url"] = "data:image/png;base64," + base64.b64encode(raw).decode("ascii")
            except OSError:
                entry["data_url"] = ""
        return selected

    # --- Quick options.txt Editor ---
    def read_quick_options(self, instance_id: str) -> dict[str, str]:
        """Read common gameplay/video options from an instance's options.txt."""
        defaults = {
            "fov": "0.0",
            "renderDistance": "12",
            "simulationDistance": "8",
            "maxFps": "144",
            "enableVsync": "false",
            "lang": "fr_fr",
            "mouseSensitivity": "0.5",
            "autoJump": "false",
            "rawMouseInput": "true",
        }
        opts_file = self.instance_game_dir(instance_id) / "options.txt"
        if opts_file.exists():
            for line in opts_file.read_text(encoding="utf-8", errors="replace").splitlines():
                if ":" in line:
                    k, v = line.split(":", 1)
                    if k in defaults:
                        defaults[k] = v.strip()
        return defaults

    def write_quick_options(self, instance_id: str, updates: dict[str, str]) -> dict[str, str]:
        """Merge edited quick options into options.txt while keeping all keybinds."""
        allowed = {
            "fov",
            "renderDistance",
            "simulationDistance",
            "maxFps",
            "enableVsync",
            "lang",
            "mouseSensitivity",
            "autoJump",
            "rawMouseInput",
        }
        clean = {k: str(v) for k, v in updates.items() if k in allowed}
        merge_minecraft_options(self.instance_game_dir(instance_id) / "options.txt", clean)
        return self.read_quick_options(instance_id)

    def list_all_screenshots(self, limit: int = 40) -> list[dict[str, Any]]:
        """Scan all instances for Minecraft screenshots and return metadata + data URIs."""
        items: list[tuple[float, dict[str, Any]]] = []
        for inst in self.list_instances():
            ss_dir = self.instance_game_dir(inst["id"]) / "screenshots"
            if not ss_dir.exists():
                continue
            for img in ss_dir.glob("*.png"):
                try:
                    stat = img.stat()
                    items.append(
                        (
                            stat.st_mtime,
                            {
                                "instance_id": inst["id"],
                                "instance_name": inst["name"],
                                "filename": img.name,
                                "path": str(img),
                                "size_kb": max(1, stat.st_size // 1024),
                                "mtime": stat.st_mtime,
                            },
                        )
                    )
                except OSError:
                    continue

        items.sort(key=lambda pair: pair[0], reverse=True)
        selected = [entry for _, entry in items[:limit]]
        for entry in selected:
            try:
                raw = Path(entry["path"]).read_bytes()
                entry["data_url"] = "data:image/png;base64," + base64.b64encode(raw).decode("ascii")
            except OSError:
                entry["data_url"] = ""
        return selected

    def _resolve_screenshot_path(self, file_path: str) -> Path:
        target = Path(file_path).resolve()
        root = self.instances_dir.resolve()
        if root not in target.parents or target.suffix.lower() != ".png":
            raise ValueError("Chemin de capture non autorisé.")
        return target

    def delete_screenshot(self, file_path: str) -> bool:
        """Delete a Minecraft screenshot safely inside instances_dir."""
        target = self._resolve_screenshot_path(file_path)
        if target.exists():
            target.unlink()
            return True
        return False

    def rename_screenshot(self, file_path: str, new_name: str) -> str:
        """Rename a screenshot PNG safely within its screenshots directory."""
        target = self._resolve_screenshot_path(file_path)
        if not target.exists():
            raise FileNotFoundError("Capture introuvable.")
        cleaned = re.sub(r'[<>:"/\\|?*]+', "", new_name.strip())
        if not cleaned:
            raise ValueError("Nom invalide.")
        if not cleaned.lower().endswith(".png"):
            cleaned += ".png"
        dest = target.parent / cleaned
        target.rename(dest)
        return str(dest)

    def copy_screenshot_to_clipboard(self, file_path: str) -> bool:
        """Copy a screenshot PNG directly to the Windows clipboard (ready for Ctrl+V in Discord)."""
        if platform.system().lower() != "windows":
            return False
        target = self._resolve_screenshot_path(file_path)
        if not target.exists():
            return False
        escaped = str(target).replace("'", "''")
        ps = (
            "Add-Type -AssemblyName System.Windows.Forms; "
            "Add-Type -AssemblyName System.Drawing; "
            f"$img = [System.Drawing.Image]::FromFile('{escaped}'); "
            "[System.Windows.Forms.Clipboard]::SetImage($img); "
            "$img.Dispose()"
        )
        subprocess.run(
            ["powershell", "-NoProfile", "-STA", "-Command", ps],
            check=True,
            capture_output=True,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
        return True

    def get_summary_stats(self) -> dict[str, Any]:
        """Compute aggregate statistics across all instances for the Storage & Stats dashboard."""
        instances = self.list_instances()
        total_playtime = sum(int(i.get("playtime_seconds", 0)) for i in instances)
        total_mods = sum(int(i.get("mods_count", 0)) for i in instances)
        total_worlds = 0
        total_screenshots = 0
        total_backups = 0
        for i in instances:
            gdir = self.instance_game_dir(i["id"])
            saves = gdir / "saves"
            if saves.exists():
                total_worlds += sum(1 for p in saves.iterdir() if p.is_dir())
            ss = gdir / "screenshots"
            if ss.exists():
                total_screenshots += len(list(ss.glob("*.png")))
            bkp = gdir / "backups"
            if bkp.exists():
                total_backups += len(list(bkp.glob("*.zip")))

        top_instances = sorted(instances, key=lambda x: x.get("playtime_seconds", 0), reverse=True)[:5]
        return {
            "instances_count": len(instances),
            "total_playtime_seconds": total_playtime,
            "total_mods": total_mods,
            "total_worlds": total_worlds,
            "total_screenshots": total_screenshots,
            "total_backups": total_backups,
            "top_instances": [
                {
                    "id": i["id"],
                    "name": i["name"],
                    "mc_version": i["mc_version"],
                    "loader": i["loader"],
                    "playtime_seconds": i.get("playtime_seconds", 0),
                    "mods_count": i.get("mods_count", 0),
                }
                for i in top_instances
            ],
        }


def get_latest_fabric_loader(mc_version: str) -> str:
    """Query Fabric Meta API for the latest stable loader for a Minecraft version."""
    resp = _SESSION.get(f"{FABRIC_META_URL}/versions/loader/{mc_version}", timeout=12)
    resp.raise_for_status()
    entries = resp.json()
    if not entries:
        raise ValueError(f"Fabric n'est pas disponible pour Minecraft {mc_version}")
    for entry in entries:
        if entry.get("loader", {}).get("stable"):
            return entry["loader"]["version"]
    return entries[0]["loader"]["version"]


def fetch_fabric_profile(mc_version: str, loader_version: str) -> dict[str, Any]:
    """Fetch Fabric's merged version profile JSON."""
    url = f"{FABRIC_META_URL}/versions/loader/{mc_version}/{loader_version}/profile/json"
    resp = _SESSION.get(url, timeout=15)
    resp.raise_for_status()
    return resp.json()


def get_latest_quilt_loader(mc_version: str) -> str:
    """Query Quilt Meta API for the latest loader for a Minecraft version."""
    resp = _SESSION.get(f"{QUILT_META_URL}/versions/loader/{mc_version}", timeout=12)
    resp.raise_for_status()
    entries = resp.json()
    if not entries:
        raise ValueError(f"Quilt n'est pas disponible pour Minecraft {mc_version}")
    for entry in entries:
        ver = entry.get("loader", {}).get("version", "")
        if "beta" not in ver and "alpha" not in ver:
            return ver
    return entries[0]["loader"]["version"]


def fetch_quilt_profile(mc_version: str, loader_version: str) -> dict[str, Any]:
    """Fetch Quilt's merged version profile JSON."""
    url = f"{QUILT_META_URL}/versions/loader/{mc_version}/{loader_version}/profile/json"
    resp = _SESSION.get(url, timeout=15)
    resp.raise_for_status()
    return resp.json()
