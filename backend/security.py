"""Security utilities: Windows DPAPI token encryption, URL allowlisting, and JAR mod scanner."""

from __future__ import annotations

import base64
import ctypes
import ctypes.wintypes
import platform
import re
import zipfile
from pathlib import Path
from typing import Any
from urllib.parse import urlparse

DPAPI_PREFIX = "dpapi:"

TRUSTED_DOWNLOAD_HOSTS: tuple[str, ...] = (
    "piston-meta.mojang.com",
    "piston-data.mojang.com",
    "launchermeta.mojang.com",
    "launchercontent.mojang.com",
    "resources.download.minecraft.net",
    "libraries.minecraft.net",
    "maven.fabricmc.net",
    "meta.fabricmc.net",
    "maven.quiltmc.org",
    "meta.quiltmc.org",
    "cdn.modrinth.com",
    "api.modrinth.com",
    "api.adoptium.net",
    "objects.githubusercontent.com",
    "github.com",
)

# Heuristic patterns commonly seen in malicious Minecraft mods (token stealers / RATs)
_JAR_SUSPICIOUS_RULES: list[tuple[bytes, str]] = [
    (b"discord.com/api/webhooks", "Contient une URL de Webhook Discord"),
    (b"discordapp.com/api/webhooks", "Contient une URL de Webhook Discord"),
    (b"launcher_accounts.json", "Tente d'accéder à launcher_accounts.json"),
    (b"feather/accounts.json", "Tente d'accéder aux comptes Feather"),
    (b"lunarclient/settings/game/accounts.json", "Tente d'accéder aux comptes Lunar"),
    (b"powershell.exe", "Contient une référence à powershell.exe"),
    (b"cmd.exe /c", "Contient une commande cmd.exe /c"),
]


class _DataBlob(ctypes.Structure):
    _fields_ = [
        ("cbData", ctypes.wintypes.DWORD),
        ("pbData", ctypes.POINTER(ctypes.c_byte)),
    ]


def protect_secret(plaintext: str) -> str:
    """Encrypt a sensitive token with Windows DPAPI (CurrentUser) so it isn't stored in plain text."""
    if not plaintext or plaintext == "0" or plaintext.startswith(DPAPI_PREFIX):
        return plaintext
    if platform.system().lower() != "windows":
        return plaintext
    try:
        raw = plaintext.encode("utf-8")
        in_buf = (ctypes.c_byte * len(raw)).from_buffer_copy(raw)
        in_blob = _DataBlob(len(raw), in_buf)
        out_blob = _DataBlob()
        if ctypes.windll.crypt32.CryptProtectData(
            ctypes.byref(in_blob), None, None, None, None, 0, ctypes.byref(out_blob)
        ):
            try:
                encrypted = ctypes.string_at(out_blob.pbData, out_blob.cbData)
                return DPAPI_PREFIX + base64.b64encode(encrypted).decode("ascii")
            finally:
                ctypes.windll.kernel32.LocalFree(out_blob.pbData)
    except Exception:
        pass
    return plaintext


def unprotect_secret(stored: str) -> str:
    """Decrypt a DPAPI-protected token back into memory."""
    if not stored or not stored.startswith(DPAPI_PREFIX):
        return stored
    if platform.system().lower() != "windows":
        return ""
    try:
        raw = base64.b64decode(stored[len(DPAPI_PREFIX) :])
        in_buf = (ctypes.c_byte * len(raw)).from_buffer_copy(raw)
        in_blob = _DataBlob(len(raw), in_buf)
        out_blob = _DataBlob()
        if ctypes.windll.crypt32.CryptUnprotectData(
            ctypes.byref(in_blob), None, None, None, None, 0, ctypes.byref(out_blob)
        ):
            try:
                decrypted = ctypes.string_at(out_blob.pbData, out_blob.cbData)
                return decrypted.decode("utf-8")
            finally:
                ctypes.windll.kernel32.LocalFree(out_blob.pbData)
    except Exception:
        pass
    return ""


def validate_download_url(url: str, require_trusted_host: bool = False) -> None:
    """Enforce HTTPS and optionally verify the hostname against an official allowlist."""
    parsed = urlparse(url)
    if parsed.scheme.lower() != "https":
        raise ValueError(f"URL non sécurisée refusée (HTTPS requis) : {url}")
    if require_trusted_host:
        host = (parsed.hostname or "").lower()
        if not any(host == allowed or host.endswith(f".{allowed}") for allowed in TRUSTED_DOWNLOAD_HOSTS):
            raise ValueError(f"Domaine de téléchargement non approuvé : {host}")


def is_safe_filename(filename: str) -> bool:
    """Ensure a filename contains no directory traversal or path separators."""
    if not filename or filename in (".", ".."):
        return False
    return "/" not in filename and "\\" not in filename and ".." not in filename


def scan_mod_jar(jar_path: Path) -> dict[str, Any]:
    """Scan a mod .jar archive for common token-stealer / suspicious bytecode strings."""
    findings: list[str] = []
    if not jar_path.exists():
        return {"safe": True, "findings": []}

    try:
        with zipfile.ZipFile(jar_path, "r") as zf:
            for member in zf.namelist():
                if not (member.endswith(".class") or member.endswith(".json") or member.endswith(".properties")):
                    continue
                try:
                    data = zf.read(member)
                except Exception:
                    continue
                for pattern, reason in _JAR_SUSPICIOUS_RULES:
                    if pattern in data and reason not in findings:
                        findings.append(reason)
    except zipfile.BadZipFile:
        findings.append("Archive JAR corrompue ou invalide")

    return {
        "filename": jar_path.name,
        "safe": len(findings) == 0,
        "findings": findings,
    }


def redact_sensitive_text(text: str) -> str:
    """Redact potential bearer/Minecraft tokens from log lines."""
    return re.sub(r"(--accessToken\s+)\S+", r"\1[REDACTED]", text)
