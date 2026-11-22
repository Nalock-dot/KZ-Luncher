"""Java runtime detection and Adoptium Temurin auto-installer (Java 8, 17, 21)."""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import time
import zipfile
from pathlib import Path
from typing import Any, Callable

import requests

ADOPTIUM_API = "https://api.adoptium.net/v3/binary/latest/{major}/ga/windows/x64/jre/hotspot/normal/eclipse"


def parse_java_major(version_output: str) -> int | None:
    """Extract major Java version from `java -version` output."""
    match = re.search(r'version "(\d+)(?:\.(\d+))?', version_output)
    if not match:
        return None
    first = int(match.group(1))
    if first == 1 and match.group(2):
        return int(match.group(2))
    return first


def probe_java_executable(java_exe: Path) -> dict[str, Any] | None:
    """Run `java -version` on a candidate executable and return metadata."""
    if not java_exe.exists():
        return None
    try:
        proc = subprocess.run(
            [str(java_exe), "-version"],
            capture_output=True,
            text=True,
            timeout=5,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
        output = (proc.stderr or "") + "\n" + (proc.stdout or "")
        major = parse_java_major(output)
        if major is None:
            return None
        first_line = output.splitlines()[0] if output else ""
        return {"path": str(java_exe), "major": major, "raw": first_line}
    except (OSError, subprocess.SubprocessError):
        return None


def detect_java_installations(runtimes_dir: Path | None = None) -> list[dict[str, Any]]:
    """Scan common Windows locations, PATH, and launcher runtimes for Java."""
    candidates: list[Path] = []

    if runtimes_dir and runtimes_dir.exists():
        for exe in runtimes_dir.rglob("javaw.exe"):
            candidates.append(exe)

    for binary in ("javaw", "java"):
        which_java = shutil.which(binary)
        if which_java:
            candidates.append(Path(which_java))

    for env_var in ("JAVA_HOME", "ProgramFiles", "ProgramFiles(x86)"):
        base = os.environ.get(env_var)
        if not base:
            continue
        base_path = Path(base)
        if env_var == "JAVA_HOME":
            candidates.append(base_path / "bin" / "javaw.exe")
        else:
            for vendor in ("Java", "Eclipse Adoptium", "AdoptOpenJDK", "Zulu", "Microsoft", "BellSoft"):
                vendor_dir = base_path / vendor
                if vendor_dir.exists():
                    for exe in vendor_dir.rglob("javaw.exe"):
                        candidates.append(exe)

    seen: set[str] = set()
    found: list[dict[str, Any]] = []
    for cand in candidates:
        try:
            norm = str(cand.resolve()).lower()
        except OSError:
            continue
        if norm in seen:
            continue
        seen.add(norm)
        info = probe_java_executable(cand)
        if info:
            found.append(info)

    found.sort(key=lambda item: item["major"], reverse=True)
    return found


def select_best_java(required_major: int, runtimes_dir: Path, configured_path: str = "") -> str | None:
    """Pick the best matching Java executable for the required major version.

    For legacy Minecraft versions requiring Java 8, avoid picking Java 17/21 which breaks old clients.
    """
    if configured_path:
        info = probe_java_executable(Path(configured_path))
        if info:
            if required_major <= 8 and info["major"] == 8:
                return info["path"]
            if required_major > 8 and info["major"] >= required_major:
                return info["path"]

    installs = detect_java_installations(runtimes_dir)
    for inst in installs:
        if inst["major"] == required_major:
            return inst["path"]

    if required_major <= 8:
        return None

    for inst in installs:
        if inst["major"] >= required_major:
            return inst["path"]
    return None


def install_temurin_jre(
    major_version: int,
    runtimes_dir: Path,
    progress_cb: Callable[[str, int, int], None] | None = None,
) -> str:
    """Download and extract Eclipse Temurin JRE for Windows x64."""
    target_dir = runtimes_dir / f"temurin-{major_version}"
    existing = list(target_dir.rglob("javaw.exe")) if target_dir.exists() else []
    if existing:
        return str(existing[0])

    url = ADOPTIUM_API.format(major=major_version)
    if progress_cb:
        progress_cb(f"Téléchargement de Java {major_version} (Eclipse Temurin)...", 0, 100)

    resp = requests.get(url, stream=True, timeout=60, allow_redirects=True)
    resp.raise_for_status()
    total_size = int(resp.headers.get("content-length", 0))
    runtimes_dir.mkdir(parents=True, exist_ok=True)
    zip_path = runtimes_dir / f"temurin-{major_version}.zip"
    downloaded = 0
    started_at = time.monotonic()
    last_emit = 0.0

    with zip_path.open("wb") as f:
        for chunk in resp.iter_content(chunk_size=131072):
            if chunk:
                f.write(chunk)
                downloaded += len(chunk)
                now = time.monotonic()
                if progress_cb and total_size > 0 and (now - last_emit >= 0.1 or downloaded >= total_size):
                    last_emit = now
                    pct = min(90, int(downloaded * 90 / total_size))
                    mbps = (downloaded / (1024 * 1024)) / max(0.1, now - started_at)
                    progress_cb(f"Téléchargement Java {major_version} ({pct}% · {mbps:.1f} MB/s)...", pct, 100)

    if progress_cb:
        progress_cb(f"Extraction de Java {major_version}...", 94, 100)

    target_dir.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(zip_path, "r") as zf:
        zf.extractall(target_dir)
    zip_path.unlink(missing_ok=True)

    exes = list(target_dir.rglob("javaw.exe"))
    if not exes:
        raise RuntimeError(f"javaw.exe introuvable après extraction de Java {major_version}")

    if progress_cb:
        progress_cb(f"Java {major_version} installé et prêt", 100, 100)
    return str(exes[0])
