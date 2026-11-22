"""Authentication manager: local dev profiles and Microsoft OAuth2/Xbox/Minecraft flow."""

from __future__ import annotations

import hashlib
import time
import uuid
from typing import Any

import requests

from backend.config import AccountProfile, ConfigManager

MS_DEVICE_CODE_URL = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode"
MS_TOKEN_URL = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token"
XBL_AUTH_URL = "https://user.auth.xboxlive.com/user/authenticate"
XSTS_AUTH_URL = "https://xsts.auth.xboxlive.com/xsts/authorize"
MC_LOGIN_URL = "https://api.minecraftservices.com/authentication/login_with_xbox"
MC_PROFILE_URL = "https://api.minecraftservices.com/minecraft/profile"


def offline_uuid(username: str) -> str:
    """Compute Minecraft-standard offline UUIDv3 for a username."""
    raw = hashlib.md5(f"OfflinePlayer:{username}".encode("utf-8")).digest()
    byte_arr = bytearray(raw)
    byte_arr[6] = (byte_arr[6] & 0x0F) | 0x30
    byte_arr[8] = (byte_arr[8] & 0x3F) | 0x80
    return uuid.UUID(bytes=bytes(byte_arr)).hex


class AuthManager:
    """Manages local and Microsoft Minecraft accounts with automatic token refresh."""

    def __init__(self, config: ConfigManager) -> None:
        self.config = config

    def add_offline_account(self, username: str) -> AccountProfile:
        """Create or select a local/offline profile for testing or local play."""
        clean = username.strip()[:16] or "Steve"
        acc_id = f"offline-{clean.lower()}"
        for acc in self.config.accounts:
            if acc.id == acc_id:
                self.config.settings.active_account_id = acc.id
                self.config.save()
                return acc

        profile = AccountProfile(
            id=acc_id,
            username=clean,
            uuid=offline_uuid(clean),
            account_type="offline",
            access_token="0",
        )
        self.config.accounts.append(profile)
        self.config.settings.active_account_id = profile.id
        self.config.save()
        return profile

    def remove_account(self, account_id: str) -> bool:
        """Remove an account if more than one remains."""
        if len(self.config.accounts) <= 1:
            return False
        before = len(self.config.accounts)
        self.config.accounts = [a for a in self.config.accounts if a.id != account_id]
        if len(self.config.accounts) < before:
            if self.config.settings.active_account_id == account_id:
                self.config.settings.active_account_id = self.config.accounts[0].id
            self.config.save()
            return True
        return False

    def ensure_valid_account(self, account: AccountProfile) -> AccountProfile:
        """Automatically refresh Microsoft access token if close to expiration."""
        if account.account_type != "microsoft":
            return account
        if account.expires_at > time.time() + 120:
            return account
        client_id = self.config.settings.azure_client_id.strip()
        if not client_id or not account.refresh_token:
            return account
        try:
            resp = requests.post(
                MS_TOKEN_URL,
                data={
                    "grant_type": "refresh_token",
                    "client_id": client_id,
                    "refresh_token": account.refresh_token,
                    "scope": "XboxLive.signin offline_access",
                },
                timeout=15,
            )
            if resp.status_code == 200:
                data = resp.json()
                return self._exchange_ms_token_for_mc(
                    data["access_token"],
                    data.get("refresh_token", account.refresh_token),
                )
        except Exception:
            pass
        return account

    def start_microsoft_device_flow(self, client_id: str) -> dict[str, Any]:
        """Initiate Microsoft OAuth2 device code flow."""
        if not client_id.strip():
            raise ValueError("Ajoute ton Azure App Client ID dans Paramètres → Microsoft OAuth2.")
        resp = requests.post(
            MS_DEVICE_CODE_URL,
            data={"client_id": client_id.strip(), "scope": "XboxLive.signin offline_access"},
            timeout=15,
        )
        resp.raise_for_status()
        return resp.json()

    def complete_microsoft_device_flow(self, client_id: str, device_code: str, interval: int = 5) -> AccountProfile:
        """Poll Microsoft token endpoint and exchange for Xbox Live -> XSTS -> Minecraft token."""
        deadline = time.time() + 300
        ms_tokens: dict[str, Any] | None = None
        while time.time() < deadline:
            resp = requests.post(
                MS_TOKEN_URL,
                data={
                    "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
                    "client_id": client_id.strip(),
                    "device_code": device_code,
                },
                timeout=15,
            )
            data = resp.json()
            if resp.status_code == 200 and "access_token" in data:
                ms_tokens = data
                break
            err = data.get("error")
            if err == "authorization_pending":
                time.sleep(interval)
                continue
            if err == "slow_down":
                interval += 2
                time.sleep(interval)
                continue
            raise RuntimeError(data.get("error_description", f"Erreur Microsoft OAuth: {err}"))

        if not ms_tokens:
            raise TimeoutError("Délai expiré pour la connexion Microsoft.")

        return self._exchange_ms_token_for_mc(ms_tokens["access_token"], ms_tokens.get("refresh_token", ""))

    def _exchange_ms_token_for_mc(self, ms_access_token: str, refresh_token: str) -> AccountProfile:
        xbl_resp = requests.post(
            XBL_AUTH_URL,
            json={
                "Properties": {
                    "AuthMethod": "RPS",
                    "SiteName": "user.auth.xboxlive.com",
                    "RpsTicket": f"d={ms_access_token}",
                },
                "RelyingParty": "http://auth.xboxlive.com",
                "TokenType": "JWT",
            },
            timeout=15,
        )
        xbl_resp.raise_for_status()
        xbl_data = xbl_resp.json()
        xbl_token = xbl_data["Token"]
        uhs = xbl_data["DisplayClaims"]["xui"][0]["uhs"]

        xsts_resp = requests.post(
            XSTS_AUTH_URL,
            json={
                "Properties": {"SandboxId": "RETAIL", "UserTokens": [xbl_token]},
                "RelyingParty": "rp://api.minecraftservices.com/",
                "TokenType": "JWT",
            },
            timeout=15,
        )
        xsts_resp.raise_for_status()
        xsts_token = xsts_resp.json()["Token"]

        mc_resp = requests.post(
            MC_LOGIN_URL,
            json={"identityToken": f"XBL3.0 x={uhs};{xsts_token}"},
            timeout=15,
        )
        mc_resp.raise_for_status()
        mc_auth = mc_resp.json()
        mc_token = mc_auth["access_token"]
        expires_in = mc_auth.get("expires_in", 86400)

        prof_resp = requests.get(
            MC_PROFILE_URL,
            headers={"Authorization": f"Bearer {mc_token}"},
            timeout=15,
        )
        prof_resp.raise_for_status()
        prof = prof_resp.json()

        account = AccountProfile(
            id=f"ms-{prof['id']}",
            username=prof["name"],
            uuid=prof["id"],
            account_type="microsoft",
            access_token=mc_token,
            refresh_token=refresh_token,
            expires_at=time.time() + expires_in,
        )
        self.config.accounts = [a for a in self.config.accounts if a.id != account.id]
        self.config.accounts.append(account)
        self.config.settings.active_account_id = account.id
        self.config.save()
        return account
