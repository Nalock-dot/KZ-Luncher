"""KZ-Luncher v2.0 — Entry point, CLI shortcut launcher, Discord RPC, and WebView2 bridge."""

from __future__ import annotations

import argparse
import base64
import ctypes
import json
import os
import platform
import sys
import threading
import time
import webbrowser
from dataclasses import asdict
from pathlib import Path
from typing import Any

import webview

from backend.auth import AuthManager
from backend.companion import (
     is_companion_installed,
    queue_live_world_commands,
    read_companion_cosmetics_back,
    sync_companion_state,
)
from backend.config import JVM_PRESETS, ConfigManager, get_system_info
from backend.cosmetics import CosmeticsLocker
from backend.discord_rpc import DiscordRPC, update_presence_async
from backend.instances import InstanceManager
from backend.java_manager import detect_java_installations, install_temurin_jre
from backend.launcher import GameLauncher
from backend.modpacks import export_instance_mrpack, install_modrinth_modpack, install_mrpack_file
from backend.nbt import is_world_locked
from backend.modrinth import (
    check_and_update_mods,
    get_project_details,
    install_fps_boost_pack,
    install_project_to_instance,
    install_specific_version,
    search_projects,
)
from backend.news import (
    fetch_curseforge_blog_news,
    fetch_minecraft_news,
    fetch_patch_note_body,
    fetch_trending_mods_news,
    fetch_youtube_videos,
)
from backend.optimizer import PERFORMANCE_PROFILES, apply_performance_profile
from backend.profile import UserProfileManager
from backend.security import redact_sensitive_text
from backend.server_ping import ping_servers_batch
from backend.shortcuts import create_instance_desktop_shortcut
from backend.skins import SkinWardrobe, fetch_player_skin_data_url
from backend.updater import APP_VERSION, DISCORD_INVITE_URL, check_github_update

if getattr(sys, "frozen", False) and hasattr(sys, "_MEIPASS"):
    APP_DIR = Path(sys._MEIPASS)  # type: ignore[attr-defined]
else:
    APP_DIR = Path(__file__).resolve().parent

FRONTEND_DIR = APP_DIR / "frontend"


