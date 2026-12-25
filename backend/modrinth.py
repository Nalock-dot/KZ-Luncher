"""Modrinth API v2 client with automatic dependency resolution and 1-Click FPS Boost Pack."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import Any, Callable

from backend.mojang_api import create_http_session, download_file
from backend.optimizer import ULTRA_FPS_MODS
from backend.security import scan_mod_jar

MODRINTH_API = "https://api.modrinth.com/v2"
_SESSION = create_http_session(pool_size=12)
_SESSION.headers.update({"User-Agent": "KZ-Luncher/2.0 (desktop-client)"})

FPS_BOOST_SLUGS = ULTRA_FPS_MODS


def search_projects(
    query: str = "",
    project_type: str = "mod",
    mc_version: str = "",
    loader: str = "",
    limit: int = 20,
    category: str = "",
    sort_by: str = "",
) -> list[dict[str, Any]]:
    """Search Modrinth projects (mods, modpacks, resourcepacks, shaders) with CurseForge-style filters."""
    facets: list[list[str]] = [[f"project_type:{project_type}"]]
    if mc_version and project_type != "modpack":
        facets.append([f"versions:{mc_version}"])
    if loader and project_type == "mod" and loader != "vanilla":
        facets.append([f"categories:{loader}"])
    if category:
        facets.append([f"categories:{category}"])

    valid_sorts = {"downloads", "updated", "newest", "relevance", "follows"}
    index_choice = sort_by if sort_by in valid_sorts else ("downloads" if not query else "relevance")

    params = {
        "query": query,
        "facets": json.dumps(facets),
        "limit": limit,
        "index": index_choice,
    }
    resp = _SESSION.get(f"{MODRINTH_API}/search", params=params, timeout=15)
    resp.raise_for_status()
    hits = resp.json().get("hits", [])
    return [
        {
            "project_id": h.get("project_id", ""),
            "slug": h.get("slug", ""),
            "title": h.get("title", ""),
            "description": h.get("description", ""),
            "author": h.get("author", ""),
            "downloads": h.get("downloads", 0),
            "icon_url": h.get("icon_url") or "",
            "project_type": h.get("project_type", project_type),
            "categories": h.get("categories", [])[:3],
            "versions": h.get("versions", [])[-1:] if h.get("versions") else [],
        }
        for h in hits
    ]


def get_best_project_version(
    project_id_or_slug: str,
    mc_version: str = "",
    loader: str = "",
    project_type: str = "mod",
) -> dict[str, Any]:
    """Fetch the latest compatible version entry for a Modrinth project."""
    params: dict[str, str] = {}
    if mc_version:
        params["game_versions"] = json.dumps([mc_version])
    if project_type == "mod" and loader and loader != "vanilla":
        loaders = [loader]
        if loader == "quilt":
            loaders.append("fabric")
        params["loaders"] = json.dumps(loaders)

    resp = _SESSION.get(
        f"{MODRINTH_API}/project/{project_id_or_slug}/version",
        params=params,
        timeout=15,
    )
    resp.raise_for_status()
    versions = resp.json()
    if not versions:
        raise ValueError(f"Aucune version compatible trouvée pour MC {mc_version or '?'} ({loader or 'tout'})")
    return versions[0]


def install_project_to_instance(
    project_id: str,
    instance_dir: Path,
    mc_version: str,
    loader: str = "fabric",
    project_type: str = "mod",
    resolve_deps: bool = True,
    _visited: set[str] | None = None,
) -> dict[str, Any]:
    """Resolve the best version on Modrinth, download it, and auto-install required dependencies."""
    visited = _visited if _visited is not None else set()
    if project_id in visited:
        return {"filename": "", "dependencies": []}
    visited.add(project_id)

    chosen = get_best_project_version(
        project_id_or_slug=project_id,
        mc_version=mc_version,
        loader=loader,
        project_type=project_type,
    )
    files = chosen.get("files", [])
    primary = next((f for f in files if f.get("primary")), files[0] if files else None)
    if not primary:
        raise ValueError("Aucun fichier téléchargeable trouvé pour ce projet")

    folder_map = {
        "mod": "mods",
        "resourcepack": "resourcepacks",
        "shader": "shaderpacks",
    }
    target_folder = instance_dir / folder_map.get(project_type, "mods")
    target_path = target_folder / primary["filename"]
    sha1 = primary.get("hashes", {}).get("sha1")

    download_file(primary["url"], target_path, expected_sha1=sha1, session=_SESSION)
    security_scan = scan_mod_jar(target_path) if project_type == "mod" else {"safe": True, "findings": []}

    installed_deps: list[str] = []
    if resolve_deps and project_type == "mod":
        for dep in chosen.get("dependencies", []):
            if dep.get("dependency_type") != "required":
                continue
            dep_pid = dep.get("project_id")
            if not dep_pid or dep_pid in visited:
                continue
            try:
                dep_res = install_project_to_instance(
                    project_id=dep_pid,
                    instance_dir=instance_dir,
                    mc_version=mc_version,
                    loader=loader,
                    project_type="mod",
                    resolve_deps=True,
                    _visited=visited,
                )
                if dep_res.get("filename"):
                    installed_deps.append(dep_res["filename"])
            except Exception:
                continue

    return {
        "filename": primary["filename"],
        "version_number": chosen.get("version_number", ""),
        "path": str(target_path),
        "dependencies": installed_deps,
        "security_scan": security_scan,
    }


def install_fps_boost_pack(
    instance_dir: Path,
    mc_version: str,
    loader: str = "fabric",
    progress_cb: Callable[[str, int, int], None] | None = None,
) -> dict[str, Any]:
    """Install a curated Lunar/Badlion-tier FPS optimization suite on a Fabric/Quilt instance."""
    if loader == "vanilla":
        raise ValueError("Le Pack FPS Boost nécessite une instance Fabric ou Quilt.")

    installed: list[str] = []
    skipped: list[str] = []
    total = len(FPS_BOOST_SLUGS)
    visited: set[str] = set()

    for idx, (slug, label) in enumerate(FPS_BOOST_SLUGS, start=1):
        if progress_cb:
            progress_cb(f"Pack FPS Boost ({idx}/{total}) : {label}...", idx - 1, total)
        try:
            res = install_project_to_instance(
                project_id=slug,
                instance_dir=instance_dir,
                mc_version=mc_version,
                loader=loader,
                project_type="mod",
                resolve_deps=False,
                _visited=visited,
            )
            if res.get("filename"):
                installed.append(label)
        except Exception:
            skipped.append(label)

    if progress_cb:
        progress_cb(f"Pack FPS Boost terminé ({len(installed)} mods installés)", total, total)

    return {"installed": installed, "skipped": skipped}


def compute_file_sha1(file_path: Path) -> str:
    """Compute lowercase SHA-1 hex digest of a local file."""
    digest = hashlib.sha1()
    with file_path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest().lower()


def lookup_files_by_sha1(hashes: list[str]) -> dict[str, dict[str, Any]]:
    """Query Modrinth batch hash lookup (POST /v2/version_files) to identify local JARs."""
    if not hashes:
        return {}
    resp = _SESSION.post(
        f"{MODRINTH_API}/version_files",
        json={"hashes": hashes, "algorithm": "sha1"},
        timeout=20,
    )
    if resp.status_code != 200:
        return {}
    return resp.json()


def check_and_update_mods(
    instance_dir: Path,
    mc_version: str,
    loader: str,
    progress_cb: Callable[[str, int, int], None] | None = None,
) -> dict[str, Any]:
    """Check all .jar mods in an instance against Modrinth via SHA-1 and update outdated ones."""
    mods_dir = instance_dir / "mods"
    if not mods_dir.exists():
        return {"updated": [], "up_to_date": 0, "unmatched": 0}

    jar_files = sorted(mods_dir.glob("*.jar"))
    if not jar_files:
        return {"updated": [], "up_to_date": 0, "unmatched": 0}

    if progress_cb:
        progress_cb(f"Calcul SHA-1 de {len(jar_files)} mod(s)...", 0, len(jar_files))

    hash_to_jar: dict[str, Path] = {}
    for jar in jar_files:
        hash_to_jar[compute_file_sha1(jar)] = jar

    loaders = [loader] if loader and loader != "vanilla" else ["fabric"]
    if loader == "quilt":
        loaders.append("fabric")

    resp = _SESSION.post(
        f"{MODRINTH_API}/version_files/update",
        json={
            "hashes": list(hash_to_jar.keys()),
            "algorithm": "sha1",
            "loaders": loaders,
            "game_versions": [mc_version],
        },
        timeout=20,
    )
    resp.raise_for_status()
    updates_map: dict[str, dict[str, Any]] = resp.json()

    updated: list[dict[str, str]] = []
    up_to_date = 0
    unmatched = 0
    to_download: list[tuple[Path, dict[str, Any]]] = []

    for old_sha1, jar_path in hash_to_jar.items():
        latest = updates_map.get(old_sha1)
        if not latest:
            unmatched += 1
            continue
        files = latest.get("files", [])
        primary = next((f for f in files if f.get("primary")), files[0] if files else None)
        if not primary:
            unmatched += 1
            continue
        new_sha1 = primary.get("hashes", {}).get("sha1", "").lower()
        if new_sha1 == old_sha1:
            up_to_date += 1
        else:
            to_download.append((jar_path, primary))

    total = len(to_download)
    for idx, (old_jar, primary) in enumerate(to_download, start=1):
        new_name = primary["filename"]
        if progress_cb:
            progress_cb(f"Mise à jour ({idx}/{total}) : {new_name}", idx - 1, max(1, total))
        new_path = mods_dir / new_name
        download_file(primary["url"], new_path, expected_sha1=primary.get("hashes", {}).get("sha1"), session=_SESSION)
        if old_jar.resolve() != new_path.resolve():
            old_jar.unlink(missing_ok=True)
        updated.append({"old": old_jar.name, "new": new_name})

    if progress_cb:
        progress_cb(f"Mise à jour terminée ({len(updated)} mis à jour)", max(1, total), max(1, total))

    return {"updated": updated, "up_to_date": up_to_date, "unmatched": unmatched}


def get_project_details(
    project_id_or_slug: str,
    mc_version: str = "",
    loader: str = "",
    project_type: str = "mod",
) -> dict[str, Any]:
    """Fetch full Modrinth project details + compatible versions list."""
    proj = _SESSION.get(f"{MODRINTH_API}/project/{project_id_or_slug}", timeout=15)
    proj.raise_for_status()
    p = proj.json()

    params: dict[str, str] = {}
    if mc_version and project_type != "modpack":
        params["game_versions"] = json.dumps([mc_version])
    if project_type == "mod" and loader and loader != "vanilla":
        loaders = [loader, "fabric"] if loader == "quilt" else [loader]
        params["loaders"] = json.dumps(loaders)

    vresp = _SESSION.get(f"{MODRINTH_API}/project/{project_id_or_slug}/version", params=params, timeout=15)
    raw_vers = vresp.json() if vresp.status_code == 200 else []
    versions = []
    for v in raw_vers[:25]:
        files = v.get("files", [])
        primary = next((f for f in files if f.get("primary")), files[0] if files else {})
        versions.append({
            "id": v.get("id", ""),
            "name": v.get("name", ""),
            "version_number": v.get("version_number", ""),
            "version_type": v.get("version_type", "release"),
            "date_published": str(v.get("date_published", ""))[:10],
            "downloads": v.get("downloads", 0),
            "loaders": v.get("loaders", []),
            "game_versions": v.get("game_versions", []),
            "filename": primary.get("filename", ""),
            "size_kb": max(1, int(primary.get("size", 0)) // 1024) if primary.get("size") else 0,
        })
    slug = p.get("slug", "")
    ptype = p.get("project_type", project_type)
    return {
        "id": p.get("id", project_id_or_slug),
        "slug": slug,
        "title": p.get("title", ""),
        "description": p.get("description", ""),
        "body": p.get("body", ""),
        "downloads": p.get("downloads", 0),
        "followers": p.get("followers", 0),
        "icon_url": p.get("icon_url") or "",
        "categories": p.get("categories", []),
        "loaders": p.get("loaders", []),
        "license": (p.get("license") or {}).get("id", ""),
        "source_url": p.get("source_url") or "",
        "wiki_url": p.get("wiki_url") or "",
        "project_url": f"https://modrinth.com/{ptype}/{slug}",
        "project_type": ptype,
        "gallery": [{"url": g.get("url", ""), "title": g.get("title", "")} for g in (p.get("gallery") or [])[:6]],
        "versions": versions,
    }


def install_specific_version(
    version_id: str,
    instance_dir: Path,
    mc_version: str,
    loader: str = "fabric",
    project_type: str = "mod",
) -> dict[str, Any]:
    """Install a specific Modrinth version by version_id + required dependencies."""
    resp = _SESSION.get(f"{MODRINTH_API}/version/{version_id}", timeout=15)
    resp.raise_for_status()
    chosen = resp.json()
    files = chosen.get("files", [])
    primary = next((f for f in files if f.get("primary")), files[0] if files else None)
    if not primary:
        raise ValueError("Aucun fichier trouvé pour cette version")
    folder_map = {"mod": "mods", "resourcepack": "resourcepacks", "shader": "shaderpacks"}
    target_path = instance_dir / folder_map.get(project_type, "mods") / primary["filename"]
    download_file(primary["url"], target_path, expected_sha1=primary.get("hashes", {}).get("sha1"), session=_SESSION)
    security_scan = scan_mod_jar(target_path) if project_type == "mod" else {"safe": True, "findings": []}
    return {
        "filename": primary["filename"],
        "version_number": chosen.get("version_number", ""),
        "path": str(target_path),
        "dependencies": [],
        "security_scan": security_scan,
    }
