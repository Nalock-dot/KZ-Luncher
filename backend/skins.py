"""Local Skin Wardrobe manager and official Mojang Profile Skins API uploader."""

from __future__ import annotations

import base64
import json
import re
import shutil
import struct
import uuid
import zlib
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

import requests

from backend.config import AccountProfile
from backend.mojang_api import create_http_session
from backend.security import is_safe_filename

MOJANG_SKINS_URL = "https://api.minecraftservices.com/minecraft/profile/skins"
MC_HEADS_SKIN_URL = "https://mc-heads.net/skin/{username}"
PNG_MAGIC = b"\x89PNG\r\n\x1a\n"

_SESSION = create_http_session(pool_size=6)


@dataclass
class SkinEntry:
    """Represents a saved skin in the user's local Wardrobe."""

    id: str
    name: str
    filename: str
    variant: str = "classic"  # "classic" (Steve 4px arms) | "slim" (Alex 3px arms)
    source_username: str = ""


def read_png_dimensions(raw: bytes) -> tuple[int, int]:
    """Validate PNG header and extract (width, height) from IHDR."""
    if len(raw) < 24 or raw[:8] != PNG_MAGIC or raw[12:16] != b"IHDR":
        raise ValueError("Le fichier n'est pas une image PNG valide.")
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def validate_minecraft_skin_png(raw: bytes) -> tuple[int, int]:
    """Ensure PNG has standard Minecraft skin dimensions (64x64 or 64x32)."""
    w, h = read_png_dimensions(raw)
    if (w, h) not in ((64, 64), (64, 32), (128, 128)):
        raise ValueError(f"Dimensions invalides ({w}x{h}). Un skin Minecraft doit être en 64×64 ou 64×32 PNG.")
    return w, h


def _slug(text: str) -> str:
    cleaned = re.sub(r"[^a-zA-Z0-9_-]+", "-", text.strip().lower()).strip("-")
    return cleaned[:32] or "skin"


def _build_fallback_steve_png() -> bytes:
    """Generate a clean 64x64 fallback Steve-style skin PNG if completely offline."""
    w, h = 64, 64
    pixels = bytearray(w * h * 4)

    def fill_rect(x0: int, y0: int, rw: int, rh: int, rgba: tuple[int, int, int, int]) -> None:
        r, g, b, a = rgba
        for y in range(y0, y0 + rh):
            for x in range(x0, x0 + rw):
                idx = (y * w + x) * 4
                pixels[idx : idx + 4] = bytes((r, g, b, a))

    skin = (198, 150, 114, 255)
    hair = (59, 41, 28, 255)
    shirt = (0, 168, 168, 255)
    pants = (60, 68, 152, 255)
    shoes = (95, 95, 95, 255)
    white = (255, 255, 255, 255)
    eye = (66, 48, 128, 255)

    # Head (all 6 faces)
    fill_rect(0, 8, 32, 8, skin)
    fill_rect(8, 0, 16, 8, hair)
    fill_rect(8, 8, 8, 2, hair)
    fill_rect(16, 8, 16, 4, hair)
    fill_rect(0, 8, 8, 3, hair)
    # Eyes + mouth on front face (8..15, 8..15)
    fill_rect(9, 12, 1, 1, white)
    fill_rect(10, 12, 1, 1, eye)
    fill_rect(13, 12, 1, 1, eye)
    fill_rect(14, 12, 1, 1, white)
    fill_rect(11, 14, 2, 1, (140, 92, 68, 255))

    # Torso (16..39, 16..31)
    fill_rect(16, 16, 24, 16, shirt)
    # Right Arm (40..55, 16..31) & Left Arm (32..47, 48..63)
    fill_rect(40, 16, 16, 16, skin)
    fill_rect(40, 16, 16, 8, shirt)
    fill_rect(32, 48, 16, 16, skin)
    fill_rect(32, 48, 16, 8, shirt)
    # Right Leg (0..15, 16..31) & Left Leg (16..31, 48..63)
    fill_rect(0, 16, 16, 16, pants)
    fill_rect(0, 29, 16, 3, shoes)
    fill_rect(16, 48, 16, 16, pants)
    fill_rect(16, 61, 16, 3, shoes)

    def chunk(tag: bytes, data: bytes) -> bytes:
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    rows = bytearray()
    for y in range(h):
        rows.append(0)
        rows.extend(pixels[y * w * 4 : (y + 1) * w * 4])
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(rows), 6)) + chunk(b"IEND", b"")


