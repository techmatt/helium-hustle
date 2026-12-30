"""303: copies the round's reference pictures into art/act2_pictures_r2/refs/.

Run from the repo root: python experiments/results/303_art_armada_redraw/copy_refs.py
The style picture and the Dreadnought come from 301's refs (its copy_refs.py); the Carrier is cut from the
shipped sprite the same way (on black, as the game shows it in space). No fleet sheet: a sheet of
five classes side by side invites rows of ships, which this round must not draw.
"""
import shutil
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
R301 = REPO / "art" / "act2_pictures_r1" / "refs"
Q = REPO / "art" / "act2_pictures_r2" / "refs"
Q.mkdir(parents=True, exist_ok=True)

for name in ("quest_style.jpg", "dreadnought.png"):
    shutil.copy(R301 / name, Q / name)

im = Image.open(REPO / "web" / "src" / "assets" / "space" / "carrier.webp").convert("RGBA")
bg = Image.new("RGBA", im.size, (0, 0, 0, 255))
bg.alpha_composite(im)
bg = bg.convert("RGB")
bg.thumbnail((1280, 1280), Image.LANCZOS)
bg.save(Q / "carrier.png")

for f in sorted(Q.iterdir()):
    print(f.relative_to(REPO), Image.open(f).size, f.stat().st_size // 1024, "KB")