class LauncherAPI:
    """Exposed to JavaScript via window.pywebview.api with batched log streaming."""

    def __init__(self, auto_launch_instance: str = "") -> None:
        self.config = ConfigManager()
        self.instances = InstanceManager(self.config.instances_dir)
        self.auth = AuthManager(self.config)
        self.skins = SkinWardrobe(self.config.root_dir)
        self.cosmetics = CosmeticsLocker(self.config.root_dir)
        self.profile = UserProfileManager(self.config.root_dir)
        self.game_launcher = GameLauncher(
            self.config,
            self.instances,
            self.auth,
            cosmetics=self.cosmetics,
            profile=self.profile,
        )
        self.discord = DiscordRPC(self.config.settings.discord_app_id)
        self._window: webview.Window | None = None
        self._launching = False
        self._game_running = False
        self._is_maximized = False
        self._auto_launch_instance = auto_launch_instance

        self._log_lock = threading.Lock()
        self._log_buffer: list[str] = []
        self._log_flusher_running = False

    def attach_window(self, window: webview.Window) -> None:
        self._window = window
        if self.config.settings.discord_rpc and self.config.settings.discord_app_id:
            update_presence_async(self.discord, "Dans le menu", "KZ-Luncher v" + APP_VERSION)

    def _emit(self, event_name: str, payload: Any) -> None:
        if not self._window:
            return
        try:
            encoded = json.dumps(payload)
            self._window.evaluate_js(
                f"window.onBackendEvent && window.onBackendEvent({json.dumps(event_name)}, {encoded});"
            )
        except Exception:
            pass

    def _queue_log(self, line: str) -> None:
        safe_line = redact_sensitive_text(line)
        with self._log_lock:
            self._log_buffer.append(safe_line)
            if not self._log_flusher_running:
                self._log_flusher_running = True
                threading.Thread(target=self._flush_logs_loop, daemon=True).start()

    def _flush_logs_loop(self) -> None:
        while True:
            time.sleep(0.25)
            with self._log_lock:
                if not self._log_buffer:
                    self._log_flusher_running = False
                    return
                batch = self._log_buffer[:]
                self._log_buffer.clear()
            self._emit("logs_batch", {"lines": batch})

    # --- Window controls ---
    def minimize_window(self) -> None:
        if self._window:
            self._window.minimize()

    def toggle_maximize(self) -> dict[str, bool]:
        if not self._window:
            return {"maximized": False}
        if self._is_maximized:
            self._window.restore()
            self._is_maximized = False
        else:
            self._window.maximize()
            self._is_maximized = True
        return {"maximized": self._is_maximized}

    def close_window(self) -> None:
        self.discord.close()
        if self._window:
            self._window.destroy()

    # --- State, Telemetry & Settings ---
    def get_initial_state(self) -> dict[str, Any]:
        return {
            "app_version": APP_VERSION,
            "discord_invite": DISCORD_INVITE_URL,
            "settings": asdict(self.config.settings),
            "accounts": [asdict(a) for a in self.config.accounts],
            "active_account": asdict(self.config.get_active_account()),
            "instances": self.instances.list_instances(),
            "skins": self.skins.list_skins(),
            "active_skin": self.skins.get_active_skin(),
            "cosmetics": self.cosmetics.get_state(),
            "profile": self.profile.get_profile(),
            "system_info": get_system_info(),
            "jvm_presets": JVM_PRESETS,
            "perf_profiles": {
                k: {"label": v["label"], "description": v["description"]}
                for k, v in PERFORMANCE_PROFILES.items()
            },
            "root_dir": str(self.config.root_dir),
            "is_launching": self._launching,
            "is_game_running": self._game_running,
            "auto_launch_instance": self._auto_launch_instance,
        }

    def _sync_companion_all(self) -> None:
        """Push live theme, profile, servers, and cosmetics to all Fabric/Quilt instances."""
        if not self.config.settings.companion_mod:
            return
        for inst in self.instances.instances:
            if inst.loader in ("fabric", "quilt"):
                gdir = self.instances.instance_game_dir(inst.id)
                if gdir.exists():
                    sync_companion_state(gdir, self.config, self.cosmetics, self.profile)

    def update_settings(self, updates: dict[str, Any]) -> dict[str, Any]:
        updated = self.config.update_settings(updates)
        self._sync_companion_all()
        self.discord.set_client_id(updated.discord_app_id)
        if updated.discord_rpc and updated.discord_app_id:
            update_presence_async(self.discord, "Dans le menu", f"KZ-Luncher v{APP_VERSION}")
        else:
            self.discord.clear_presence()
        return asdict(updated)

    def open_folder(self, subpath: str = "") -> None:
        target = self.config.root_dir / subpath if subpath else self.config.root_dir
        target.mkdir(parents=True, exist_ok=True)
        os.startfile(str(target))

    def open_file_location(self, file_path: str) -> None:
        p = Path(file_path)
        target = p.parent if p.is_file() else p
        if target.exists():
            os.startfile(str(target))

    def open_external_url(self, url: str) -> None:
        webbrowser.open(url)

    def open_discord_invite(self) -> None:
        webbrowser.open(DISCORD_INVITE_URL)

    def check_launcher_update(self) -> dict[str, Any]:
        return check_github_update(self.config.settings.github_repo, APP_VERSION)

    def get_storage_info(self) -> dict[str, Any]:
        storage = self.config.get_storage_breakdown()
        storage["stats"] = self.instances.get_summary_stats()
        storage["java_count"] = len(detect_java_installations(self.config.runtimes_dir))
        return storage

    def clear_launcher_cache(self) -> dict[str, Any]:
        self.config.clear_cache()
        return self.get_storage_info()

    def redeem_secret_code(self, code: str) -> dict[str, Any]:
        """Check secret easter-egg code ('MONA') to unlock the Cozy Pastel theme."""
        clean = code.strip().upper()
        if clean == "MONA":
            self.config.update_settings({"cozy_unlocked": True, "theme": "cozy"})
            return {"unlocked": True, "theme": "cozy", "message": "Code MONA validé — Thème secret Cozy Pastel activé !"}
        return {"unlocked": False, "message": "Code secret incorrect."}

    def get_game_stats(self) -> dict[str, Any]:
        return {
            "running": self._game_running,
            "memory_mb": self.game_launcher.get_game_memory_mb() if self._game_running else 0,
        }

    def browse_java_dialog(self) -> str:
        if not self._window:
            return ""
        res = self._window.create_file_dialog(
            webview.OPEN_DIALOG,
            file_types=("Exécutable Java (javaw.exe;java.exe)", "Tous les fichiers (*.*)"),
        )
        if res and len(res) > 0:
            return str(res[0])
        return ""

    # --- News & Featured Servers ---
    def get_news(self) -> list[dict[str, Any]]:
        return fetch_minecraft_news(self.config.cache_dir, limit=8)

    def get_patch_note_body(self, content_path: str) -> str:
        return fetch_patch_note_body(content_path, self.config.cache_dir)

    def get_trending_mods_news(self) -> list[dict[str, Any]]:
        return fetch_trending_mods_news(self.config.cache_dir, limit=8)

    def get_youtube_videos(self) -> list[dict[str, Any]]:
        return fetch_youtube_videos(self.config.cache_dir, limit=6)

    def get_curseforge_news(self) -> list[dict[str, Any]]:
        return fetch_curseforge_blog_news(self.config.cache_dir, limit=6)

    def ping_servers(self) -> list[dict[str, Any]]:
        return ping_servers_batch(self.config.settings.saved_servers)

    def add_server(self, name: str, address: str) -> list[dict[str, Any]]:
        clean_addr = address.strip()
        clean_name = name.strip() or clean_addr
        if not clean_addr:
            raise ValueError("Adresse du serveur invalide.")
        servers = list(self.config.settings.saved_servers)
        if not any(s["address"].lower() == clean_addr.lower() for s in servers):
            servers.append({"name": clean_name, "address": clean_addr})
            self.config.update_settings({"saved_servers": servers})
        return ping_servers_batch(servers)

    def remove_server(self, address: str) -> list[dict[str, Any]]:
        servers = [s for s in self.config.settings.saved_servers if s["address"] != address]
        self.config.update_settings({"saved_servers": servers})
        return ping_servers_batch(servers)

    # --- Versions & Java ---
    def get_mc_versions(self, include_snapshots: bool = False) -> list[dict[str, Any]]:
        return self.game_launcher.mojang.list_versions(include_snapshots=include_snapshots)[:70]

    def detect_java(self) -> list[dict[str, Any]]:
        return detect_java_installations(self.config.runtimes_dir)

    def install_java(self, major: int) -> dict[str, Any]:
        def task() -> None:
            try:
                path = install_temurin_jre(
                    major,
                    self.config.runtimes_dir,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                )
                self.config.update_settings({"java_path": path})
                self._emit("java_installed", {"major": major, "path": path})
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    # --- Instances, Mods, Worlds, Packs, Quick Options & Screenshots ---
    def list_instances(self) -> list[dict[str, Any]]:
        return self.instances.list_instances()

    def create_instance(
        self,
        name: str,
        mc_version: str,
        loader: str = "vanilla",
        icon: str = "aurora",
        accent: str = "#22c55e",
    ) -> dict[str, Any]:
        created = self.instances.create_instance(
            name=name,
            mc_version=mc_version,
            loader=loader,
            icon=icon,
            accent=accent,
        )
        self.config.update_settings({"active_instance_id": created["id"]})
        return created

    def update_instance(self, instance_id: str, updates: dict[str, Any]) -> list[dict[str, Any]]:
        self.instances.update_instance(instance_id, updates)
        return self.instances.list_instances()

    def set_instance_icon_dialog(self, instance_id: str) -> dict[str, Any]:
        if not self._window:
            return {"updated": False}
        res = self._window.create_file_dialog(
            webview.OPEN_DIALOG,
            file_types=("Images (*.png;*.jpg;*.jpeg;*.webp)",),
        )
        if not res or len(res) == 0:
            return {"updated": False}
        self.instances.set_instance_custom_icon(instance_id, Path(res[0]))
        return {"updated": True, "instances": self.instances.list_instances()}

    def duplicate_instance(self, instance_id: str) -> list[dict[str, Any]]:
        cloned = self.instances.duplicate_instance(instance_id)
        self.config.update_settings({"active_instance_id": cloned["id"]})
        return self.instances.list_instances()

    def delete_instance(self, instance_id: str) -> list[dict[str, Any]]:
        self.instances.delete_instance(instance_id)
        instances = self.instances.list_instances()
        if self.config.settings.active_instance_id == instance_id and instances:
            self.config.update_settings({"active_instance_id": instances[0]["id"]})
        return instances

    def select_instance(self, instance_id: str) -> dict[str, Any]:
        self.config.update_settings({"active_instance_id": instance_id})
        return {"active_instance_id": instance_id}

    def create_desktop_shortcut(self, instance_id: str) -> dict[str, str]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")
        lnk = create_instance_desktop_shortcut(
            instance_id=inst.id,
            instance_name=inst.name,
            app_dir=APP_DIR,
            icon_path=FRONTEND_DIR / "assets" / "icon.ico",
        )
        return {"path": str(lnk), "name": lnk.name}

    def list_instance_mods(self, instance_id: str) -> list[dict[str, Any]]:
        return self.instances.list_installed_mods(instance_id)

    def toggle_mod(self, instance_id: str, filename: str) -> list[dict[str, Any]]:
        self.instances.toggle_mod(instance_id, filename)
        return self.instances.list_installed_mods(instance_id)

    def delete_mod(self, instance_id: str, filename: str) -> list[dict[str, Any]]:
        self.instances.delete_mod(instance_id, filename)
        return self.instances.list_installed_mods(instance_id)

    def scan_instance_mods(self, instance_id: str) -> list[dict[str, Any]]:
        return self.instances.scan_instance_mods(instance_id)

    def update_instance_mods(self, instance_id: str) -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")

        def task() -> None:
            try:
                res = check_and_update_mods(
                    instance_dir=self.instances.instance_game_dir(instance_id),
                    mc_version=inst.mc_version,
                    loader=inst.loader,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                )
                self._emit(
                    "mods_updated",
                    {
                        "instance_id": instance_id,
                        "updated": res["updated"],
                        "up_to_date": res["up_to_date"],
                        "unmatched": res["unmatched"],
                        "instances": self.instances.list_instances(),
                    },
                )
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    # --- Worlds & Packs & Quick Options ---
    def list_worlds(self, instance_id: str) -> list[dict[str, Any]]:
        return self.instances.list_worlds(instance_id)

    def backup_world(self, instance_id: str, world_folder: str) -> dict[str, Any]:
        return self.instances.backup_world(instance_id, world_folder)

    def delete_world(self, instance_id: str, world_folder: str) -> list[dict[str, Any]]:
        self.instances.delete_world(instance_id, world_folder)
        return self.instances.list_worlds(instance_id)

    def get_world_cheats(self, instance_id: str, world_folder: str) -> dict[str, Any]:
        data = self.instances.get_world_cheats(instance_id, world_folder)
        gdir = self.instances.instance_game_dir(instance_id)
        data["companion_live"] = bool(is_companion_installed(gdir) and data.get("world_locked"))
        return data

    def save_world_cheats(self, instance_id: str, world_folder: str, updates: dict[str, Any]) -> dict[str, Any]:
        gdir = self.instances.instance_game_dir(instance_id)
        world_dir = gdir / "saves" / world_folder
        if world_dir.exists() and is_world_locked(world_dir) and is_companion_installed(gdir):
            queued = queue_live_world_commands(gdir, updates)
            cur = self.instances.get_world_cheats(instance_id, world_folder)
            cur["companion_live"] = True
            cur["queued_live"] = True
            cur["queued_actions"] = queued
            return cur
        res = self.instances.save_world_cheats(instance_id, world_folder, updates)
        res["companion_live"] = False
        return res

    def list_packs(self, instance_id: str, kind: str = "resourcepacks") -> list[dict[str, Any]]:
        return self.instances.list_packs(instance_id, kind)

    def delete_pack(self, instance_id: str, kind: str, filename: str) -> list[dict[str, Any]]:
        self.instances.delete_pack(instance_id, kind, filename)
        return self.instances.list_packs(instance_id, kind)

    def get_quick_options(self, instance_id: str) -> dict[str, str]:
        return self.instances.read_quick_options(instance_id)

    def save_quick_options(self, instance_id: str, updates: dict[str, str]) -> dict[str, str]:
        return self.instances.write_quick_options(instance_id, updates)

    def get_instance_overview(self, instance_id: str) -> dict[str, Any]:
        return self.instances.get_instance_overview(instance_id)

    def read_instance_latest_log(self, instance_id: str) -> dict[str, Any]:
        return self.instances.read_instance_latest_log(instance_id)

    def list_instance_screenshots(self, instance_id: str) -> list[dict[str, Any]]:
        return self.instances.list_instance_screenshots(instance_id, limit=60)

    def list_screenshots(self) -> list[dict[str, Any]]:
        return self.instances.list_all_screenshots(limit=60)

    def delete_screenshot(self, file_path: str) -> list[dict[str, Any]]:
        self.instances.delete_screenshot(file_path)
        return self.instances.list_all_screenshots(limit=60)

    def rename_screenshot(self, file_path: str, new_name: str) -> list[dict[str, Any]]:
        self.instances.rename_screenshot(file_path, new_name)
        return self.instances.list_all_screenshots(limit=60)

    def copy_screenshot_clipboard(self, file_path: str) -> dict[str, bool]:
        ok = self.instances.copy_screenshot_to_clipboard(file_path)
        return {"copied": ok}

    # --- Skin Wardrobe ---
    def list_skins(self) -> list[dict[str, Any]]:
        return self.skins.list_skins()

    def get_player_skin_data_url(self, username: str) -> str:
        return fetch_player_skin_data_url(username, self.config.cache_dir)

    def import_skin_dialog(self, name: str = "", variant: str = "classic") -> dict[str, Any]:
        if not self._window:
            return {"imported": False}
        res = self._window.create_file_dialog(
            webview.OPEN_DIALOG,
            file_types=("Skin Minecraft PNG (*.png)",),
        )
        if not res or len(res) == 0:
            return {"imported": False}
        entry = self.skins.add_skin_from_file(Path(res[0]), name=name, variant=variant)
        return {"imported": True, "skin": entry, "skins": self.skins.list_skins()}

    def import_skin_username(self, username: str, variant: str = "classic") -> dict[str, Any]:
        entry = self.skins.import_skin_by_username(username, variant=variant)
        return {"skin": entry, "skins": self.skins.list_skins()}

    def update_skin(self, skin_id: str, name: str = "", variant: str = "") -> list[dict[str, Any]]:
        self.skins.update_skin(skin_id, name=name or None, variant=variant or None)
        return self.skins.list_skins()

    def delete_skin(self, skin_id: str) -> dict[str, Any]:
        self.skins.delete_skin(skin_id)
        return {"skins": self.skins.list_skins(), "active_skin": self.skins.get_active_skin()}

    def apply_skin(self, skin_id: str) -> dict[str, Any]:
        account = self.auth.ensure_valid_account(self.config.get_active_account())
        res = self.skins.apply_skin(skin_id, account)
        res["skins"] = self.skins.list_skins()
        return res

    def save_composited_skin(
        self,
        data_url: str,
        name: str = "Skin K4ZOKU",
        variant: str = "classic",
        apply_now: bool = True,
    ) -> dict[str, Any]:
        if not data_url.startswith("data:image/png;base64,"):
            raise ValueError("Format PNG base64 invalide.")
        raw = base64.b64decode(data_url.split(",", 1)[1])
        entry = self.skins.add_skin_from_bytes(raw, name=name, variant=variant)
        uploaded = False
        if apply_now:
            account = self.auth.ensure_valid_account(self.config.get_active_account())
            applied = self.skins.apply_skin(entry["id"], account)
            uploaded = bool(applied.get("uploaded_to_mojang"))
        return {
            "skin": entry,
            "skins": self.skins.list_skins(),
            "uploaded_to_mojang": uploaded,
        }

    # --- K4ZOKU Cosmetic Locker ---
    def get_cosmetics(self) -> dict[str, Any]:
        return self.cosmetics.get_state()

    def equip_cosmetic(self, item_id: str) -> dict[str, Any]:
        res = self.cosmetics.equip(item_id)
        self._sync_companion_all()
        return res

    def unequip_cosmetic_slot(self, slot: str) -> dict[str, Any]:
        res = self.cosmetics.unequip_slot(slot)
        self._sync_companion_all()
        return res

    def clear_cosmetics(self) -> dict[str, Any]:
        res = self.cosmetics.clear_all()
        self._sync_companion_all()
        return res

    def set_cosmetics_color(self, hex_color: str) -> dict[str, Any]:
        res = self.cosmetics.set_color(hex_color)
        self._sync_companion_all()
        return res

    def save_cosmetics_preset(self, name: str) -> dict[str, Any]:
        return self.cosmetics.save_preset(name)

    def apply_cosmetics_preset(self, preset_id: str) -> dict[str, Any]:
        res = self.cosmetics.apply_preset(preset_id)
        self._sync_companion_all()
        return res

    def delete_cosmetics_preset(self, preset_id: str) -> dict[str, Any]:
        return self.cosmetics.delete_preset(preset_id)

    # --- Local Discord-style User Profile ---
    def get_user_profile(self) -> dict[str, Any]:
        return self.profile.get_profile()

    def update_user_profile(self, updates: dict[str, Any]) -> dict[str, Any]:
        res = self.profile.update_profile(updates)
        self._sync_companion_all()
        return res

    def pick_profile_image_dialog(self, kind: str) -> dict[str, Any]:
        if not self._window:
            return {"updated": False}
        res = self._window.create_file_dialog(
            webview.OPEN_DIALOG,
            file_types=("Images (*.png;*.jpg;*.jpeg;*.webp;*.gif)",),
        )
        if not res or len(res) == 0:
            return {"updated": False}
        prof = self.profile.set_image_from_file(kind, Path(res[0]))
        return {"updated": True, "profile": prof}

    def clear_profile_image(self, kind: str) -> dict[str, Any]:
        return self.profile.clear_image(kind)

    # --- Modrinth, Turbo Optimizer & Modpacks ---
    def search_modrinth(
        self,
        query: str,
        project_type: str = "mod",
        mc_version: str = "",
        loader: str = "",
        category: str = "",
        sort_by: str = "",
    ) -> list[dict[str, Any]]:
        return search_projects(
            query=query,
            project_type=project_type,
            mc_version=mc_version,
            loader=loader,
            category=category,
            sort_by=sort_by,
        )

    def install_modrinth_project(self, project_id: str, instance_id: str, project_type: str = "mod") -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")
        game_dir = self.instances.instance_game_dir(instance_id)
        return install_project_to_instance(
            project_id=project_id,
            instance_dir=game_dir,
            mc_version=inst.mc_version,
            loader=inst.loader,
            project_type=project_type,
            resolve_deps=True,
        )

    def get_modrinth_project_details(
        self, project_id: str, mc_version: str = "", loader: str = "", project_type: str = "mod"
    ) -> dict[str, Any]:
        return get_project_details(project_id, mc_version=mc_version, loader=loader, project_type=project_type)

    def install_modrinth_version(
        self, version_id: str, instance_id: str, project_type: str = "mod"
    ) -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")
        return install_specific_version(
            version_id=version_id,
            instance_dir=self.instances.instance_game_dir(instance_id),
            mc_version=inst.mc_version,
            loader=inst.loader,
            project_type=project_type,
        )

    def get_installed_mod_identifiers(self, instance_id: str) -> list[str]:
        gdir = self.instances.instance_game_dir(instance_id)
        ids: set[str] = set()
        for sub in ("mods", "resourcepacks", "shaderpacks"):
            d = gdir / sub
            if not d.exists():
                continue
            for p in d.iterdir():
                name = p.name.lower()
                if name.endswith(".disabled") or name.startswith("."):
                    continue
                ids.add(name)
                ids.add(p.stem.lower())
        return sorted(ids)

    def verify_instance_files(self, instance_id: str) -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")

        def task() -> None:
            try:
                base = self.game_launcher.mojang.get_version_json(inst.mc_version)
                self.game_launcher.mojang.ensure_version_files(
                    base,
                    base_version_id=inst.mc_version,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                )
                self._emit("verify_done", {"instance_id": inst.id, "instance_name": inst.name, "ok": True})
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    def import_dropped_files(self, paths: list[str], instance_id: str = "") -> dict[str, Any]:
        return {"imported": [], "warnings": [], "errors": [], "instance_id": instance_id}

    def install_fps_boost(self, instance_id: str) -> dict[str, Any]:
        return self.optimize_instance(instance_id, profile="balanced", install_mods=True)

    def optimize_instance(
        self,
        instance_id: str,
        profile: str = "balanced",
        install_mods: bool = True,
    ) -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst:
            raise ValueError("Instance introuvable")

        def task() -> None:
            try:
                current = self.instances.get_instance(instance_id)
                assert current is not None
                upgraded = False
                if install_mods and current.loader == "vanilla":
                    self._emit(
                        "progress",
                        {"message": f"Conversion vers Fabric ({current.mc_version})...", "current": 1, "total": 14},
                    )
                    current = self.instances.upgrade_to_fabric(instance_id)
                    upgraded = True

                installed_mods: list[str] = []
                skipped_mods: list[str] = []
                if install_mods and current.loader != "vanilla":
                    res = install_fps_boost_pack(
                        instance_dir=self.instances.instance_game_dir(instance_id),
                        mc_version=current.mc_version,
                        loader=current.loader,
                        progress_cb=lambda msg, cur, tot: self._emit(
                            "progress", {"message": msg, "current": cur, "total": tot + 1}
                        ),
                    )
                    installed_mods = res["installed"]
                    skipped_mods = res["skipped"]

                self._emit(
                    "progress",
                    {"message": "Optimisation options.txt, Sodium & compteur FPS...", "current": 98, "total": 100},
                )
                prof_res = apply_performance_profile(self.instances.instance_game_dir(instance_id), profile)
                self.config.update_settings({"auto_jvm_tuning": True})

                self._emit(
                    "fps_boost_done",
                    {
                        "instance_id": instance_id,
                        "upgraded_to_fabric": upgraded,
                        "profile": prof_res["label"],
                        "installed": installed_mods,
                        "skipped": skipped_mods,
                        "instances": self.instances.list_instances(),
                        "settings": asdict(self.config.settings),
                    },
                )
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    def install_modpack_from_modrinth(self, project_id: str, title: str) -> dict[str, Any]:
        def task() -> None:
            try:
                created = install_modrinth_modpack(
                    project_id=project_id,
                    title=title,
                    instances=self.instances,
                    cache_dir=self.config.cache_dir,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                )
                self.config.update_settings({"active_instance_id": created["id"]})
                self._emit(
                    "modpack_installed",
                    {"instance": created, "instances": self.instances.list_instances()},
                )
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    def import_mrpack_dialog(self) -> dict[str, Any]:
        if not self._window:
            return {"started": False}
        res = self._window.create_file_dialog(
            webview.OPEN_DIALOG,
            file_types=("Modpack Modrinth (*.mrpack)", "Tous les fichiers (*.*)"),
        )
        if not res or len(res) == 0:
            return {"started": False}
        mrpack_path = Path(res[0])

        def task() -> None:
            try:
                created = install_mrpack_file(
                    mrpack_path=mrpack_path,
                    instances=self.instances,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                )
                self.config.update_settings({"active_instance_id": created["id"]})
                self._emit(
                    "modpack_installed",
                    {"instance": created, "instances": self.instances.list_instances()},
                )
            except Exception as exc:
                self._emit("error", {"message": str(exc)})

        threading.Thread(target=task, daemon=True).start()
        return {"started": True}

    def export_instance_mrpack_dialog(self, instance_id: str) -> dict[str, Any]:
        inst = self.instances.get_instance(instance_id)
        if not inst or not self._window:
            return {"exported": False}
        res = self._window.create_file_dialog(
            webview.SAVE_DIALOG,
            save_filename=f"{inst.id}.mrpack",
            file_types=("Modpack Modrinth (*.mrpack)",),
        )
        if not res:
            return {"exported": False}
        dest = Path(res[0] if isinstance(res, (list, tuple)) else res)
        if dest.suffix.lower() != ".mrpack":
            dest = dest.with_suffix(".mrpack")
        out = export_instance_mrpack(inst, self.instances.instance_game_dir(instance_id), dest)
        out["exported"] = True
        return out

    # --- Accounts ---
    def add_offline_account(self, username: str) -> dict[str, Any]:
        acc = self.auth.add_offline_account(username)
        return {
            "active_account": asdict(acc),
            "accounts": [asdict(a) for a in self.config.accounts],
        }

    def select_account(self, account_id: str) -> dict[str, Any]:
        self.config.update_settings({"active_account_id": account_id})
        return {"active_account": asdict(self.config.get_active_account())}

    def remove_account(self, account_id: str) -> dict[str, Any]:
        self.auth.remove_account(account_id)
        return {
            "active_account": asdict(self.config.get_active_account()),
            "accounts": [asdict(a) for a in self.config.accounts],
        }

    def start_microsoft_login(self) -> dict[str, Any]:
        client_id = self.config.settings.azure_client_id
        flow = self.auth.start_microsoft_device_flow(client_id)

        def poll() -> None:
            try:
                acc = self.auth.complete_microsoft_device_flow(
                    client_id=client_id,
                    device_code=flow["device_code"],
                    interval=flow.get("interval", 5),
                )
                self._emit(
                    "ms_login_success",
                    {
                        "active_account": asdict(acc),
                        "accounts": [asdict(a) for a in self.config.accounts],
                    },
                )
            except Exception as exc:
                self._emit("ms_login_error", {"message": str(exc)})

        threading.Thread(target=poll, daemon=True).start()
        return {
            "user_code": flow["user_code"],
            "verification_uri": flow["verification_uri"],
        }

    # --- Launch & Stop ---
    def launch_game(self, instance_id: str, quick_join_server: str = "") -> dict[str, Any]:
        if self._launching or self._game_running:
            return {"started": False, "message": "Minecraft est déjà en cours de lancement ou ouvert."}
        self._launching = True
        inst = self.instances.get_instance(instance_id)

        def run() -> None:
            try:
                self.game_launcher.launch(
                    instance_id=instance_id,
                    quick_join_server=quick_join_server,
                    progress_cb=lambda msg, cur, tot: self._emit(
                        "progress", {"message": msg, "current": cur, "total": tot}
                    ),
                    log_cb=self._queue_log,
                    exit_cb=self._on_game_exit,
                )
                self._launching = False
                self._game_running = True
                self._emit(
                    "game_started",
                    {"instance_id": instance_id, "server": quick_join_server},
                )
                if inst and self.config.settings.discord_rpc and self.config.settings.discord_app_id:
                    srv_label = f" · {quick_join_server}" if quick_join_server else ""
                    update_presence_async(
                        self.discord,
                        f"Joue : {inst.name}",
                        f"MC {inst.mc_version} ({inst.loader}){srv_label}",
                        with_timer=True,
                    )
                if self.config.settings.minimize_on_launch and self._window:
                    self._window.minimize()
            except Exception as exc:
                self._launching = False
                self._game_running = False
                self._emit("launch_error", {"message": str(exc)})

        threading.Thread(target=run, daemon=True).start()
        return {"started": True}

    def stop_game(self) -> dict[str, bool]:
        stopped = self.game_launcher.stop_game()
        return {"stopped": stopped}

    def _on_game_exit(self, code: int, diagnosis: dict[str, Any] | None) -> None:
        self._launching = False
        self._game_running = False
        for inst in self.instances.instances:
            if inst.loader in ("fabric", "quilt"):
                read_companion_cosmetics_back(self.instances.instance_game_dir(inst.id), self.cosmetics)
        if self.config.settings.discord_rpc and self.config.settings.discord_app_id:
            update_presence_async(self.discord, "Dans le menu", f"KZ-Luncher v{APP_VERSION}")
        self._emit(
            "game_exited",
            {
                "code": code,
                "diagnosis": diagnosis,
                "instances": self.instances.list_instances(),
                "cosmetics": self.cosmetics.get_state(),
            },
        )