_FALLBACK_STEVE_DATA_URL = "data:image/png;base64," + base64.b64encode(_build_fallback_steve_png()).decode("ascii")


def fetch_player_skin_data_url(username: str, cache_dir: Path | None = None) -> str:
    """Fetch and cache a player's 64x64 skin PNG as a CORS-free base64 data URI for 3D rendering."""
    clean = re.sub(r"[^a-zA-Z0-9_]+", "", (username or "Steve").strip())[:16] or "Steve"
    cache_file = cache_dir / "skins" / f"{clean.lower()}.png" if cache_dir else None
    if cache_file and cache_file.exists():
        try:
            raw = cache_file.read_bytes()
            read_png_dimensions(raw)
            return "data:image/png;base64," + base64.b64encode(raw).decode("ascii")
        except Exception:
            pass

    try:
        resp = _SESSION.get(MC_HEADS_SKIN_URL.format(username=clean), timeout=8)
        if resp.status_code == 200 and resp.content[:8] == PNG_MAGIC:
            if cache_file:
                cache_file.parent.mkdir(parents=True, exist_ok=True)
                cache_file.write_bytes(resp.content)
            return "data:image/png;base64," + base64.b64encode(resp.content).decode("ascii")
    except Exception:
        pass
    return _FALLBACK_STEVE_DATA_URL


