"""Minecraft process builder, natives extractor, quick-join support, and game lifecycle manager."""

from __future__ import annotations

import collections
import ctypes
import ctypes.wintypes
import os
import platform
import shlex
import subprocess
import threading
import time
import zipfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable

from backend.auth import AuthManager
from backend.config import AccountProfile, ConfigManager
from backend.crash_analyzer import analyze_crash
from backend.instances import (
    GameInstance,
    InstanceManager,
    fetch_fabric_profile,
    fetch_quilt_profile,
)
from backend.java_manager import install_temurin_jre, probe_java_executable, select_best_java
from backend.mojang_api import (
    MojangClient,
    ProgressCallback,
    check_rules,
    get_os_arch,
    get_os_name,
    maven_artifact_key,
    maven_name_to_path,
)
from backend.companion import ensure_companion_mod, sync_companion_state
from backend.cosmetics import CosmeticsLocker
from backend.optimizer import compute_optimal_jvm_args, ensure_stream_compatible_config
from backend.profile import UserProfileManager
from backend.server_ping import parse_server_address

LogCallback = Callable[[str], None]
ExitCallback = Callable[[int, dict[str, Any] | None], None]


def merge_version_profiles(base: dict[str, Any], overlay: dict[str, Any]) -> dict[str, Any]:
    """Merge a modloader profile (Fabric/Quilt) onto a Mojang base JSON with artifact deduplication."""
    merged = dict(base)
    merged["id"] = overlay.get("id", base["id"])
    merged["mainClass"] = overlay.get("mainClass", base.get("mainClass"))

    # Keep overlay libraries first and deduplicate by (group, artifact, classifier)
    combined_libs: list[dict[str, Any]] = []
    seen_keys: set[tuple[str, str, str]] = set()

    for lib in list(overlay.get("libraries", [])) + list(base.get("libraries", [])):
        name = lib.get("name", "")
        if name:
            key = maven_artifact_key(name)
            # Do not deduplicate native classifiers against main artifact
            if lib.get("natives"):
                combined_libs.append(lib)
                continue
            if key in seen_keys:
                continue
            seen_keys.add(key)
        combined_libs.append(lib)

    merged["libraries"] = combined_libs

    base_args = dict(base.get("arguments", {}))
    overlay_args = overlay.get("arguments", {})
    if overlay_args:
        merged["arguments"] = {
            "jvm": list(base_args.get("jvm", [])) + list(overlay_args.get("jvm", [])),
            "game": list(base_args.get("game", [])) + list(overlay_args.get("game", [])),
        }
    return merged


def extract_natives(version_data: dict[str, Any], libraries_dir: Path, natives_dir: Path) -> None:
    """Extract OS-specific native DLLs/SOs into the natives directory."""
    natives_dir.mkdir(parents=True, exist_ok=True)
    os_name = get_os_name()
    arch_bits = "64" if get_os_arch() == "x64" else "32"

    for lib in version_data.get("libraries", []):
        if not check_rules(lib.get("rules")):
            continue
        native_key = lib.get("natives", {}).get(os_name)
        if not native_key:
            continue
        native_key = native_key.replace("${arch}", arch_bits)
        classifier = lib.get("downloads", {}).get("classifiers", {}).get(native_key)
        if not classifier:
            continue
        jar_path = libraries_dir / classifier["path"]
        if not jar_path.exists():
            continue
        with zipfile.ZipFile(jar_path, "r") as zf:
            for member in zf.namelist():
                if member.startswith("META-INF/") or member.endswith("/"):
                    continue
                target = natives_dir / Path(member).name
                if target.exists():
                    continue
                with zf.open(member) as src, target.open("wb") as dst:
                    dst.write(src.read())


