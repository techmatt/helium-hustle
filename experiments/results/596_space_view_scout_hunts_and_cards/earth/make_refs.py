"""596: the reference pictures for the turning Earth's map, into art/earth_map_r1/refs/:
layout.png, a flat world map (Natural Earth's 1:50m land, public domain; equirectangular,
stretched to 3:2) in rough colors to paint over, and earth.png, today's painted Earth.

    curl -sSfL -o <land.geojson> https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_50m_land.geojson
    python experiments/results/596_space_view_scout_hunts_and_cards/earth/make_refs.py <land.geojson>
"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "art" / "earth_map_r1" / "refs"
W, H, K = 1536, 1024, 2


def land_mask(path):
    im = Image.new("L", (W * K, H * K), 0)
    d = ImageDraw.Draw(im)
    pt = lambda p: ((p[0] + 180) / 360 * W * K, (90 - p[1]) / 180 * H * K)
    for f in json.loads(Path(path).read_text(encoding="utf8"))["features"]:
        g = f["geometry"]
        for poly in [g["coordinates"]] if g["type"] == "Polygon" else g["coordinates"]:
            d.polygon([pt(p) for p in poly[0]], fill=255)
            for hole in poly[1:]:
                d.polygon([pt(p) for p in hole], fill=0)
    return np.asarray(im.resize((W, H), Image.LANCZOS)) / 255.0


# (lon, lat, radius lon, radius lat, color): dry and high ground over the green.
DRY = [
    (10, 23, 32, 10, (201, 148, 88)), (45, 24, 16, 11, (201, 148, 88)), (62, 36, 14, 9, (190, 146, 90)),
    (88, 41, 22, 7, (190, 146, 90)), (88, 33, 14, 5, (170, 140, 104)), (133, -25, 15, 8, (196, 128, 74)),
    (-111, 35, 9, 9, (196, 150, 84)), (-70, -22, 5, 18, (178, 128, 78)), (20, -24, 8, 7, (190, 142, 86)),
    (45, 7, 8, 7, (186, 146, 88)), (-69, -44, 5, 8, (170, 138, 88)), (72, 27, 6, 4, (190, 146, 90)),
]


def main():
    land = land_mask(sys.argv[1])[..., None]
    lon = (np.arange(W) + 0.5) / W * 360 - 180
    lat = 90 - (np.arange(H) + 0.5) / H * 180
    lon, lat = np.meshgrid(lon, lat)
    sea = np.array([30, 78, 132.0]) * np.ones((H, W, 1))
    ground = np.array([86, 126, 52.0]) * np.ones((H, W, 1))
    north = np.clip((np.abs(lat) - 48) / 14, 0, 1)[..., None]
    ground = ground * (1 - north) + np.array([104, 118, 72.0]) * north
    for x, y, rx, ry, c in DRY:
        k = np.clip(1.6 - np.hypot((lon - x) / rx, (lat - y) / ry) * 1.2, 0, 1)[..., None]
        ground = ground * (1 - k) + np.array(c, float) * k
    ice = np.clip((lat - 71) / 4, 0, 1) + np.clip((-60 - lat) / 3, 0, 1)
    ice += np.clip(1.5 - np.hypot((lon + 42) / 17, (lat - 73) / 12) * 1.1, 0, 1)
    ice = np.clip(ice, 0, 1)[..., None]
    ground = ground * (1 - ice) + np.array([232, 236, 238.0]) * ice
    out = sea * (1 - land) + ground * land
    OUT.mkdir(parents=True, exist_ok=True)
    Image.fromarray(out.astype("uint8")).save(OUT / "layout.png")
    earth = Image.open(ROOT / "web/src/assets/space/earth.webp").convert("RGBA")
    back = Image.new("RGBA", earth.size, (0, 0, 0, 255))
    back.alpha_composite(earth)
    back.convert("RGB").save(OUT / "earth.png")


main()
