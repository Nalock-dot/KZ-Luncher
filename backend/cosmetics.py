"""K4ZOKU Cosmetic Locker (Lunar Client-inspired catalog, persistence, and outfit presets)."""

from __future__ import annotations

import json
import re
import uuid
from pathlib import Path
from typing import Any

VALID_SLOTS = ("cape", "wings", "hat", "face", "outfit", "aura")

COSMETIC_CATALOG: list[dict[str, Any]] = [
    # --- CAPES (3D) ---
    {
        "id": "cape_k4zoku_carbon",
        "name": "Cape K4ZOKU Carbon",
        "slot": "cape",
        "mode": "3d",
        "rarity": "signature",
        "desc": "Cape tactique carbone avec emblème K lumineux.",
    },
    {
        "id": "cape_k4zoku_cyber",
        "name": "Cape K4ZOKU Cyber",
        "slot": "cape",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Circuits géométriques et bordure néon.",
    },
    {
        "id": "cape_k4zoku_royal",
        "name": "Cape Royale K4ZOKU",
        "slot": "cape",
        "mode": "3d",
        "rarity": "legendary",
        "desc": "Draperie sombre ornée d'or et d'une couronne.",
    },
    {
        "id": "cape_k4zoku_cozy",
        "name": "Cape Pastel Étoilée",
        "slot": "cape",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Dégradé rose & bleu ciel parsemé d'étoiles.",
    },
    {
        "id": "cape_k4zoku_eclipse",
        "name": "Cape Éclipse",
        "slot": "cape",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Vortex obsidienne aux éclats d'accent.",
    },
    # --- WINGS (3D) ---
    {
        "id": "wings_cyber",
        "name": "Ailes Cyber K4ZOKU",
        "slot": "wings",
        "mode": "3d",
        "rarity": "legendary",
        "desc": "Lames énergétiques animées aux couleurs du thème.",
    },
    {
        "id": "wings_dragon",
        "name": "Ailes Dragon de l'End",
        "slot": "wings",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Ailes de dragon voxel obsidienne aux nervures lumineuses.",
    },
    {
        "id": "wings_angel",
        "name": "Ailes Séraphin",
        "slot": "wings",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Plumes blanches lumineuses et battement doux.",
    },
    {
        "id": "wings_phantom",
        "name": "Ailes Fantôme",
        "slot": "wings",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Ailes sombres effilées inspirées du Phantom.",
    },
    # --- HATS (3D + Skin Fusion) ---
    {
        "id": "hat_crown",
        "name": "Couronne K4ZOKU",
        "slot": "hat",
        "mode": "3d",
        "rarity": "legendary",
        "desc": "Couronne dorée 3D sertie de gemmes.",
    },
    {
        "id": "hat_halo",
        "name": "Halo Céleste",
        "slot": "hat",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Anneau lumineux flottant au-dessus de la tête.",
    },
    {
        "id": "hat_horns",
        "name": "Cornes Oni",
        "slot": "hat",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Paire de cornes voxel stylisées.",
    },
    {
        "id": "hat_cat_ears",
        "name": "Oreilles Néko",
        "slot": "hat",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Oreilles voxel mignonnes teintées à ta couleur.",
    },
    {
        "id": "hat_bandana",
        "name": "Bandeau K4ZOKU 3D",
        "slot": "hat",
        "mode": "3d",
        "rarity": "signature",
        "desc": "Bandeau tactique 3D avec plaque lumineuse et rubans flottants.",
    },
    # --- FACE (3D Separate Accessories) ---
    {
        "id": "face_visor",
        "name": "Visière Cyber K4ZOKU",
        "slot": "face",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Visière holographique 3D posée devant les yeux sans toucher au skin.",
    },
    {
        "id": "face_shades",
        "name": "Lunettes Pixel 3D",
        "slot": "face",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Lunettes noires voxel en relief avec branches latérales.",
    },
    {
        "id": "face_mask",
        "name": "Masque Tactique KZ",
        "slot": "face",
        "mode": "3d",
        "rarity": "signature",
        "desc": "Masque ninja 3D sculpté avec bande lumineuse K4ZOKU.",
    },
    {
        "id": "face_blush",
        "name": "Étoiles Pastel 3D",
        "slot": "face",
        "mode": "3d",
        "rarity": "rare",
        "desc": "Petites étoiles pastel flottantes autour du visage.",
    },
    # --- BACK & STYLE (3D Separate Body Accessories) ---
    {
        "id": "outfit_hoodie_kz",
        "name": "Katana K4ZOKU",
        "slot": "outfit",
        "mode": "3d",
        "rarity": "signature",
        "desc": "Katana voxel 3D porté en diagonale dans le dos avec garde lumineuse.",
    },
    {
        "id": "outfit_jacket_tech",
        "name": "Épaulettes Cyber KZ",
        "slot": "outfit",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Armure d'épaules futuriste 3D avec bandes d'énergie.",
    },
    {
        "id": "outfit_jersey_esport",
        "name": "Écharpe K4ZOKU 3D",
        "slot": "outfit",
        "mode": "3d",
        "rarity": "legendary",
        "desc": "Écharpe 3D enroulée au cou avec pan animé au vent.",
    },
    # --- AURAS (3D) ---
    {
        "id": "aura_ring",
        "name": "Anneau d'Énergie",
        "slot": "aura",
        "mode": "3d",
        "rarity": "epic",
        "desc": "Cercle énergétique rotatif sous les pieds.",
    },
    {
        "id": "aura_sparks",
        "name": "Orbite Voxels",
        "slot": "aura",
        "mode": "3d",
        "rarity": "legendary",
        "desc": "Cubes voxels lumineux qui gravitent autour du skin.",
    },
]

