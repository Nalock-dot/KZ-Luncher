"""Local Discord-style user profile manager (custom avatar/banner images, status, tag, bio)."""

from __future__ import annotations

import base64
import json
import shutil
from pathlib import Path
from typing import Any

ALLOWED_IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp", ".gif"}
MAX_IMAGE_BYTES = 8 * 1024 * 1024  # 8 MB
VALID_STATUSES = ("online", "idle", "dnd", "offline")


def _mime_for_ext(ext: str) -> str:
    clean = ext.lower().lstrip(".")
    if clean in ("jpg", "jpeg"):
        return "image/jpeg"
    if clean == "webp":
        return "image/webp"
    if clean == "gif":
        return "image/gif"
    return "image/png"


class UserProfileManager:
    """Stores a local Discord-style profile card with imported avatar & banner images."""

    def __init__(self, root_dir: Path) -> None:
        self.profile_dir = root_dir / "profile"
        self.profile_dir.mkdir(parents=True, exist_ok=True)
        self.meta_file = self.profile_dir / "profile.json"
        self.data: dict[str, str] = {
            "display_name": "",
            "status": "online",
            "custom_status": "/K4ZOKU",
            "guild_tag": "K4ZK",
            "bio": "",
            "banner_color": "#2b3144",
            "avatar_file": "",
            "banner_file": "",
        }
        self.load()

    def load(self) -> None:
        if not self.meta_file.exists():
            return
        try:
            raw = json.loads(self.meta_file.read_text(encoding="utf-8"))
            if not isinstance(raw, dict):
                return
            for k in self.data:
                if k in raw and isinstance(raw[k], str):
                    self.data[k] = raw[k]
            if self.data["status"] not in VALID_STATUSES:
                self.data["status"] = "online"
        except (json.JSONDecodeError, OSError):
            pass

    def save(self) -> None:
        self.profile_dir.mkdir(parents=True, exist_ok=True)
        self.meta_file.write_text(json.dumps(self.data, indent=2, ensure_ascii=False), encoding="utf-8")

    def _read_image_data_url(self, filename: str) -> str:
        if not filename:
            return ""
        target = self.profile_dir / Path(filename).name
        if not target.exists() or not target.is_file():
            return ""
        try:
            raw = target.read_bytes()
            mime = _mime_for_ext(target.suffix)
            return f"data:{mime};base64," + base64.b64encode(raw).decode("ascii")
        except OSError:
            return ""

    def get_profile(self) -> dict[str, Any]:
        out = dict(self.data)
        out["avatar_data_url"] = self._read_image_data_url(self.data.get("avatar_file", ""))
        out["banner_data_url"] = self._read_image_data_url(self.data.get("banner_file", ""))
        return out

    def update_profile(self, updates: dict[str, Any]) -> dict[str, Any]:
        if "display_name" in updates:
            self.data["display_name"] = str(updates["display_name"] or "").strip()[:32]
        if "custom_status" in updates:
            self.data["custom_status"] = str(updates["custom_status"] or "").strip()[:48]
        if "guild_tag" in updates:
            self.data["guild_tag"] = str(updates["guild_tag"] or "").strip()[:8]
        if "bio" in updates:
            self.data["bio"] = str(updates["bio"] or "").strip()[:140]
        if "banner_color" in updates:
            col = str(updates["banner_color"] or "").strip()
            if col.startswith("#") and len(col) == 7:
                self.data["banner_color"] = col.lower()
        if "status" in updates and updates["status"] in VALID_STATUSES:
            self.data["status"] = str(updates["status"])
        self.save()
        return self.get_profile()

    def set_image_from_file(self, kind: str, source_path: Path) -> dict[str, Any]:
        if kind not in ("avatar", "banner"):
            raise ValueError("Type d'image invalide.")
        if not source_path.exists() or not source_path.is_file():
            raise FileNotFoundError(f"Fichier introuvable : {source_path}")
        ext = source_path.suffix.lower()
        if ext not in ALLOWED_IMAGE_EXTS:
            raise ValueError("Format non supporté (PNG, JPG, WEBP ou GIF uniquement).")
        if source_path.stat().st_size > MAX_IMAGE_BYTES:
            raise ValueError("Image trop lourde (max 8 MB).")

        # Remove old file if any
        key = f"{kind}_file"
        old_name = self.data.get(key, "")
        if old_name:
            old_path = self.profile_dir / Path(old_name).name
            if old_path.exists():
                old_path.unlink(missing_ok=True)

        dest_name = f"{kind}{ext}"
        dest_path = self.profile_dir / dest_name
        shutil.copy2(source_path, dest_path)
        self.data[key] = dest_name
        self.save()
        return self.get_profile()

    def clear_image(self, kind: str) -> dict[str, Any]:
        if kind not in ("avatar", "banner"):
            raise ValueError("Type d'image invalide.")
        key = f"{kind}_file"
        old_name = self.data.get(key, "")
        if old_name:
            old_path = self.profile_dir / Path(old_name).name
            if old_path.exists():
                old_path.unlink(missing_ok=True)
        self.data[key] = ""
        self.save()
        return self.get_profile()
