"""The round's reference pictures, from the shipped art into art/atlas_portrait_r1/refs/."""
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[4]
ASSETS = REPO / "web" / "src" / "assets"
OUT = REPO / "art" / "atlas_portrait_r1" / "refs"

OUT.mkdir(parents=True, exist_ok=True)
for src in (ASSETS / "adversaries" / "speculators.webp", ASSETS / "scenes" / "atlas_2.webp"):
    Image.open(src).convert("RGB").save(OUT / f"{src.stem}.png")
    print(OUT / f"{src.stem}.png")
