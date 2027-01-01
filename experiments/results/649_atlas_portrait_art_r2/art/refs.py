"""The round's two reference pictures, into art/atlas_portrait_r2/refs/: slide atlas_2's full-size
original (313's draw `crater`, before the wiring's fade) and its core cropped close."""
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[4]
OUT = REPO / "art" / "atlas_portrait_r2" / "refs"

OUT.mkdir(parents=True, exist_ok=True)
slide = Image.open(REPO / "art" / "atlas_slides_r1" / "raw" / "atlas_2-crater.png").convert("RGB")
slide.save(OUT / "atlas_2.png")
slide.crop((470, 170, 1110, 810)).resize((1280, 1280), Image.LANCZOS).save(OUT / "atlas_2_core.png")
print(OUT)