class SkinWardrobe:
    """Persists saved local skin PNGs and uploads skins to Mojang for Microsoft accounts."""

    def __init__(self, root_dir: Path) -> None:
        self.skins_dir = root_dir / "skins"
        self.skins_dir.mkdir(parents=True, exist_ok=True)
        self.meta_file = self.skins_dir / "wardrobe.json"
        self.entries: list[SkinEntry] = []
        self.active_skin_id: str = ""
        self.load()

    def load(self) -> None:
        if not self.meta_file.exists():
            self.entries = []
            self.active_skin_id = ""
            return
        try:
            raw = json.loads(self.meta_file.read_text(encoding="utf-8"))
            self.active_skin_id = str(raw.get("active_skin_id", ""))
            self.entries = []
            for item in raw.get("skins", []):
                try:
                    entry = SkinEntry(**item)
                    if (self.skins_dir / entry.filename).exists():
                        self.entries.append(entry)
                except TypeError:
                    continue
        except (json.JSONDecodeError, OSError):
            self.entries = []

    def save(self) -> None:
        payload = {
            "active_skin_id": self.active_skin_id,
            "skins": [asdict(e) for e in self.entries],
        }
        tmp = self.meta_file.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        tmp.replace(self.meta_file)

    def _entry_to_dict(self, entry: SkinEntry) -> dict[str, Any]:
        skin_path = self.skins_dir / entry.filename
        data_url = ""
        if skin_path.exists():
            try:
                data_url = "data:image/png;base64," + base64.b64encode(skin_path.read_bytes()).decode("ascii")
            except OSError:
                data_url = ""
        d = asdict(entry)
        d["data_url"] = data_url
        d["active"] = entry.id == self.active_skin_id
        return d

    def list_skins(self) -> list[dict[str, Any]]:
        return [self._entry_to_dict(e) for e in self.entries]

    def get_active_skin(self) -> dict[str, Any] | None:
        for e in self.entries:
            if e.id == self.active_skin_id:
                return self._entry_to_dict(e)
        return None

    def add_skin_from_bytes(
        self,
        raw_png: bytes,
        name: str,
        variant: str = "classic",
        source_username: str = "",
    ) -> dict[str, Any]:
        """Validate PNG bytes and store a new skin in the Wardrobe."""
        validate_minecraft_skin_png(raw_png)
        clean_variant = "slim" if variant == "slim" else "classic"
        skin_id = f"{_slug(name)}-{uuid.uuid4().hex[:6]}"
        filename = f"{skin_id}.png"
        (self.skins_dir / filename).write_bytes(raw_png)

        entry = SkinEntry(
            id=skin_id,
            name=name.strip() or "Mon Skin",
            filename=filename,
            variant=clean_variant,
            source_username=source_username.strip(),
        )
        self.entries.insert(0, entry)
        self.save()
        return self._entry_to_dict(entry)

    def add_skin_from_file(self, src_path: Path, name: str = "", variant: str = "classic") -> dict[str, Any]:
        if not src_path.exists():
            raise FileNotFoundError(f"Fichier introuvable : {src_path}")
        raw = src_path.read_bytes()
        return self.add_skin_from_bytes(raw, name=name or src_path.stem, variant=variant)

    def import_skin_by_username(self, username: str, variant: str = "classic") -> dict[str, Any]:
        """Download a Minecraft player's skin PNG and save it to the Wardrobe."""
        clean = username.strip()
        if not clean or not re.match(r"^[a-zA-Z0-9_]{1,16}$", clean):
            raise ValueError("Pseudo Minecraft invalide (1 à 16 caractères alphanumériques).")
        resp = _SESSION.get(MC_HEADS_SKIN_URL.format(username=clean), timeout=15)
        resp.raise_for_status()
        return self.add_skin_from_bytes(resp.content, name=clean, variant=variant, source_username=clean)

    def update_skin(self, skin_id: str, name: str | None = None, variant: str | None = None) -> dict[str, Any]:
        for e in self.entries:
            if e.id == skin_id:
                if name is not None and name.strip():
                    e.name = name.strip()[:32]
                if variant in ("classic", "slim"):
                    e.variant = variant
                self.save()
                return self._entry_to_dict(e)
        raise ValueError("Skin introuvable dans la bibliothèque.")

    def delete_skin(self, skin_id: str) -> bool:
        target = next((e for e in self.entries if e.id == skin_id), None)
        if not target:
            return False
        if is_safe_filename(target.filename):
            (self.skins_dir / target.filename).unlink(missing_ok=True)
        self.entries = [e for e in self.entries if e.id != skin_id]
        if self.active_skin_id == skin_id:
            self.active_skin_id = ""
        self.save()
        return True

    def apply_skin(self, skin_id: str, account: AccountProfile) -> dict[str, Any]:
        """Set skin as active locally, and upload to Mojang API if account is Microsoft."""
        entry = next((e for e in self.entries if e.id == skin_id), None)
        if not entry:
            raise ValueError("Skin introuvable.")
        skin_path = self.skins_dir / entry.filename
        if not skin_path.exists():
            raise FileNotFoundError("Fichier PNG du skin introuvable.")

        self.active_skin_id = entry.id
        self.save()

        uploaded_to_mojang = False
        if account.account_type == "microsoft" and account.access_token and account.access_token != "0":
            with skin_path.open("rb") as fh:
                resp = requests.post(
                    MOJANG_SKINS_URL,
                    headers={"Authorization": f"Bearer {account.access_token}"},
                    data={"variant": entry.variant},
                    files={"file": (entry.filename, fh, "image/png")},
                    timeout=20,
                )
            if resp.status_code not in (200, 204):
                raise RuntimeError(f"Erreur API Mojang ({resp.status_code}) : {resp.text[:160]}")
            uploaded_to_mojang = True

        return {
            "skin": self._entry_to_dict(entry),
            "uploaded_to_mojang": uploaded_to_mojang,
            "account_type": account.account_type,
        }
