"""356: copies the round's reference picture into art/first_fall_swarm_r1/refs/.

Run from the repo root: python experiments/results/356_first_fall_swarm_art_r1/copy_refs.py
Source: the shipped slide s2_2's original, art/quinn_scenes_r1/raw/s2_2-1.png (Matt's pick in
215's picks.json; web/src/assets/scenes/s2_2.webp is the game's copy, used if the original is gone).
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
S = REPO / "art" / "first_fall_swarm_r1" / "refs"
S.mkdir(parents=True, exist_ok=True)

src = REPO / "art" / "quinn_scenes_r1" / "raw" / "s2_2-1.png"
if not src.exists():
    src = REPO / "web" / "src" / "assets" / "scenes" / "s2_2.webp"
im = Image.open(src).convert("RGB")
im.thumbnail((1280, 1280), Image.LANCZOS)
im.save(S / "s2_2.jpg", quality=88)

for f in sorted(S.iterdir()):
    print(f.relative_to(REPO), Image.open(f).size, f.stat().st_size // 1024, "KB")
