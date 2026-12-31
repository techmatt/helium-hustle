"""Puts round splash_background_r1's reference pictures in art/splash_background_r1/refs/.

    python experiments/results/631_splash_background_art_r1/art/refs.py

base.png: the left of the retirement slide (a1_retire), cut before its excavator, so none is copied.
dusk.png: Act 1's title card, for its darkness and raking light.
The repaints' refs, <key>_1.png and <key>_2.png, are copies of raw/bg-<key>.try1.png and .try2.png.
"""
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[4]
SCENES = REPO / "web/src/assets/scenes"
OUT = REPO / "art/splash_background_r1/refs"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    base = Image.open(SCENES / "a1_retire.webp").convert("RGB")
    base.crop((0, 0, 800, 900)).save(OUT / "base.png")
    Image.open(SCENES / "a1_card.webp").convert("RGB").save(OUT / "dusk.png")


if __name__ == "__main__":
    main()
