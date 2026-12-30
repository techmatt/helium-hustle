"""240: builds art/space_art/refs/panel_icons.png, the style reference every draw attaches: four of the game's
painted panel icons (web/src/assets/nav/*.webp, 96 px) side by side, upscaled 4x, on black.

    python experiments/results/240_space_art_round/make_refs.py
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
REFS = REPO / "art" / "space_art" / "refs"
ICONS = ["buildings", "research", "projects", "launch_pads"]
SIZE = 384

sheet = Image.new("RGB", (SIZE * len(ICONS), SIZE), (0, 0, 0))
for i, name in enumerate(ICONS):
    im = Image.open(REPO / "web" / "src" / "assets" / "nav" / f"{name}.webp").convert("RGBA")
    im = im.resize((SIZE, SIZE), Image.LANCZOS)
    sheet.paste(im, (i * SIZE, 0), im)
REFS.mkdir(parents=True, exist_ok=True)
sheet.save(REFS / "panel_icons.png")
print("wrote", REFS / "panel_icons.png")
