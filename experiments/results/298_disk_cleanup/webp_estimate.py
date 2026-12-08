"""Estimate what re-encoding experiments/results PNGs would save: lossless WebP and WebP q90,
on every PNG over 200 KB (in memory only; nothing is written)."""
import io
import os
import sys

from PIL import Image

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
root = "experiments/results"
pngs = []
for d, _, fs in os.walk(root):
    for f in fs:
        if f.lower().endswith(".png"):
            p = os.path.join(d, f)
            pngs.append((os.path.getsize(p), p))
all_png = sum(s for s, _ in pngs)
big = [x for x in pngs if x[0] > 200_000]
orig = ll = lossy = 0
for s, p in big:
    im = Image.open(p)
    im.load()
    if im.mode not in ("RGB", "RGBA"):
        im = im.convert("RGBA")
    b1, b2 = io.BytesIO(), io.BytesIO()
    im.save(b1, "WEBP", lossless=True, method=4)
    im.save(b2, "WEBP", quality=90, method=4)
    orig += s
    ll += b1.tell()
    lossy += b2.tell()
print(f"all PNGs: {len(pngs)} files {all_png / 1e6:.1f} MB")
print(f"over 200 KB: {len(big)} files {orig / 1e6:.1f} MB -> lossless WebP {ll / 1e6:.1f} MB, WebP q90 {lossy / 1e6:.1f} MB")
