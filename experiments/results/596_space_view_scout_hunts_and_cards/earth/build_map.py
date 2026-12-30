"""596: the turning Earth's texture, web/src/assets/globe/earth_map.webp, from the picked draw
(art/earth_map_r1/raw/map-2.png: an equirectangular map stretched to 3:2): back to 2:1, its two
edges joined, and the last degrees round each pole smoothed (they pinch to a point on the sphere)
under a little sea ice. web/src/ui/earthGlobe.ts wraps it and adds every light.

    python experiments/results/596_space_view_scout_hunts_and_cards/earth/build_map.py [map-2]
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[4]
W, H = 2048, 1024
EDGE = 28  # columns each side blended into the other's


def main():
    draw = sys.argv[1] if len(sys.argv) > 1 else "map-2"
    im = Image.open(ROOT / f"art/earth_map_r1/raw/{draw}.png").convert("RGB").resize((W, H), Image.LANCZOS)
    a = np.asarray(im).astype(float)
    k = (0.5 * (1 - np.arange(EDGE) / EDGE))[None, :, None]
    left, right = a[:, :EDGE].copy(), a[:, ::-1][:, :EDGE].copy()
    a[:, :EDGE] = left * (1 - k) + right * k
    a[:, W - EDGE:] = (right * (1 - k) + left * k)[:, ::-1]
    lat = 90 - (np.arange(H) + 0.5) / H * 180
    pole = np.clip((np.abs(lat) - 80) / 8, 0, 1)[:, None, None]
    a = a * (1 - pole) + a.mean(axis=1, keepdims=True) * pole
    ice = (np.clip((lat - 76) / 10, 0, 1) ** 1.3 * 0.85)[:, None, None]
    a = a * (1 - ice) + np.array([226, 232, 236.0]) * ice
    out = ROOT / "web/src/assets/globe/earth_map.webp"
    out.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(np.clip(a, 0, 255).astype("uint8")).save(out, quality=86, method=6)
    print(out, out.stat().st_size)


main()
