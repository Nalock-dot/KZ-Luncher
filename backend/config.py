"""Configuration, directory management, and Windows hardware telemetry for Aurora Launcher."""

from __future__ import annotations

import ctypes
import json
import os
import platform
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Any

from backend.security import protect_secret, unprotect_secret

DEFAULT_ROOT = Path(os.environ.get("APPDATA", Path.home())) / ".kz-luncher"
DEFAULT_AZURE_CLIENT_ID = "9737e4ec-8701-4e43-a106-f8601b39abd9"

DEFAULT_SERVERS: list[dict[str, str]] = [
    {"name": "Hypixel", "address": "mc.hypixel.net"},
    {"name": "CubeCraft", "address": "play.cubecraft.net"},
]

JVM_PRESETS: dict[str, str] = {
    "g1gc": (
        "-XX:+UnlockExperimentalVMOptions -XX:+UseG1GC "
        "-XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 "
        "-XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M"
    ),
    "aikar": (
        "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 "
        "-XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC -XX:+AlwaysPreTouch "
        "-XX:G1NewSizePercent=30 -XX:G1MaxNewSizePercent=40 -XX:G1HeapRegionSize=8M "
        "-XX:G1ReservePercent=20 -XX:InitiatingHeapOccupancyPercent=15"
    ),
    "zgc": "-XX:+UseZGC -XX:+ZGenerational",
}


class _MemoryStatusEx(ctypes.Structure):
    _fields_ = [
        ("dwLength", ctypes.c_ulong),
        ("dwMemoryLoad", ctypes.c_ulong),
        ("ullTotalPhys", ctypes.c_ulonglong),
        ("ullAvailPhys", ctypes.c_ulonglong),
        ("ullTotalPageFile", ctypes.c_ulonglong),
        ("ullAvailPageFile", ctypes.c_ulonglong),
        ("ullTotalVirtual", ctypes.c_ulonglong),
        ("ullAvailVirtual", ctypes.c_ulonglong),
        ("ullAvailExtendedVirtual", ctypes.c_ulonglong),
    ]


