"""Generate high-resolution Lunar-style scenic blurred wallpaper and K4ZOKU crest for KZ-Client."""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

OUT_DIR = (
    Path(__file__).resolve().parent.parent
    / "companion-mod"
    / "src"
    / "main"
    / "resources"
    / "assets"
    / "kzclient"
    / "textures"
    / "gui"
)


def write_png(path: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = b"".join(b"\x00" + row for row in rgba_rows)

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, level=6))
        + chunk(b"IEND", b"")
    )
    path.write_bytes(png)


def clamp8(v: float) -> int:
    return 0 if v <= 0.0 else (255 if v >= 255.0 else int(v))


def generate_lunar_wallpaper(path: Path, w: int = 480, h: int = 270) -> None:
    """Render a moody, softly blurred twilight Minecraft village/forest vista with moon & lantern bokeh."""
    # Soft bokeh/glow emitters: (nx, ny, radius, r, g, b, strength)
    orbs = [
        # Glowing full moon + atmospheric mist halo
        (0.46, 0.22, 0.26, 175, 208, 245, 0.42),
        (0.46, 0.22, 0.075, 242, 248, 255, 0.95),
        # Distant warm village windows / torches on left ridge
        (0.14, 0.42, 0.14, 245, 158, 66, 0.46),
        (0.21, 0.48, 0.10, 251, 180, 84, 0.52),
        (0.08, 0.54, 0.11, 234, 138, 52, 0.38),
        # Foreground blurred lanterns (warm amber/cream like Lunar's screenshot!)
        (0.67, 0.63, 0.15, 251, 176, 76, 0.65),
        (0.67, 0.62, 0.055, 255, 238, 195, 0.88),
        (0.31, 0.77, 0.14, 248, 165, 68, 0.56),
        (0.31, 0.76, 0.048, 255, 232, 185, 0.78),
        # Cool moonlight mist on right pine forest
        (0.84, 0.46, 0.24, 95, 145, 195, 0.34),
        (0.52, 0.58, 0.28, 68, 108, 150, 0.28),
    ]

    rows: list[bytes] = []
    aspect = w / h
    for py in range(h):
        ny = py / (h - 1)
        row = bytearray(w * 4)
        # Base twilight sky -> misty horizon -> dark foreground gradient
        if ny < 0.52:
            t = ny / 0.52
            br = 13.0 + t * 18.0
            bg = 22.0 + t * 30.0
            bb = 36.0 + t * 42.0
        else:
            t = (ny - 0.52) / 0.48
            br = 31.0 * (1.0 - t * 0.62)
            bg = 52.0 * (1.0 - t * 0.66)
            bb = 78.0 * (1.0 - t * 0.68)

        idx = 0
        for px in range(w):
            nx = px / (w - 1)
            r, g, b = br, bg, bb

            # Soft blurred mountain/tree & roof silhouettes for depth (seamless, no hard cutoffs!)
            ridge1 = 0.48 + 0.07 * math.sin(nx * 5.0 + 0.5) + 0.035 * math.cos(nx * 10.5)
            if ny > ridge1:
                dark_f = min(1.0, (ny - ridge1) / 0.11)
                r *= 1.0 - 0.38 * dark_f
                g *= 1.0 - 0.36 * dark_f
                b *= 1.0 - 0.32 * dark_f

            # Smooth blurred left peak & right pine silhouettes
            left_hill = 0.33 + ((nx - 0.17) / 0.24) ** 2 * 0.28
            if ny > left_hill:
                df = min(1.0, (ny - left_hill) / 0.12)
                r *= 1.0 - 0.34 * df
                g *= 1.0 - 0.34 * df
                b *= 1.0 - 0.30 * df

            # Additive/screen soft bokeh orbs
            for ox, oy, rad, cr, cg, cb, strength in orbs:
                dx = (nx - ox) * aspect
                dy = ny - oy
                d2 = (dx * dx + dy * dy) / (rad * rad)
                if d2 < 2.6:
                    wgt = math.exp(-d2 * 2.1) * strength
                    r = r + (cr - r) * wgt
                    g = g + (cg - g) * wgt
                    b = b + (cb - b) * wgt

            # Subtle cinematic vignette
            vx = (nx - 0.5) * 1.35
            vy = (ny - 0.5) * 1.35
            vig = max(0.42, 1.0 - 0.34 * (vx * vx + vy * vy))
            row[idx] = clamp8(r * vig)
            row[idx + 1] = clamp8(g * vig)
            row[idx + 2] = clamp8(b * vig)
            row[idx + 3] = 255
            idx += 4
        rows.append(bytes(row))

    write_png(path, w, h, rows)


def point_in_poly(x: float, y: float, poly: list[tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / (yj - yi + 1e-9) + xi):
            inside = not inside
        j = i
    return inside


def generate_kz_crest(path: Path, size: int = 128) -> None:
    """Render a crisp 4x-antialiased white hexagonal shield + geometric K + stars (Lunar-style crest)."""
    # Normalized coordinates in [0, 100]
    outer_hex = [(50, 6), (86, 25), (86, 76), (50, 90), (14, 76), (14, 25)]
    inner_hex = [(50, 12), (80, 29), (80, 72), (50, 84), (20, 72), (20, 29)]

    # Geometric K inside the crest
    k_stem = [(31, 29), (41, 29), (41, 69), (31, 69)]
    k_upper = [(41, 47), (59, 29), (70, 29), (50, 49)]
    k_lower = [(45, 45), (53, 45), (71, 69), (59, 69)]

    # Subtle 4-point stars
    stars = [(65, 47, 3.6), (27, 42, 2.5)]

    rows: list[bytes] = []
    sub = [-0.375, -0.125, 0.125, 0.375]
    for py in range(size):
        row = bytearray(size * 4)
        for px in range(size):
            hits = 0
            for sy in sub:
                ny = ((py + 0.5 + sy) / size) * 100.0
                for sx in sub:
                    nx = ((px + 0.5 + sx) / size) * 100.0
                    in_outer = point_in_poly(nx, ny, outer_hex)
                    in_inner = point_in_poly(nx, ny, inner_hex)
                    border = in_outer and not in_inner
                    k_hit = (
                        point_in_poly(nx, ny, k_stem)
                        or point_in_poly(nx, ny, k_upper)
                        or point_in_poly(nx, ny, k_lower)
                    )
                    # Horizon water lines below crest (like Lunar's bottom ripples!)
                    ripple = (
                        (92.0 <= ny <= 94.2 and 24.0 <= nx <= 76.0)
                        or (96.2 <= ny <= 98.0 and 34.0 <= nx <= 66.0)
                    )
                    star_hit = any(abs(nx - cx) + abs(ny - cy) <= sr for cx, cy, sr in stars)
                    if border or k_hit or ripple or star_hit:
                        hits += 1
            alpha = (hits * 255) // 16
            i = px * 4
            row[i] = 255
            row[i + 1] = 255
            row[i + 2] = 255
            row[i + 3] = alpha
        rows.append(bytes(row))

    write_png(path, size, size, rows)


if __name__ == "__main__":
    generate_lunar_wallpaper(OUT_DIR / "lunar_bg.png")
    generate_kz_crest(OUT_DIR / "kz_crest.png")
    print("GENERATED_GUI_ASSETS_OK")