CATALOG_BY_ID: dict[str, dict[str, Any]] = {item["id"]: item for item in COSMETIC_CATALOG}

DEFAULT_PRESETS: list[dict[str, Any]] = [
    {
        "id": "preset-k4zoku-pro",
        "name": "K4ZOKU Pro",
        "color": "#22c55e",
        "equipped": {
            "cape": "cape_k4zoku_carbon",
            "wings": "",
            "hat": "hat_bandana",
            "face": "face_visor",
            "outfit": "outfit_hoodie_kz",
            "aura": "aura_ring",
        },
    },
    {
        "id": "preset-k4zoku-legend",
        "name": "K4ZOKU Légende",
        "color": "#38bdf8",
        "equipped": {
            "cape": "",
            "wings": "wings_cyber",
            "hat": "hat_crown",
            "face": "face_mask",
            "outfit": "outfit_jersey_esport",
            "aura": "aura_sparks",
        },
    },
]


def _sanitize_hex(color: str) -> str:
    clean = str(color or "").strip()
    if re.fullmatch(r"#[0-9a-fA-F]{6}", clean):
        return clean.lower()
    return "#22c55e"


class CosmeticsLocker:
    """Persists equipped K4ZOKU cosmetics, accent tint, and user outfit presets."""

    def __init__(self, root_dir: Path) -> None:
        self.meta_file = root_dir / "cosmetics.json"
        self.equipped: dict[str, str] = {slot: "" for slot in VALID_SLOTS}
        self.color: str = "#22c55e"
        self.presets: list[dict[str, Any]] = [dict(p, equipped=dict(p["equipped"])) for p in DEFAULT_PRESETS]
        self.load()

    def load(self) -> None:
        if not self.meta_file.exists():
            return
        try:
            raw = json.loads(self.meta_file.read_text(encoding="utf-8"))
            eq = raw.get("equipped", {})
            for slot in VALID_SLOTS:
                val = str(eq.get(slot, ""))
                self.equipped[slot] = val if (val in CATALOG_BY_ID and CATALOG_BY_ID[val]["slot"] == slot) else ""
            self.color = _sanitize_hex(raw.get("color", "#22c55e"))
            if isinstance(raw.get("presets"), list):
                self.presets = []
                for p in raw["presets"]:
                    if isinstance(p, dict) and p.get("id") and p.get("name"):
                        p_eq = {
                            s: (str(p.get("equipped", {}).get(s, "")) if str(p.get("equipped", {}).get(s, "")) in CATALOG_BY_ID else "")
                            for s in VALID_SLOTS
                        }
                        self.presets.append(
                            {
                                "id": str(p["id"]),
                                "name": str(p["name"])[:32],
                                "color": _sanitize_hex(p.get("color", "#22c55e")),
                                "equipped": p_eq,
                            }
                        )
        except (json.JSONDecodeError, OSError, TypeError):
            pass

    def save(self) -> None:
        self.meta_file.parent.mkdir(parents=True, exist_ok=True)
        payload = {
            "equipped": self.equipped,
            "color": self.color,
            "presets": self.presets,
        }
        self.meta_file.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")

    def get_state(self) -> dict[str, Any]:
        return {
            "catalog": COSMETIC_CATALOG,
            "equipped": dict(self.equipped),
            "color": self.color,
            "presets": list(self.presets),
        }

    def equip(self, item_id: str) -> dict[str, Any]:
        """Toggle or equip a cosmetic item in its slot."""
        item = CATALOG_BY_ID.get(item_id)
        if not item:
            raise ValueError(f"Cosmétique inconnu : {item_id}")
        slot = item["slot"]
        if self.equipped.get(slot) == item_id:
            self.equipped[slot] = ""
        else:
            self.equipped[slot] = item_id
        self.save()
        return self.get_state()

    def unequip_slot(self, slot: str) -> dict[str, Any]:
        if slot in VALID_SLOTS:
            self.equipped[slot] = ""
            self.save()
        return self.get_state()

    def clear_all(self) -> dict[str, Any]:
        self.equipped = {slot: "" for slot in VALID_SLOTS}
        self.save()
        return self.get_state()

    def set_color(self, hex_color: str) -> dict[str, Any]:
        self.color = _sanitize_hex(hex_color)
        self.save()
        return self.get_state()

    def save_preset(self, name: str) -> dict[str, Any]:
        clean_name = (name or "").strip()[:32] or f"Tenue {len(self.presets) + 1}"
        preset = {
            "id": f"preset-{uuid.uuid4().hex[:8]}",
            "name": clean_name,
            "color": self.color,
            "equipped": dict(self.equipped),
        }
        self.presets.insert(0, preset)
        self.presets = self.presets[:12]
        self.save()
        return self.get_state()

    def apply_preset(self, preset_id: str) -> dict[str, Any]:
        found = next((p for p in self.presets if p["id"] == preset_id), None)
        if not found:
            raise ValueError("Preset introuvable.")
        self.color = _sanitize_hex(found.get("color", "#22c55e"))
        for slot in VALID_SLOTS:
            val = str(found.get("equipped", {}).get(slot, ""))
            self.equipped[slot] = val if val in CATALOG_BY_ID else ""
        self.save()
        return self.get_state()

    def delete_preset(self, preset_id: str) -> dict[str, Any]:
        self.presets = [p for p in self.presets if p["id"] != preset_id]
        self.save()
        return self.get_state()
