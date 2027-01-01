"""The kept candidates at the size a portrait ships, like speculators.webp: 384 px square WebP.

python experiments/results/647_atlas_portrait_art_r1/art/portraits.py
art/atlas_portrait_r1/raw/atlas-<key>.png -> out/647_atlas_portrait_art_r1/webp/<key>.webp, for each
option of captions.json but `current`. The item that wires the pick can run it for the file to ship.
"""
import json
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OUT = REPO / "out" / "647_atlas_portrait_art_r1" / "webp"

OUT.mkdir(parents=True, exist_ok=True)
for key in json.loads((HERE / "captions.json").read_text(encoding="utf-8"))["options"]:
    if key == "current":
        continue
    im = Image.open(REPO / "art" / "atlas_portrait_r1" / "raw" / f"atlas-{key}.png").convert("RGB")
    assert im.width == im.height, f"{key}: {im.size}"
    file = OUT / f"{key}.webp"
    im.resize((384, 384), Image.LANCZOS).save(file, quality=88, method=6)
    print(file.name, file.stat().st_size)
