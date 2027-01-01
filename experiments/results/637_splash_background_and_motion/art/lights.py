"""The splash screen's painting and its light patches, from art/splash_sky_r1/final/faintband.png
(641: 637's painting, splash_background_r2's `behind`, with 639's sky).

    python experiments/results/637_splash_background_and_motion/art/lights.py

Writes web/src/assets/splash/behind.webp and light_<id>.webp: each light's own place in the
painting with its glow turned down, its edges feathered to nothing. Laid over the painting and
faded in, a patch dims that light; absent, the light is as painted. Prints each patch's box in
percent of the painting, for web/src/ui/splashScene.ts.
"""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, maximum_filter

REPO = Path(__file__).resolve().parents[4]
SRC = REPO / "art/splash_sky_r1/final/faintband.png"
OUT = REPO / "web/src/assets/splash"
KEEP = (0.5, 0.36, 0.25)  # red, green and blue left in a patch: a light at full fade

# id: (x0, y0, x1, y1) of the light itself, in the 2560 x 1440 painting; the patch adds a margin
LIGHTS = {
    "habitat1": (1221, 1167, 1262, 1193),
    "habitat2": (1283, 1164, 1324, 1191),
    "habitat3": (1343, 1161, 1382, 1187),
    "habitat4": (1465, 1155, 1502, 1181),
    "refinery1": (2010, 1064, 2050, 1089),
    "refinery2": (2054, 1064, 2093, 1089),
    "pad1": (1562, 1112, 1582, 1138),
    "pad2": (1664, 1089, 1684, 1115),
    "pad3": (1882, 1109, 1902, 1135),
    "pad4": (1823, 1141, 1842, 1162),
    "beacon": (2234, 774, 2264, 812),
}


def margin(key):
    return {"beacon": 40, "pad4": 9}.get(key, 24 if key.startswith("pad") else 8)


def patch(a, key, box):
    lamp = not key.startswith(("habitat", "refinery"))
    m = margin(key)
    x0, y0, x1, y1 = box[0] - m, box[1] - m, box[2] + m, box[3] + m
    p = a[y0:y1, x0:x1]
    h, w = p.shape[:2]
    # the light is what is amber (red well over blue), its white-hot centers filled in
    lit = gaussian_filter(maximum_filter(np.clip((p[..., 0] - p[..., 2] - 25) / 60, 0, 1), 7), 1.5)
    yy, xx = np.mgrid[0:h, 0:w]
    if lamp:  # round, its glow with it
        r = np.hypot((xx - (w - 1) / 2) / (w / 2), (yy - (h - 1) / 2) / (h / 2))
        alpha = np.clip((1 - r) / 0.45, 0, 1)
        ground = np.median(np.concatenate([p[0], p[-1], p[:, 0], p[:, -1]]), axis=0)
    else:
        edge = np.minimum.reduce([xx, yy, w - 1 - xx, h - 1 - yy])
        alpha = np.clip(edge / (m * 0.8), 0, 1) * lit
        ground = np.zeros(3)
    alpha = alpha * alpha * (3 - 2 * alpha)
    # turned down, and redder as it goes, as a lamp is
    target = np.minimum(p, ground + np.maximum(p - ground, 0) * np.array(KEEP))
    rgba = np.dstack([target, alpha * 255])
    im = Image.fromarray(np.clip(rgba + 0.5, 0, 255).astype(np.uint8), "RGBA")
    im.save(OUT / f"light_{key}.webp", quality=95, method=6, exact=True)
    H, W = a.shape[:2]
    print(f"{key}: [{100 * x0 / W:.3f}, {100 * y0 / H:.3f}, {100 * w / W:.3f}]")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    im = Image.open(SRC).convert("RGB")
    im.save(OUT / "behind.webp", quality=90, method=6)
    print("behind.webp", (OUT / "behind.webp").stat().st_size)
    a = np.asarray(im, dtype=np.float32)
    for key, box in LIGHTS.items():
        patch(a, key, box)


if __name__ == "__main__":
    main()