def build_classpath(version_data: dict[str, Any], base_version_id: str, versions_dir: Path, libraries_dir: Path) -> str:
    """Assemble deduplicated Java classpath from libraries and client JAR."""
    entries: list[str] = []
    seen: set[str] = set()

    for lib in version_data.get("libraries", []):
        if not check_rules(lib.get("rules")):
            continue
        artifact = lib.get("downloads", {}).get("artifact")
        if artifact and artifact.get("path"):
            p = str(libraries_dir / artifact["path"])
        elif "name" in lib:
            p = str(libraries_dir / maven_name_to_path(lib["name"]))
        else:
            continue

        if p not in seen:
            seen.add(p)
            entries.append(p)

    client_jar = str(versions_dir / base_version_id / f"{base_version_id}.jar")
    if client_jar not in seen:
        entries.append(client_jar)

    return os.pathsep.join(entries)


def _supports_quick_play(version_data: dict[str, Any]) -> bool:
    """Detect whether the Minecraft version supports --quickPlayMultiplayer (1.20+)."""
    game_args = version_data.get("arguments", {}).get("game", [])
    for item in game_args:
        if isinstance(item, dict):
            features = item.get("rules", [{}])[0].get("features", {})
            if "is_quick_play_multiplayer" in features:
                return True
    return False


def build_launch_command(
    java_exe: str,
    version_data: dict[str, Any],
    base_version_id: str,
    instance: GameInstance,
    account: AccountProfile,
    config: ConfigManager,
    natives_dir: Path,
    quick_join_server: str = "",
    java_major: int = 21,
) -> list[str]:
    """Build complete Java command-line arguments to launch Minecraft."""
    game_dir = config.root_dir / "instances" / instance.id
    ram_mb = instance.ram_mb if instance.ram_mb > 0 else config.settings.ram_mb
    classpath = build_classpath(version_data, base_version_id, config.versions_dir, config.libraries_dir)

    placeholders = {
        "${auth_player_name}": account.username,
        "${version_name}": version_data["id"],
        "${game_directory}": str(game_dir),
        "${assets_root}": str(config.assets_dir),
        "${assets_index_name}": version_data.get("assetIndex", {}).get("id", base_version_id),
        "${auth_uuid}": account.uuid,
        "${auth_access_token}": account.access_token or "0",
        "${clientid}": "kz-luncher",
        "${auth_xuid}": "0",
        "${user_type}": "msa" if account.account_type == "microsoft" else "legacy",
        "${version_type}": f"KZ-Luncher/{version_data.get('type', 'release')}",
        "${natives_directory}": str(natives_dir),
        "${launcher_name}": "KZ-Luncher",
        "${launcher_version}": "2.0.0",
        "${classpath}": classpath,
    }

    def substitute(token: str) -> str:
        for k, v in placeholders.items():
            token = token.replace(k, v)
        return token

    xms_mb = ram_mb if ram_mb <= 4096 else min(ram_mb, 2048)
    cmd: list[str] = [java_exe, f"-Xmx{ram_mb}M", f"-Xms{xms_mb}M"]
    if config.settings.auto_jvm_tuning:
        cmd.extend(compute_optimal_jvm_args(java_major, ram_mb))
    elif config.settings.jvm_args.strip():
        cmd.extend(arg.strip('"') for arg in shlex.split(config.settings.jvm_args, posix=False))

    arguments = version_data.get("arguments")
    if arguments:
        for item in arguments.get("jvm", []):
            if isinstance(item, str):
                cmd.append(substitute(item))
            elif isinstance(item, dict) and check_rules(item.get("rules")):
                val = item.get("value")
                vals = [val] if isinstance(val, str) else val or []
                cmd.extend(substitute(v) for v in vals)
    else:
        cmd.extend([f"-Djava.library.path={natives_dir}", "-cp", classpath])

    cmd.append(version_data["mainClass"])

    if arguments:
        for item in arguments.get("game", []):
            if isinstance(item, str):
                cmd.append(substitute(item))
            elif isinstance(item, dict) and check_rules(item.get("rules")):
                val = item.get("value")
                vals = [val] if isinstance(val, str) else val or []
                cmd.extend(substitute(v) for v in vals)
    elif "minecraftArguments" in version_data:
        for token in shlex.split(version_data["minecraftArguments"]):
            cmd.append(substitute(token))

    if config.settings.fullscreen:
        cmd.append("--fullscreen")
    else:
        cmd.extend(
            [
                "--width",
                str(config.settings.resolution_width),
                "--height",
                str(config.settings.resolution_height),
            ]
        )

    if quick_join_server.strip():
        host, port = parse_server_address(quick_join_server)
        if _supports_quick_play(version_data):
            cmd.extend(["--quickPlayMultiplayer", f"{host}:{port}"])
        else:
            cmd.extend(["--server", host, "--port", str(port)])

    return cmd


