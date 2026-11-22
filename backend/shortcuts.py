"""Windows desktop shortcut (.lnk) generator for launching specific instances directly."""

from __future__ import annotations

import os
import platform
import re
import subprocess
import sys
from pathlib import Path


def _safe_shortcut_name(name: str) -> str:
    cleaned = re.sub(r'[<>:"/\\|?*]+', "", name).strip()
    return cleaned[:48] or "Instance"


def create_instance_desktop_shortcut(
    instance_id: str,
    instance_name: str,
    app_dir: Path,
    icon_path: Path | None = None,
) -> Path:
    """Create a Windows Desktop .lnk shortcut that launches KZ-Luncher directly into an instance."""
    if platform.system().lower() != "windows":
        raise RuntimeError("Les raccourcis Bureau .lnk sont uniquement disponibles sur Windows.")

    desktop = Path(os.environ.get("USERPROFILE", Path.home())) / "Desktop"
    desktop.mkdir(parents=True, exist_ok=True)
    lnk_name = f"KZ - {_safe_shortcut_name(instance_name)}.lnk"
    lnk_path = desktop / lnk_name

    # If packaged as PyInstaller .exe, target sys.executable directly; otherwise use pythonw.exe + main.py
    if getattr(sys, "frozen", False):
        target = sys.executable
        args = f'--launch "{instance_id}"'
    else:
        py_dir = Path(sys.executable).parent
        pythonw = py_dir / "pythonw.exe"
        target = str(pythonw if pythonw.exists() else sys.executable)
        main_py = app_dir / "main.py"
        args = f'"{main_py}" --launch "{instance_id}"'

    ps_escape = lambda s: s.replace("'", "''")
    icon_line = f"$s.IconLocation = '{ps_escape(str(icon_path))},0';" if icon_path and icon_path.exists() else ""

    script = (
        "$ws = New-Object -ComObject WScript.Shell; "
        f"$s = $ws.CreateShortcut('{ps_escape(str(lnk_path))}'); "
        f"$s.TargetPath = '{ps_escape(target)}'; "
        f"$s.Arguments = '{ps_escape(args)}'; "
        f"$s.WorkingDirectory = '{ps_escape(str(app_dir))}'; "
        f"{icon_line} "
        "$s.Save()"
    )
    subprocess.run(
        ["powershell", "-NoProfile", "-NonInteractive", "-Command", script],
        check=True,
        capture_output=True,
        text=True,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    )
    return lnk_path
