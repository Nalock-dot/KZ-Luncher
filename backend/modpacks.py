"""Modrinth .mrpack Modpack installer (from Modrinth API or local .mrpack archive)."""

from __future__ import annotations

import json
import zipfile
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from typing import Any, Callable

from backend.instances import GameInstance, InstanceManager
from backend.modrinth import compute_file_sha1, get_best_project_version, lookup_files_by_sha1
from backend.mojang_api import ProgressCallback, create_http_session, download_file
from backend.security import validate_download_url

_SESSION = create_http_session(pool_size=16)


def _safe_extract_member(zf: zipfile.ZipFile, member: str, target_root: Path, strip_prefix: str) -> None:
    """Safely extract a zip member under target_root, blocking path traversal."""
    rel = member[len(strip_prefix) :].lstrip("/\\")
    if not rel or member.endswith("/"):
        return
    dest = (target_root / rel).resolve()
    root_resolved = target_root.resolve()
    if root_resolved not in dest.parents and dest != root_resolved:
        raise ValueError(f"Chemin interdit dans l'archive : {member}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    with zf.open(member) as src, dest.open("wb") as dst:
        dst.write(src.read())


def install_mrpack_file(
    mrpack_path: Path,
    instances: InstanceManager,
    custom_name: str = "",
    progress_cb: ProgressCallback | None = None,
) -> dict[str, Any]:
    """Install a local .mrpack file into a brand new isolated instance."""
    if not mrpack_path.exists():
        raise FileNotFoundError(f"Fichier introuvable : {mrpack_path}")

    with zipfile.ZipFile(mrpack_path, "r") as zf:
        if "modrinth.index.json" not in zf.namelist():
            raise ValueError("Archive .mrpack invalide (modrinth.index.json manquant).")
        index: dict[str, Any] = json.loads(zf.read("modrinth.index.json").decode("utf-8"))

        deps = index.get("dependencies", {})
        mc_version = deps.get("minecraft")
        if not mc_version:
            raise ValueError("Version Minecraft manquante dans le modpack.")

        loader = "vanilla"
        loader_version = ""
        if "fabric-loader" in deps:
            loader = "fabric"
            loader_version = deps["fabric-loader"]
        elif "quilt-loader" in deps:
            loader = "quilt"
            loader_version = deps["quilt-loader"]
        elif "forge" in deps or "neoforge" in deps:
            raise ValueError("Ce modpack utilise Forge/NeoForge (seuls Vanilla, Fabric et Quilt sont supportés pour le moment).")

        pack_name = custom_name.strip() or index.get("name") or mrpack_path.stem
        created = instances.create_instance(
            name=pack_name,
            mc_version=mc_version,
            loader=loader,
            loader_version=loader_version,
            accent="#10b981",
            modpack_source=mrpack_path.name,
        )
        game_dir = instances.instance_game_dir(created["id"])

        # Collect client-compatible files to download
        tasks: list[tuple[str, Path, str | None]] = []
        root_resolved = game_dir.resolve()
        for entry in index.get("files", []):
            env = entry.get("env", {})
            if env.get("client") == "unsupported":
                continue
            downloads = entry.get("downloads", [])
            if not downloads:
                continue
            dest = (game_dir / entry["path"]).resolve()
            if root_resolved not in dest.parents:
                continue
            validate_download_url(downloads[0], require_trusted_host=True)
            sha1 = entry.get("hashes", {}).get("sha1")
            tasks.append((downloads[0], dest, sha1))

        total = len(tasks)
        if progress_cb:
            progress_cb(f"Téléchargement du modpack {pack_name} ({total} fichiers)...", 0, max(1, total))

        completed = 0
        with ThreadPoolExecutor(max_workers=12) as pool:
            futures = {
                pool.submit(download_file, url, path, sha1, 30, _SESSION): path.name
                for url, path, sha1 in tasks
            }
            for future in as_completed(futures):
                future.result()
                completed += 1
                if progress_cb:
                    progress_cb(f"Modpack {pack_name} ({completed}/{total}) : {futures[future]}", completed, total)

        # Extract overrides & client-overrides
        if progress_cb:
            progress_cb(f"Extraction des configurations ({pack_name})...", total, max(1, total))
        for member in zf.namelist():
            if member.startswith("overrides/"):
                _safe_extract_member(zf, member, game_dir, "overrides/")
            elif member.startswith("client-overrides/"):
                _safe_extract_member(zf, member, game_dir, "client-overrides/")

    return created


def install_modrinth_modpack(
    project_id: str,
    title: str,
    instances: InstanceManager,
    cache_dir: Path,
    progress_cb: Callable[[str, int, int], None] | None = None,
) -> dict[str, Any]:
    """Download the latest Fabric/Quilt .mrpack from Modrinth and install it as a new instance."""
    if progress_cb:
        progress_cb(f"Récupération du modpack {title}...", 0, 100)

    chosen = get_best_project_version(project_id, project_type="modpack")
    files = chosen.get("files", [])
    primary = next((f for f in files if f.get("primary")), files[0] if files else None)
    if not primary:
        raise ValueError("Aucun fichier .mrpack trouvé pour ce modpack.")

    mrpack_path = cache_dir / "modpacks" / primary["filename"]
    sha1 = primary.get("hashes", {}).get("sha1")
    download_file(primary["url"], mrpack_path, expected_sha1=sha1, session=_SESSION)

    return install_mrpack_file(
        mrpack_path=mrpack_path,
        instances=instances,
        custom_name=title,
        progress_cb=progress_cb,
    )


def export_instance_mrpack(
    instance: GameInstance,
    game_dir: Path,
    dest_path: Path,
    resolve_modrinth: bool = True,
) -> dict[str, Any]:
    """Export an instance as a standard shareable Modrinth .mrpack archive."""
    deps: dict[str, str] = {"minecraft": instance.mc_version}
    if instance.loader == "fabric" and instance.loader_version:
        deps["fabric-loader"] = instance.loader_version
    elif instance.loader == "quilt" and instance.loader_version:
        deps["quilt-loader"] = instance.loader_version

    mods_dir = game_dir / "mods"
    jar_files = sorted(mods_dir.glob("*.jar")) if mods_dir.exists() else []
    sha1_map = {compute_file_sha1(j): j for j in jar_files}

    matched: dict[str, dict[str, Any]] = {}
    if resolve_modrinth and sha1_map:
        try:
            matched = lookup_files_by_sha1(list(sha1_map.keys()))
        except Exception:
            matched = {}

    index_files: list[dict[str, Any]] = []
    override_jars: list[Path] = []

    for sha1_hex, jar_path in sha1_map.items():
        ver_info = matched.get(sha1_hex)
        file_obj = None
        if ver_info:
            for f in ver_info.get("files", []):
                if f.get("hashes", {}).get("sha1", "").lower() == sha1_hex:
                    file_obj = f
                    break
        if file_obj and file_obj.get("url"):
            index_files.append(
                {
                    "path": f"mods/{jar_path.name}",
                    "hashes": file_obj.get("hashes", {"sha1": sha1_hex}),
                    "env": {"client": "required", "server": "optional"},
                    "downloads": [file_obj["url"]],
                    "fileSize": jar_path.stat().st_size,
                }
            )
        else:
            override_jars.append(jar_path)

    index_payload = {
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": instance.name,
        "summary": f"Exported from KZ-Luncher ({instance.mc_version} {instance.loader})",
        "files": index_files,
        "dependencies": deps,
    }

    dest_path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(dest_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("modrinth.index.json", json.dumps(index_payload, indent=2))
        for jar_path in override_jars:
            zf.write(jar_path, arcname=f"overrides/mods/{jar_path.name}")
        opts_file = game_dir / "options.txt"
        if opts_file.exists():
            zf.write(opts_file, arcname="overrides/options.txt")
        cfg_dir = game_dir / "config"
        if cfg_dir.exists():
            for cfg_file in cfg_dir.rglob("*"):
                if cfg_file.is_file():
                    rel = cfg_file.relative_to(game_dir)
                    zf.write(cfg_file, arcname=f"overrides/{rel.as_posix()}")

    return {
        "path": str(dest_path),
        "modrinth_files": len(index_files),
        "override_mods": len(override_jars),
    }
