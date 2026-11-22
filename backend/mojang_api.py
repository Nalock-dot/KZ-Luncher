"""Mojang Piston Meta API client, connection-pooled downloader, and SHA-1 verifier."""

from __future__ import annotations

import hashlib
import json
import platform
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from typing import Any, Callable

import requests
from requests.adapters import HTTPAdapter
from urllib3.util.retry import Retry

from backend.security import validate_download_url

VERSION_MANIFEST_URL = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
RESOURCES_BASE_URL = "https://resources.download.minecraft.net"
MANIFEST_CACHE_TTL = 1800  # 30 minutes

ProgressCallback = Callable[[str, int, int], None]


def create_http_session(pool_size: int = 24) -> requests.Session:
    """Create a pooled requests Session with automatic retries for fast downloads."""
    session = requests.Session()
    retry = Retry(
        total=3,
        backoff_factor=0.35,
        status_forcelist=(429, 500, 502, 503, 504),
        allowed_methods=("GET", "HEAD"),
    )
    adapter = HTTPAdapter(pool_connections=pool_size, pool_maxsize=pool_size, max_retries=retry)
    session.mount("https://", adapter)
    session.mount("http://", adapter)
    session.headers.update({"User-Agent": "KZ-Luncher/2.0"})
    return session


_SHARED_SESSION = create_http_session()


def get_os_name() -> str:
    """Map Python's platform.system() to Mojang's OS rule name."""
    system = platform.system().lower()
    if system == "windows":
        return "windows"
    if system == "darwin":
        return "osx"
    return "linux"


def get_os_arch() -> str:
    """Return normalized architecture string for Mojang rules."""
    machine = platform.machine().lower()
    if machine in ("amd64", "x86_64"):
        return "x64"
    if machine in ("arm64", "aarch64"):
        return "arm64"
    return "x86"


def check_rules(rules: list[dict[str, Any]] | None) -> bool:
    """Evaluate Mojang library/argument OS rules."""
    if not rules:
        return True
    current_os = get_os_name()
    allowed = False
    for rule in rules:
        action = rule.get("action", "allow")
        os_rule = rule.get("os")
        features = rule.get("features")
        if features:
            continue
        matches = True
        if os_rule:
            if "name" in os_rule and os_rule["name"] != current_os:
                matches = False
            if "arch" in os_rule and os_rule["arch"] != get_os_arch():
                matches = False
        if matches:
            allowed = action == "allow"
    return allowed


def verify_sha1(file_path: Path, expected_sha1: str | None) -> bool:
    """Return True if file exists and matches expected SHA-1 (or no hash given)."""
    if not file_path.exists():
        return False
    if not expected_sha1:
        return True
    digest = hashlib.sha1()
    with file_path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest().lower() == expected_sha1.lower()


def download_file(
    url: str,
    dest: Path,
    expected_sha1: str | None = None,
    timeout: int = 30,
    session: requests.Session | None = None,
) -> int:
    """Download a single file if missing or hash-mismatched. Returns bytes downloaded."""
    validate_download_url(url)
    if verify_sha1(dest, expected_sha1):
        return 0
    dest.parent.mkdir(parents=True, exist_ok=True)
    http = session or _SHARED_SESSION
    resp = http.get(url, stream=True, timeout=timeout)
    resp.raise_for_status()
    tmp_path = dest.with_suffix(dest.suffix + ".tmp")
    written = 0
    with tmp_path.open("wb") as f:
        for chunk in resp.iter_content(chunk_size=65536):
            if chunk:
                f.write(chunk)
                written += len(chunk)
    tmp_path.replace(dest)
    if expected_sha1 and not verify_sha1(dest, expected_sha1):
        dest.unlink(missing_ok=True)
        raise ValueError(f"Erreur SHA-1 pour {dest.name}")
    return written


