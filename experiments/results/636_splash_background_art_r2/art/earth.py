"""Resizes what the image tool would not in three of round splash_background_r2's draws.

    python experiments/results/636_splash_background_art_r2/art/earth.py

`left` and `front`: their Earths came at 27 and 28% of the frame's height however asked (plain's is
21.5%). Each hangs whole on plain black sky, so the box round it is cut out, scaled and set back.
`behind`: its habitat began at 38% of the width, inside the left 40% kept for the menu, so the whole
picture is shrunk toward its lower right corner; black sky fills the top, and the
leftmost hills and ground are stretched sideways to reach the left edge.
Reads refs/<key>_big.png (the tool's last draw, copied there on the first run) and writes
raw/bg-<key>.png; run finish.py after it. A later redraw of one needs its _big.png deleted first.
"""
import shutil
from pathlib import Path

import numpy as np
from PIL import Image

ROUND = Path(__file__).resolve().parents[4] / "art/splash_background_r2"
# key: the box round the Earth (above the hills, clear of every star), its scale, where its middle goes
EARTHS = {
    "left": ((966, 190, 1246, 468), 0.87, (1106, 310)),
    "front": ((1174, 132, 1468, 420), 0.84, (1330, 262)),
}
# key: the whole picture's scale, and a height (after scaling) above which the left strip is all sky
SCENES = {"behind": (0.95, 600)}
STRETCH = 450  # the width of hills and ground stretched to fill the left strip


def source(key):
    raw, src = ROUND / f"raw/bg-{key}.png", ROUND / f"refs/{key}_big.png"
    if not src.exists():
        shutil.copyfile(raw, src)
    return Image.open(src).convert("RGB"), raw


def shrink_earth(key, box, scale, center):
    im, raw = source(key)
    a = np.asarray(im).copy()
    x0, y0, x1, y1 = box
    edge = np.concatenate([a[y0, x0:x1], a[y1 - 1, x0:x1], a[y0:y1, x0], a[y0:y1, x1 - 1]])
    assert edge.max() < 16, f"{key}: the box cuts something (brightest edge pixel {edge.max()})"
    earth = np.asarray(im.crop(box).resize((round((x1 - x0) * scale), round((y1 - y0) * scale)), Image.LANCZOS))
    a[y0:y1, x0:x1] = np.median(edge, axis=0)
    left, top = center[0] - earth.shape[1] // 2, center[1] - earth.shape[0] // 2
    a[top : top + earth.shape[0], left : left + earth.shape[1]] = earth
    Image.fromarray(a).save(raw)


def shrink_scene(key, scale, sky):
    im, raw = source(key)
    w, h = im.size
    small = np.asarray(im.resize((round(w * scale), round(h * scale)), Image.LANCZOS))
    left, top = w - small.shape[1], h - small.shape[0]
    a = np.empty((h, w, 3), dtype=np.uint8)
    a[:] = np.median(small[: small.shape[0] // 4], axis=(0, 1))
    a[top:, left:] = small
    wide = Image.fromarray(a[sky:, left : left + STRETCH].copy())
    a[sky:, : left + STRETCH] = np.asarray(wide.resize((left + STRETCH, h - sky), Image.LANCZOS))
    Image.fromarray(a).save(raw)


if __name__ == "__main__":
    for key, spec in EARTHS.items():
        shrink_earth(key, *spec)
    for key, spec in SCENES.items():
        shrink_scene(key, *spec)
