"""Generate crisp matte tactical KZ-Luncher icon.png and multi-size Windows icon.ico (Geometric K)."""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

ASSETS_DIR = Path(__file__).resolve().parent.parent / "frontend" / "assets"


def _clamp(v: float, lo: float = 0.0, hi: float = 1.0) -> float:
    return lo if v < lo else (hi if v > hi else v)


def _lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def _mix_rgb(c1: tuple[float, float, float], c2: tuple[float, float, float], t: float) -> tuple[float, float, float]:
    return (_lerp(c1[0], c2[0], t), _lerp(c1[1], c2[1], t), _lerp(c1[2], c2[2], t))


def _rounded_rect_sdf(x: float, y: float, half_w: float, half_h: float, radius: float) -> float:
    qx = abs(x) - half_w + radius
    qy = abs(y) - half_h + radius
    outside = math.hypot(max(qx, 0.0), max(qy, 0.0))
    inside = min(max(qx, qy), 0.0)
    return outside + inside - radius


def _segment_sdf(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    pax, pay = px - ax, py - ay
    bax, bay = bx - ax, by - ay
    denom = bax * bax + bay * bay
    h = _clamp((pax * bax + pay * bay) / denom) if denom > 0 else 0.0
    return math.hypot(pax - bax * h, pay - bay * h)


def render_icon_rgba(size: int) -> bytes:
    """Render a clean, sharp matte-carbon geometric 'K' mark with tactical lime accent."""
    buf = bytearray(size * size * 4)
    bg_top = (22.0, 24.0, 31.0)
    bg_bot = (12.0, 13.0, 16.0)
    border_col = (48.0, 52.0, 66.0)
    white = (243.0, 244.0, 246.0)
    silver = (203.0, 213.0, 225.0)
    lime = (34.0, 197.0, 94.0)

    aa = 2.0 / size

    for py in range(size):
        ny = (py + 0.5) / size * 2.0 - 1.0
        for px in range(size):
            nx = (px + 0.5) / size * 2.0 - 1.0

            box_d = _rounded_rect_sdf(nx, ny, 0.88, 0.88, 0.22)
            alpha = _clamp(0.5 - box_d / aa)
            if alpha <= 0.0:
                continue

            # Matte carbon surface
            r, g, b = _mix_rgb(bg_top, bg_bot, _clamp((ny + 1.0) * 0.5))

            # Crisp 1px-feel architectural border
            border_cov = _clamp(1.0 - abs(box_d + 0.025) / (aa * 1.4))
            if border_cov > 0.0:
                r, g, b = _mix_rgb((r, g, b), border_col, border_cov)

            # Sharp geometric K (vertical bar + detached precision upper/lower diagonals)
            d_stem = _segment_sdf(nx, ny, -0.34, -0.45, -0.34, 0.45) - 0.115
            d_upper = _segment_sdf(nx, ny, -0.06, -0.02, 0.36, -0.45) - 0.105
            d_lower = _segment_sdf(nx, ny, -0.06, -0.02, 0.38, 0.45) - 0.110

            stem_cov = _clamp(0.5 - d_stem / aa)
            lower_cov = _clamp(0.5 - d_lower / aa)
            upper_cov = _clamp(0.5 - d_upper / aa)

            # Paint stem + lower leg in crisp matte white/silver
            base_k = max(stem_cov, lower_cov)
            if base_k > 0.0:
                col = _mix_rgb(white, silver, _clamp((ny + 0.5) * 0.7))
                r, g, b = _mix_rgb((r, g, b), col, base_k)

            # Paint upper slash in signature electric lime accent
            if upper_cov > 0.0:
                r, g, b = _mix_rgb((r, g, b), lime, upper_cov)

            idx = (py * size + px) * 4
            buf[idx] = int(_clamp(r / 255.0) * 255)
            buf[idx + 1] = int(_clamp(g / 255.0) * 255)
            buf[idx + 2] = int(_clamp(b / 255.0) * 255)
            buf[idx + 3] = int(alpha * 255)

    return bytes(buf)


def encode_png(width: int, height: int, rgba: bytes) -> bytes:
    """Encode raw RGBA bytes into a valid PNG file."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    rows = bytearray()
    stride = width * 4
    for y in range(height):
        rows.append(0)
        rows.extend(rgba[y * stride : (y + 1) * stride])

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def encode_ico(images: list[tuple[int, bytes]]) -> bytes:
    """Pack multiple PNG-compressed sizes into a standard Windows .ico container."""
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = bytearray()
    payloads = bytearray()

    for size, png_bytes in images:
        w_byte = 0 if size >= 256 else size
        h_byte = 0 if size >= 256 else size
        entries.extend(struct.pack("<BBBBHHII", w_byte, h_byte, 0, 0, 1, 32, len(png_bytes), offset))
        payloads.extend(png_bytes)
        offset += len(png_bytes)

    return header + bytes(entries) + bytes(payloads)


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    png_512 = encode_png(512, 512, render_icon_rgba(512))
    (ASSETS_DIR / "icon.png").write_bytes(png_512)

    ico_sizes = [16, 32, 48, 64, 256]
    ico_entries = [(s, encode_png(s, s, render_icon_rgba(s))) for s in ico_sizes]
    (ASSETS_DIR / "icon.ico").write_bytes(encode_ico(ico_entries))
    print(f"Generated matte tactical KZ-Luncher icon in {ASSETS_DIR}")


if __name__ == "__main__":
    main()