class GameLauncher:
    """Coordinates file verification, Java resolution, playtime tracking, and crash diagnostics."""

    def __init__(
        self,
        config: ConfigManager,
        instances: InstanceManager,
        auth: AuthManager | None = None,
        cosmetics: CosmeticsLocker | None = None,
        profile: UserProfileManager | None = None,
    ) -> None:
        self.config = config
        self.instances = instances
        self.auth = auth or AuthManager(config)
        self.cosmetics = cosmetics
        self.profile = profile
        self.mojang = MojangClient(config.versions_dir, config.libraries_dir, config.assets_dir, config.cache_dir)
        self.active_process: subprocess.Popen[str] | None = None

    def stop_game(self) -> bool:
        """Terminate the active Minecraft process if running."""
        proc = self.active_process
        if not proc or proc.poll() is not None:
            return False
        try:
            proc.terminate()
            return True
        except OSError:
            return False

    def get_game_memory_mb(self) -> int:
        """Return live Working Set RAM (MB) of the running Minecraft process on Windows."""
        proc = self.active_process
        if not proc or proc.poll() is not None or platform.system().lower() != "windows":
            return 0
        try:
            class _ProcessMemoryCounters(ctypes.Structure):
                _fields_ = [
                    ("cb", ctypes.wintypes.DWORD),
                    ("PageFaultCount", ctypes.wintypes.DWORD),
                    ("PeakWorkingSetSize", ctypes.c_size_t),
                    ("WorkingSetSize", ctypes.c_size_t),
                    ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                    ("PagefileUsage", ctypes.c_size_t),
                    ("PeakPagefileUsage", ctypes.c_size_t),
                ]

            PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
            PROCESS_VM_READ = 0x0010
            handle = ctypes.windll.kernel32.OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, False, proc.pid
            )
            if not handle:
                return 0
            try:
                counters = _ProcessMemoryCounters()
                counters.cb = ctypes.sizeof(_ProcessMemoryCounters)
                if ctypes.windll.psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb):
                    return int(counters.WorkingSetSize // (1024 * 1024))
            finally:
                ctypes.windll.kernel32.CloseHandle(handle)
        except Exception:
            return 0
        return 0

    def launch(
        self,
        instance_id: str,
        quick_join_server: str = "",
        progress_cb: ProgressCallback | None = None,
        log_cb: LogCallback | None = None,
        exit_cb: ExitCallback | None = None,
    ) -> None:
        """Prepare files and spawn the Minecraft process in background threads."""
        instance = self.instances.get_instance(instance_id)
        if not instance:
            raise ValueError(f"Instance introuvable : {instance_id}")

        account = self.auth.ensure_valid_account(self.config.get_active_account())
        base_version = self.mojang.get_version_json(instance.mc_version)

        version_data = base_version
        if instance.loader == "fabric" and instance.loader_version:
            if progress_cb:
                progress_cb(f"Chargement du profil Fabric {instance.loader_version}...", 0, 1)
            fabric_json = fetch_fabric_profile(instance.mc_version, instance.loader_version)
            version_data = merge_version_profiles(base_version, fabric_json)
        elif instance.loader == "quilt" and instance.loader_version:
            if progress_cb:
                progress_cb(f"Chargement du profil Quilt {instance.loader_version}...", 0, 1)
            quilt_json = fetch_quilt_profile(instance.mc_version, instance.loader_version)
            version_data = merge_version_profiles(base_version, quilt_json)

        self.mojang.ensure_version_files(
            version_data,
            base_version_id=instance.mc_version,
            progress_cb=progress_cb,
        )

        required_java = base_version.get("javaVersion", {}).get("majorVersion", 17)
        java_exe = select_best_java(required_java, self.config.runtimes_dir, self.config.settings.java_path)
        if not java_exe:
            java_exe = install_temurin_jre(required_java, self.config.runtimes_dir, progress_cb=progress_cb)

        natives_dir = self.config.versions_dir / instance.mc_version / "natives"
        if progress_cb:
            progress_cb("Extraction des librairies natives...", 98, 100)
        extract_natives(version_data, self.config.libraries_dir, natives_dir)

        instance.last_played = datetime.now(timezone.utc).isoformat()
        self.instances.save_instance(instance)

        probed = probe_java_executable(Path(java_exe))
        actual_java_major = probed["major"] if probed else required_java

        cmd = build_launch_command(
            java_exe=java_exe,
            version_data=version_data,
            base_version_id=instance.mc_version,
            instance=instance,
            account=account,
            config=self.config,
            natives_dir=natives_dir,
            quick_join_server=quick_join_server,
            java_major=actual_java_major,
        )

        if progress_cb:
            progress_cb("Lancement de Minecraft...", 100, 100)
        if log_cb:
            extra = f" → serveur {quick_join_server}" if quick_join_server else ""
            log_cb(f"[KZ-Luncher] Lancement de {instance.name} ({instance.mc_version} / {instance.loader}){extra}")
            gc_mode = (
                "ZGC Générationnel"
                if self.config.settings.auto_jvm_tuning and actual_java_major >= 21
                else ("G1GC Basse Latence" if self.config.settings.auto_jvm_tuning else "JVM Personnalisée")
            )
            prio = " + Priorité Haute" if self.config.settings.high_priority else ""
            log_cb(f"[KZ Turbo] Java {actual_java_major} · {gc_mode}{prio}")

        game_dir = self.instances.instance_game_dir(instance.id)
        stream_fixes = ensure_stream_compatible_config(game_dir)
        if log_cb:
            for fix_note in stream_fixes:
                log_cb(f"[KZ Stream-Fix] {fix_note}")
        comp_note = ensure_companion_mod(
            game_dir,
            instance.loader,
            instance.mc_version,
            enabled=self.config.settings.companion_mod,
        )
        if comp_note and log_cb:
            log_cb(f"[KZ Client] {comp_note}")
        if (
            self.config.settings.companion_mod
            and instance.loader in ("fabric", "quilt")
            and self.cosmetics is not None
            and self.profile is not None
        ):
            sync_companion_state(game_dir, self.config, self.cosmetics, self.profile)
        started_monotonic = time.monotonic()
        flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        if self.config.settings.high_priority:
            flags |= getattr(subprocess, "ABOVE_NORMAL_PRIORITY_CLASS", 0)

        proc = subprocess.Popen(
            cmd,
            cwd=str(game_dir),
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            encoding="utf-8",
            errors="replace",
            creationflags=flags,
        )
        self.active_process = proc

        def stream_logs() -> None:
            assert proc.stdout is not None
            recent_logs: collections.deque[str] = collections.deque(maxlen=400)
            for line in proc.stdout:
                cleaned = line.rstrip("\r\n")
                recent_logs.append(cleaned)
                if log_cb:
                    log_cb(cleaned)
            code = proc.wait()
            self.active_process = None
            elapsed = int(time.monotonic() - started_monotonic)
            self.instances.add_playtime(instance.id, elapsed)
            diagnosis = analyze_crash(list(recent_logs), code)
            if log_cb:
                log_cb(f"[KZ-Luncher] Processus terminé (code {code}, durée {elapsed}s)")
            if exit_cb:
                exit_cb(code, diagnosis)

        threading.Thread(target=stream_logs, daemon=True).start()
