"""313: copies the round's reference pictures into art/atlas_slides_r1/refs/.

Run from the repo root: python experiments/results/313_art_atlas_slides/copy_refs.py
Sources are shipped slides in web/src/assets/scenes/: a1_2 (HELIOS's lunar base) and a1_3
(HELIOS's first rack), as 301 used them.
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
SCENES = REPO / "web" / "src" / "assets" / "scenes"
S = REPO / "art" / "atlas_slides_r1" / "refs"
S.mkdir(parents=True, exist_ok=True)

for k in ("a1_2", "a1_3"):
    src = SCENES / f"{k}.webp"
    assert src.exists(), src
    im = Image.open(src).convert("RGB")
    im.thumbnail((1280, 1280), Image.LANCZOS)
    im.save(S / f"{k}.jpg", quality=88)

for f in sorted(S.iterdir()):
    print(f.relative_to(REPO), Image.open(f).size, f.stat().st_size // 1024, "KB")