def get_system_info() -> dict[str, Any]:
    """Detect real system RAM and CPU cores with zero external dependencies."""
    total_mb = 8192
    avail_mb = 4096
    if platform.system().lower() == "windows":
        try:
            stat = _MemoryStatusEx()
            stat.dwLength = ctypes.sizeof(_MemoryStatusEx)
            if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(stat)):
                total_mb = int(stat.ullTotalPhys // (1024 * 1024))
                avail_mb = int(stat.ullAvailPhys // (1024 * 1024))
        except Exception:
            pass

    max_alloc_mb = max(2048, min(32768, ((total_mb - 2048) // 512) * 512))
    recommended_mb = min(max_alloc_mb, 4096 if total_mb < 14000 else 6144)
    return {
        "total_ram_mb": total_mb,
        "avail_ram_mb": avail_mb,
        "max_alloc_mb": max_alloc_mb,
        "recommended_ram_mb": recommended_mb,
        "cpu_cores": os.cpu_count() or 4,
        "os": f"{platform.system()} {platform.release()}",
    }


@dataclass
class LauncherSettings:
    """User-configurable launcher settings."""

    ram_mb: int = 4096
    java_path: str = ""
    jvm_args: str = JVM_PRESETS["g1gc"]
    resolution_width: int = 1280
    resolution_height: int = 720
    fullscreen: bool = False
    theme: str = "aurora"  # aurora | crimson | emerald | nebula | frost | cozy
    cozy_unlocked: bool = False
    performance_mode: bool = False
    companion_mod: bool = True
    auto_jvm_tuning: bool = True
    high_priority: bool = False
    native_window_frame: bool = False
    discord_rpc: bool = True
    discord_app_id: str = ""
    language: str = "fr"  # fr | en
    github_repo: str = "Nalock-dot/KZ-Luncher"
    minimize_on_launch: bool = False
    close_on_launch: bool = False
    azure_client_id: str = DEFAULT_AZURE_CLIENT_ID
    active_instance_id: str = "default-vanilla"
    active_account_id: str = "offline-player"
    saved_servers: list[dict[str, str]] = field(default_factory=lambda: [dict(s) for s in DEFAULT_SERVERS])


@dataclass
class AccountProfile:
    """Represents a Minecraft user account (Microsoft or local/offline)."""

    id: str
    username: str
    uuid: str
    account_type: str = "offline"  # "microsoft" | "offline"
    access_token: str = "0"
    refresh_token: str = ""
    expires_at: float = 0.0


@dataclass
class ConfigManager:
    """Persists and manages launcher directories, settings, and accounts."""

    root_dir: Path = field(default_factory=lambda: DEFAULT_ROOT)
    settings: LauncherSettings = field(default_factory=LauncherSettings)
    accounts: list[AccountProfile] = field(default_factory=list)

    def __post_init__(self) -> None:
        self.root_dir = Path(self.root_dir)
        self.ensure_directories()
        self.load()

    @property
    def versions_dir(self) -> Path:
        return self.root_dir / "versions"

    @property
    def libraries_dir(self) -> Path:
        return self.root_dir / "libraries"

    @property
    def assets_dir(self) -> Path:
        return self.root_dir / "assets"

    @property
    def runtimes_dir(self) -> Path:
        return self.root_dir / "runtimes"

    @property
    def instances_dir(self) -> Path:
        return self.root_dir / "instances"

    @property
    def cache_dir(self) -> Path:
        return self.root_dir / "cache"

    @property
    def config_file(self) -> Path:
        return self.root_dir / "config.json"

    def ensure_directories(self) -> None:
        """Create all required launcher subdirectories."""
        for directory in (
            self.root_dir,
            self.versions_dir,
            self.libraries_dir,
            self.assets_dir,
            self.assets_dir / "indexes",
            self.assets_dir / "objects",
            self.runtimes_dir,
            self.instances_dir,
            self.cache_dir,
        ):
            directory.mkdir(parents=True, exist_ok=True)

    def load(self) -> None:
        """Load settings and accounts from disk, creating defaults if absent."""
        if not self.config_file.exists():
            self.accounts = [
                AccountProfile(
                    id="offline-player",
                    username="Steve",
                    uuid="8667ba71b85a4004af54457a9734eed7",
                    account_type="offline",
                )
            ]
            self.save()
            return

        try:
            raw: dict[str, Any] = json.loads(self.config_file.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            return

        raw_settings = raw.get("settings", {})
        valid_keys = {f.name for f in LauncherSettings.__dataclass_fields__.values()}
        filtered = {k: v for k, v in raw_settings.items() if k in valid_keys}
        self.settings = LauncherSettings(**filtered)
        if not self.settings.azure_client_id.strip():
            self.settings.azure_client_id = DEFAULT_AZURE_CLIENT_ID

        legacy_addrs = {"play.mccisland.net", "eu.minemen.club", "play.wynncraft.com", "2b2t.org"}
        if any(s.get("address") in legacy_addrs for s in self.settings.saved_servers):
            self.settings.saved_servers = [s for s in self.settings.saved_servers if s.get("address") not in legacy_addrs]
            if not self.settings.saved_servers:
                self.settings.saved_servers = [dict(s) for s in DEFAULT_SERVERS]

        self.accounts = []
        for acc in raw.get("accounts", []):
            try:
                profile = AccountProfile(**acc)
                profile.access_token = unprotect_secret(profile.access_token)
                profile.refresh_token = unprotect_secret(profile.refresh_token)
                self.accounts.append(profile)
            except TypeError:
                continue

        if not self.accounts:
            self.accounts.append(
                AccountProfile(
                    id="offline-player",
                    username="Steve",
                    uuid="8667ba71b85a4004af54457a9734eed7",
                    account_type="offline",
                )
            )

    def save(self) -> None:
        """Persist settings and accounts to disk atomically (with DPAPI-encrypted tokens)."""
        serialized_accounts = []
        for acc in self.accounts:
            d = asdict(acc)
            d["access_token"] = protect_secret(d.get("access_token", ""))
            d["refresh_token"] = protect_secret(d.get("refresh_token", ""))
            serialized_accounts.append(d)

        payload = {
            "settings": asdict(self.settings),
            "accounts": serialized_accounts,
        }
        tmp = self.config_file.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        tmp.replace(self.config_file)

    def get_active_account(self) -> AccountProfile:
        """Return the currently selected account, falling back to the first account."""
        for acc in self.accounts:
            if acc.id == self.settings.active_account_id:
                return acc
        return self.accounts[0]

    def update_settings(self, updates: dict[str, Any]) -> LauncherSettings:
        """Apply partial setting updates and persist."""
        for key, value in updates.items():
            if hasattr(self.settings, key):
                setattr(self.settings, key, value)
        self.save()
        return self.settings

    def get_storage_breakdown(self) -> dict[str, Any]:
        """Calculate real disk usage (MB) and file count per KZ-Luncher subsystem directory."""
        def dir_stats(p: Path) -> tuple[int, int]:
            if not p.exists():
                return 0, 0
            total_b = 0
            count = 0
            for item in p.rglob("*"):
                try:
                    if item.is_file():
                        total_b += item.stat().st_size
                        count += 1
                except OSError:
                    continue
            return total_b, count

        raw = {
            "instances": dir_stats(self.instances_dir),
            "versions": dir_stats(self.versions_dir),
            "libraries": dir_stats(self.libraries_dir),
            "assets": dir_stats(self.assets_dir),
            "runtimes": dir_stats(self.runtimes_dir),
            "skins": dir_stats(self.root_dir / "skins"),
            "cache": dir_stats(self.cache_dir),
        }
        total_bytes = sum(v[0] for v in raw.values())
        total_files = sum(v[1] for v in raw.values())
        return {
            "root_dir": str(self.root_dir),
            "total_mb": round(total_bytes / (1024 * 1024), 2),
            "total_files": total_files,
            "sections": {k: round(v[0] / (1024 * 1024), 2) for k, v in raw.items()},
            "file_counts": {k: v[1] for k, v in raw.items()},
        }

    def clear_cache(self) -> dict[str, Any]:
        """Clear cached manifests, news, skin cache, and downloaded .mrpack temp files."""
        import shutil
        if self.cache_dir.exists():
            shutil.rmtree(self.cache_dir, ignore_errors=True)
        self.cache_dir.mkdir(parents=True, exist_ok=True)
        return self.get_storage_breakdown()
