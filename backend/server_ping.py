"""Pure-Python Minecraft Server List Ping (SLP 1.7+) client for live server status."""

from __future__ import annotations

import json
import re
import socket
import struct
import time
from concurrent.futures import ThreadPoolExecutor
from typing import Any

_MC_COLOR_RE = re.compile(r"§[0-9a-fk-or]", re.IGNORECASE)


def _pack_varint(value: int) -> bytes:
    out = bytearray()
    while True:
        part = value & 0x7F
        value >>= 7
        if value:
            out.append(part | 0x80)
        else:
            out.append(part)
            return bytes(out)


def _read_varint(sock: socket.socket) -> int:
    num_read = 0
    result = 0
    while True:
        byte_data = sock.recv(1)
        if not byte_data:
            raise EOFError("Connexion fermée pendant la lecture VarInt")
        read = byte_data[0]
        result |= (read & 0x7F) << (7 * num_read)
        num_read += 1
        if num_read > 5:
            raise ValueError("VarInt trop grand")
        if not (read & 0x80):
            return result


def _recv_exact(sock: socket.socket, length: int) -> bytes:
    buf = bytearray()
    while len(buf) < length:
        chunk = sock.recv(length - len(buf))
        if not chunk:
            raise EOFError("Fin de flux inattendue")
        buf.extend(chunk)
    return bytes(buf)


def _pack_string(text: str) -> bytes:
    encoded = text.encode("utf-8")
    return _pack_varint(len(encoded)) + encoded


def _flatten_motd(desc: Any) -> str:
    """Convert Minecraft chat component JSON or string into clean single-line text."""
    if isinstance(desc, str):
        raw = desc
    elif isinstance(desc, dict):
        parts = [str(desc.get("text", ""))]
        for extra in desc.get("extra", []):
            parts.append(_flatten_motd(extra))
        raw = "".join(parts)
    elif isinstance(desc, list):
        raw = "".join(_flatten_motd(item) for item in desc)
    else:
        raw = ""
    cleaned = _MC_COLOR_RE.sub("", raw)
    return " ".join(cleaned.split())


def parse_server_address(address: str) -> tuple[str, int]:
    """Split 'host[:port]' into (host, port)."""
    addr = address.strip()
    if ":" in addr:
        host, port_str = addr.rsplit(":", 1)
        try:
            return host.strip(), int(port_str.strip())
        except ValueError:
            return host.strip(), 25565
    return addr, 25565


def ping_server(address: str, timeout: float = 2.5) -> dict[str, Any]:
    """Ping a Minecraft Java server and return live players, latency, MOTD, and favicon."""
    host, port = parse_server_address(address)
    base = {
        "address": address,
        "host": host,
        "port": port,
        "online": False,
        "players_online": 0,
        "players_max": 0,
        "latency_ms": -1,
        "version": "",
        "motd": "Hors-ligne",
        "favicon": "",
    }
    if not host:
        return base

    try:
        t0 = time.perf_counter()
        with socket.create_connection((host, port), timeout=timeout) as sock:
            sock.settimeout(timeout)

            # 1. Handshake packet (ID 0x00, protocol 767 = 1.21, next state = 1 status)
            handshake = (
                b"\x00"
                + _pack_varint(767)
                + _pack_string(host)
                + struct.pack(">H", port)
                + _pack_varint(1)
            )
            sock.sendall(_pack_varint(len(handshake)) + handshake)

            # 2. Status request packet (ID 0x00)
            sock.sendall(b"\x01\x00")

            # 3. Read status response
            _ = _read_varint(sock)  # packet length
            packet_id = _read_varint(sock)
            if packet_id != 0x00:
                return base
            json_len = _read_varint(sock)
            payload = _recv_exact(sock, json_len).decode("utf-8", errors="replace")
            latency_ms = int((time.perf_counter() - t0) * 1000)

            data = json.loads(payload)
            players = data.get("players", {})
            base.update(
                {
                    "online": True,
                    "players_online": int(players.get("online", 0)),
                    "players_max": int(players.get("max", 0)),
                    "latency_ms": max(1, latency_ms),
                    "version": str(data.get("version", {}).get("name", "")),
                    "motd": _flatten_motd(data.get("description", "")) or host,
                    "favicon": str(data.get("favicon", "")),
                }
            )
            return base
    except Exception:
        return base


def ping_servers_batch(servers: list[dict[str, str]]) -> list[dict[str, Any]]:
    """Ping a list of saved server dicts concurrently."""
    if not servers:
        return []

    def _ping_one(srv: dict[str, str]) -> dict[str, Any]:
        res = ping_server(srv["address"])
        res["name"] = srv.get("name") or srv["address"]
        return res

    with ThreadPoolExecutor(max_workers=min(8, len(servers))) as pool:
        return list(pool.map(_ping_one, servers))
