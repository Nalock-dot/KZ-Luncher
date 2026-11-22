"""GitHub Releases auto-update checker for KZ-Luncher."""

from __future__ import annotations

from typing import Any

from backend.mojang_api import create_http_session

APP_VERSION = "2.0.0"
DISCORD_INVITE_URL = "https://discord.com/invite/K4ZOKU"

_SESSION = create_http_session(pool_size=2)


def parse_semver(version_str: str) -> tuple[int, ...]:
    """Convert 'v2.1.0' or '2.0.0' into comparable integer tuple."""
    clean = version_str.strip().lstrip("vV").split("-")[0]
    parts: list[int] = []
    for piece in clean.split("."):
        try:
            parts.append(int(piece))
        except ValueError:
            parts.append(0)
    return tuple(parts) or (0,)


def check_github_update(repo_slug: str, current_version: str = APP_VERSION) -> dict[str, Any]:
    """Query GitHub Releases API to check whether a newer KZ-Luncher version is available."""
    slug = repo_slug.strip().strip("/")
    base = {
        "current_version": current_version,
        "latest_version": current_version,
        "update_available": False,
        "release_url": "",
        "notes": "",
    }
    if not slug or "/" not in slug:
        return base

    try:
        resp = _SESSION.get(f"https://api.github.com/repos/{slug}/releases/latest", timeout=8)
        if resp.status_code != 200:
            return base
        data = resp.json()
        latest_tag = str(data.get("tag_name", "")).strip()
        if not latest_tag:
            return base
        is_newer = parse_semver(latest_tag) > parse_semver(current_version)
        base.update(
            {
                "latest_version": latest_tag.lstrip("vV"),
                "update_available": is_newer,
                "release_url": str(data.get("html_url", "")),
                "notes": str(data.get("body", ""))[:400],
            }
        )
        return base
    except Exception:
        return base
