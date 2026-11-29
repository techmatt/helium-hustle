"""157: ships Matt's round-2 ideology pick (picker ideology_art_r2, item 156) into the Ideologies
view's emblem slot. Only Nationalist changed (`interceptors`); Rationalist stayed at "current"
and Humanist was not in the round, so their webp files are left as they are.

The square original art/ideology_art_r2/raw/nat-<key>.png is center-cropped to 4:5 and resized
to 320x400 (2x the 160 px slot), saved as web/src/assets/ideology/<axis>.webp at WebP quality 88,
the same recipe as 119's emblems.py. Run from anywhere (Python with Pillow and WebP).
"""

import pathlib

from PIL import Image

REPO = pathlib.Path(__file__).resolve().parents[3]
SRC = REPO / "art" / "ideology_art_r2" / "raw"
WEB = REPO / "web" / "src" / "assets" / "ideology"

# axis -> source file (Matt's picks, saved 5:08pm 2026-11-28).
PICKS = {"nationalist": "nat-interceptors.png"}
SIZE = (320, 400)


def main():
    plan = []
    for axis, name in PICKS.items():
        src = SRC / name
        if not src.exists():
            raise SystemExit(f"emblems: {src} missing")
        im = Image.open(src).convert("RGB")
        w, h = im.size
        if w != h:
            raise SystemExit(f"emblems: {src} is {im.size}, not square")
        cw = w * 4 // 5
        left = (w - cw) // 2
        plan.append((axis, im.crop((left, 0, left + cw, h)).resize(SIZE, Image.LANCZOS)))
    for axis, im in plan:
        out = WEB / f"{axis}.webp"
        im.save(out, "WEBP", quality=88, method=6)
        print(f"emblems: {out.name} {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
