#!/usr/bin/env python3
# SPDX-License-Identifier: CC0-1.0
"""Regenerates examples/first-world/assets/*.png (original art, CC0-1.0).

Dev-only helper (Python stdlib, no dependencies). Output is deterministic.
Usage: python3 scripts/gen-demo-assets.py
"""
import math, struct, zlib, pathlib

def png(path, w, h, px):
    raw = b"".join(b"\x00" + bytes(c for p in px[y*w:(y+1)*w] for c in p) for y in range(h))
    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    pathlib.Path(path).write_bytes(data)

out = pathlib.Path(__file__).resolve().parent.parent / "examples/first-world/assets"
out.mkdir(parents=True, exist_ok=True)

# cursor.png: 16x16 crosshair, white core with dark outline.
S = 16
cur = [(0, 0, 0, 0)] * (S * S)
def put(x, y, c):
    if 0 <= x < S and 0 <= y < S:
        cur[y * S + x] = c
for i in range(2, 14):
    if abs(i - 8) > 1:
        for d in (-1, 1):
            put(i, 8 + d, (20, 20, 40, 220)); put(8 + d, i, (20, 20, 40, 220))
for i in range(2, 14):
    if abs(i - 8) > 1:
        put(i, 8, (255, 255, 255, 255)); put(8, i, (255, 255, 255, 255))
put(8, 8, (255, 80, 80, 255))
png(out / "cursor.png", S, S, cur)

# burst.png: 4 frames of 16x16 (sheet 64x16): expanding, fading star.
F = 16
sheet = [(0, 0, 0, 0)] * (F * 4 * F)
for f in range(4):
    r_out = 3 + f * 1.6
    alpha = [255, 230, 170, 90][f]
    for y in range(F):
        for x in range(F):
            dx, dy = x - 7.5, y - 7.5
            d = math.hypot(dx, dy)
            ang = math.atan2(dy, dx)
            ray = (1 + math.cos(ang * 6 + f)) / 2
            reach = r_out * (0.55 + 0.45 * ray)
            if d <= reach:
                t = d / max(reach, 0.1)
                c = (255, int(240 - 110 * t), int(120 - 90 * t), int(alpha * (1 - 0.5 * t)))
                sheet[y * F * 4 + f * F + x] = c
png(out / "burst.png", F * 4, F, sheet)
print("wrote", out)