def maven_name_to_path(name: str) -> str:
    """Convert Maven coordinate 'group:artifact:version[:classifier]' to relative path."""
    parts = name.split(":")
    group = parts[0].replace(".", "/")
    artifact = parts[1]
    version = parts[2]
    classifier = f"-{parts[3]}" if len(parts) > 3 else ""
    return f"{group}/{artifact}/{version}/{artifact}-{version}{classifier}.jar"


def maven_artifact_key(name: str) -> tuple[str, str, str]:
    """Return (group, artifact, classifier) key for library deduplication."""
    parts = name.split(":")
    group = parts[0]
    artifact = parts[1] if len(parts) > 1 else ""
    classifier = parts[3] if len(parts) > 3 else ""
    return (group, artifact, classifier)


class MojangClient:
    """Fetches Minecraft version manifests and downloads game files with caching."""

    def __init__(
        self,
        versions_dir: Path,
        libraries_dir: Path,
        assets_dir: Path,
        cache_dir: Path | None = None,
    ) -> None:
        self.versions_dir = versions_dir
        self.libraries_dir = libraries_dir
        self.assets_dir = assets_dir
        self.cache_dir = cache_dir
        self.session = create_http_session(pool_size=24)
        self._manifest_cache: dict[str, Any] | None = None

    def fetch_version_manifest(self, force: bool = False) -> dict[str, Any]:
        """Fetch Mojang's version_manifest_v2.json using disk cache for instant startup."""
        if self._manifest_cache is not None and not force:
            return self._manifest_cache

        cache_file = self.cache_dir / "version_manifest_v2.json" if self.cache_dir else None
        if cache_file and cache_file.exists() and not force:
            age = time.time() - cache_file.stat().st_mtime
            if age < MANIFEST_CACHE_TTL:
                try:
                    self._manifest_cache = json.loads(cache_file.read_text(encoding="utf-8"))
                    return self._manifest_cache
                except (json.JSONDecodeError, OSError):
                    pass

        try:
            resp = self.session.get(VERSION_MANIFEST_URL, timeout=15)
            resp.raise_for_status()
            data = resp.json()
            self._manifest_cache = data
            if cache_file:
                cache_file.parent.mkdir(parents=True, exist_ok=True)
                cache_file.write_text(json.dumps(data), encoding="utf-8")
            return data
        except requests.RequestException:
            if cache_file and cache_file.exists():
                self._manifest_cache = json.loads(cache_file.read_text(encoding="utf-8"))
                return self._manifest_cache
            raise

    def list_versions(self, include_snapshots: bool = False) -> list[dict[str, Any]]:
        """Return simplified list of available Minecraft versions."""
        manifest = self.fetch_version_manifest()
        versions = []
        for entry in manifest.get("versions", []):
            v_type = entry.get("type", "")
            if v_type == "release" or (include_snapshots and v_type == "snapshot"):
                versions.append(
                    {
                        "id": entry["id"],
                        "type": v_type,
                        "releaseTime": entry.get("releaseTime", ""),
                        "url": entry["url"],
                    }
                )
        return versions

    def get_version_json(self, version_id: str) -> dict[str, Any]:
        """Load local version JSON or fetch it from Mojang and cache it."""
        version_dir = self.versions_dir / version_id
        json_path = version_dir / f"{version_id}.json"
        if json_path.exists():
            return json.loads(json_path.read_text(encoding="utf-8"))

        manifest = self.fetch_version_manifest()
        target_url = None
        for entry in manifest.get("versions", []):
            if entry["id"] == version_id:
                target_url = entry["url"]
                break
        if not target_url:
            raise ValueError(f"Version Minecraft introuvable : {version_id}")

        resp = self.session.get(target_url, timeout=15)
        resp.raise_for_status()
        data = resp.json()
        version_dir.mkdir(parents=True, exist_ok=True)
        json_path.write_text(json.dumps(data, indent=2), encoding="utf-8")
        return data

    def collect_download_tasks(
        self,
        version_data: dict[str, Any],
        base_version_id: str | None = None,
    ) -> list[tuple[str, Path, str | None]]:
        """Build list of (url, destination_path, sha1) for client, libraries, and assets."""
        tasks: list[tuple[str, Path, str | None]] = []
        client_version_id = base_version_id or version_data["id"]

        # 1. Client JAR
        client_dl = version_data.get("downloads", {}).get("client")
        if client_dl:
            client_jar = self.versions_dir / client_version_id / f"{client_version_id}.jar"
            tasks.append((client_dl["url"], client_jar, client_dl.get("sha1")))

        # 2. Libraries & Natives
        os_name = get_os_name()
        for lib in version_data.get("libraries", []):
            if not check_rules(lib.get("rules")):
                continue
            downloads = lib.get("downloads", {})
            artifact = downloads.get("artifact")
            if artifact and artifact.get("url"):
                lib_path = self.libraries_dir / artifact["path"]
                tasks.append((artifact["url"], lib_path, artifact.get("sha1")))

            classifiers = downloads.get("classifiers", {})
            native_key = lib.get("natives", {}).get(os_name)
            if native_key:
                native_key = native_key.replace("${arch}", "64" if get_os_arch() == "x64" else "32")
                native_dl = classifiers.get(native_key)
                if native_dl and native_dl.get("url"):
                    nat_path = self.libraries_dir / native_dl["path"]
                    tasks.append((native_dl["url"], nat_path, native_dl.get("sha1")))

            # Third-party Maven libraries (Fabric / Quilt)
            if not artifact and "name" in lib and "url" in lib:
                maven_path = maven_name_to_path(lib["name"])
                base_url = lib["url"].rstrip("/")
                tasks.append((f"{base_url}/{maven_path}", self.libraries_dir / maven_path, None))

        # 3. Asset Index & Objects
        asset_index = version_data.get("assetIndex")
        if asset_index:
            index_id = asset_index["id"]
            index_path = self.assets_dir / "indexes" / f"{index_id}.json"
            download_file(asset_index["url"], index_path, asset_index.get("sha1"), session=self.session)
            index_data = json.loads(index_path.read_text(encoding="utf-8"))
            for obj in index_data.get("objects", {}).values():
                obj_hash = obj["hash"]
                prefix = obj_hash[:2]
                obj_path = self.assets_dir / "objects" / prefix / obj_hash
                obj_url = f"{RESOURCES_BASE_URL}/{prefix}/{obj_hash}"
                tasks.append((obj_url, obj_path, obj_hash))

        return tasks

    def ensure_version_files(
        self,
        version_data: dict[str, Any],
        base_version_id: str | None = None,
        progress_cb: ProgressCallback | None = None,
        max_workers: int = 16,
    ) -> None:
        """Download and verify all required files for a version with live speed reporting."""
        if progress_cb:
            progress_cb("Vérification de l'intégrité des fichiers (SHA-1)...", 0, 1)

        tasks = self.collect_download_tasks(version_data, base_version_id=base_version_id)
        pending = [(url, path, sha1) for url, path, sha1 in tasks if not verify_sha1(path, sha1)]
        total = len(pending)

        if total == 0:
            if progress_cb:
                progress_cb("Tous les fichiers sont vérifiés et prêts", 1, 1)
            return

        completed = 0
        total_bytes = 0
        started_at = time.monotonic()
        last_emit = 0.0

        with ThreadPoolExecutor(max_workers=max_workers) as pool:
            futures = {
                pool.submit(download_file, url, path, sha1, 30, self.session): path.name
                for url, path, sha1 in pending
            }
            for future in as_completed(futures):
                total_bytes += future.result()
                completed += 1
                now = time.monotonic()
                if progress_cb and (completed == total or now - last_emit >= 0.08):
                    last_emit = now
                    elapsed = max(0.1, now - started_at)
                    mbps = (total_bytes / (1024 * 1024)) / elapsed
                    speed_str = f" · {mbps:.1f} MB/s" if mbps >= 0.1 else ""
                    progress_cb(
                        f"Téléchargement ({completed}/{total}){speed_str} — {futures[future]}",
                        completed,
                        total,
                    )
