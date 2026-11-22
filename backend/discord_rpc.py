"""Pure-Python Discord Rich Presence client over Windows Named Pipes (zero dependencies)."""

from __future__ import annotations

import json
import os
import platform
import struct
import threading
import time
import uuid
from typing import Any


class DiscordRPC:
    """Lightweight, non-blocking Discord IPC Rich Presence client."""

    def __init__(self, client_id: str = "") -> None:
        self.client_id = client_id.strip()
        self._pipe: Any = None
        self._lock = threading.Lock()
        self._connected = False

    def set_client_id(self, client_id: str) -> None:
        clean = client_id.strip()
        if clean != self.client_id:
            self.close()
            self.client_id = clean

    def _send_frame(self, opcode: int, payload: dict[str, Any]) -> None:
        if not self._pipe:
            return
        data = json.dumps(payload).encode("utf-8")
        header = struct.pack("<II", opcode, len(data))
        self._pipe.write(header + data)
        self._pipe.flush()

    def _read_frame(self) -> tuple[int, dict[str, Any]] | None:
        if not self._pipe:
            return None
        header = self._pipe.read(8)
        if not header or len(header) < 8:
            return None
        opcode, length = struct.unpack("<II", header)
        body = self._pipe.read(length)
        try:
            return opcode, json.loads(body.decode("utf-8", errors="replace"))
        except json.JSONDecodeError:
            return opcode, {}

    def connect(self) -> bool:
        """Attempt to connect to a local Discord desktop client IPC pipe."""
        if not self.client_id or platform.system().lower() != "windows":
            return False
        with self._lock:
            if self._connected and self._pipe:
                return True
            for i in range(10):
                pipe_path = rf"\\.\pipe\discord-ipc-{i}"
                try:
                    self._pipe = open(pipe_path, "r+b", buffering=0)
                    self._send_frame(0, {"v": 1, "client_id": self.client_id})
                    _ = self._read_frame()
                    self._connected = True
                    return True
                except OSError:
                    self._pipe = None
                    continue
            return False

    def update_presence(
        self,
        details: str,
        state: str = "",
        start_timestamp: int | None = None,
    ) -> bool:
        """Update Discord Rich Presence activity asynchronously."""
        if not self.client_id:
            return False
        if not self._connected and not self.connect():
            return False

        activity: dict[str, Any] = {
            "details": details[:128],
            "assets": {
                "large_image": "kz_logo",
                "large_text": "KZ-Luncher",
            },
            "buttons": [
                {"label": "Rejoindre K4ZOKU", "url": "https://discord.com/invite/K4ZOKU"}
            ],
        }
        if state:
            activity["state"] = state[:128]
        if start_timestamp:
            activity["timestamps"] = {"start": start_timestamp}

        payload = {
            "cmd": "SET_ACTIVITY",
            "args": {"pid": os.getpid(), "activity": activity},
            "nonce": str(uuid.uuid4()),
        }
        with self._lock:
            try:
                self._send_frame(1, payload)
                return True
            except OSError:
                self._connected = False
                self._close_unlocked()
                return False

    def clear_presence(self) -> None:
        if not self._connected:
            return
        with self._lock:
            try:
                self._send_frame(
                    1,
                    {"cmd": "SET_ACTIVITY", "args": {"pid": os.getpid(), "activity": None}, "nonce": str(uuid.uuid4())},
                )
            except OSError:
                self._connected = False
                self._close_unlocked()

    def _close_unlocked(self) -> None:
        if self._pipe:
            try:
                self._pipe.close()
            except OSError:
                pass
            self._pipe = None
        self._connected = False

    def close(self) -> None:
        with self._lock:
            self._close_unlocked()


def update_presence_async(rpc: DiscordRPC, details: str, state: str = "", with_timer: bool = False) -> None:
    """Fire-and-forget presence update on a daemon thread."""
    ts = int(time.time()) if with_timer else None
    threading.Thread(
        target=rpc.update_presence,
        args=(details, state, ts),
        daemon=True,
    ).start()