def _set_windows_app_id() -> None:
    """Set explicit AppUserModelID so Windows Taskbar uses KZ-Luncher's icon instead of Python's."""
    if platform.system().lower() != "windows":
        return
    try:
        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("kz.luncher.desktop.2")
    except Exception:
        pass


def _apply_windows_taskbar_icon(icon_path: Path) -> None:
    """Apply icon.ico via Win32 WM_SETICON to the KZ-Luncher window handle."""
    if platform.system().lower() != "windows" or not icon_path.exists():
        return
    try:
        user32 = ctypes.windll.user32
        hwnd = None
        for _ in range(25):
            hwnd = user32.FindWindowW(None, "KZ-Luncher")
            if hwnd:
                break
            time.sleep(0.1)
        if not hwnd:
            return
        IMAGE_ICON = 1
        LR_LOADFROMFILE = 0x0010
        WM_SETICON = 0x0080
        hicon_big = user32.LoadImageW(None, str(icon_path), IMAGE_ICON, 48, 48, LR_LOADFROMFILE)
        hicon_small = user32.LoadImageW(None, str(icon_path), IMAGE_ICON, 16, 16, LR_LOADFROMFILE)
        if hicon_big:
            user32.SendMessageW(hwnd, WM_SETICON, 1, hicon_big)
        if hicon_small:
            user32.SendMessageW(hwnd, WM_SETICON, 0, hicon_small)
    except Exception:
        pass


def main() -> None:
    parser = argparse.ArgumentParser(description="KZ-Luncher")
    parser.add_argument("--launch", default="", help="Instance ID to launch automatically on startup")
    args, _ = parser.parse_known_args()

    _set_windows_app_id()

    api = LauncherAPI(auto_launch_instance=args.launch)
    window = webview.create_window(
        title="KZ-Luncher",
        url=str(FRONTEND_DIR / "index.html"),
        js_api=api,
        width=1260,
        height=780,
        min_size=(1020, 650),
        frameless=not api.config.settings.native_window_frame,
        easy_drag=False,
        background_color="#0c0d10",
    )
    api.attach_window(window)
    icon_path = FRONTEND_DIR / "assets" / "icon.ico"
    webview.start(
        func=lambda: _apply_windows_taskbar_icon(icon_path),
        debug=False,
        icon=str(icon_path) if icon_path.exists() else None,
    )


if __name__ == "__main__":
    main()
