"""Ships Dr. Quinn's scene panels (215): Matt's picks from picker quinn_scenes_r1.

Reads art/quinn_scenes_r1/raw/<slide>-<n>.png (3:2, 1536x1024, drawn by 212) for each pick in
picks.json (a pick "<round>:<n>" reads art/<round>/raw/<slide>-<n>.png: s2_3 from
quinn_scenes_r3, Matt's Dec 2 pick, shipped by 219) and writes web/src/assets/scenes/<slide>.webp: the center 16:9 crop, 1920 wide,
webp quality 82 (172's recipe, experiments/results/172_act_scenes_prototype/art/process.py).
Scene 2's last slide reuses Act 1's a1_1.webp and the short form of Scene 3 reuses s3_2, so
neither has a file of its own. Run from anywhere; needs Pillow. Arguments, if any, name the
slides to ship (default: every pick).
"""

import json
import pathlib
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "quinn_scenes_r1" / "raw"
SHIP = REPO / "web" / "src" / "assets" / "scenes"
WIDTH = 1920
QUALITY = 82


def crop_16x9(im: Image.Image) -> Image.Image:
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def source(slide: str, n: int | str) -> pathlib.Path:
    """A pick's draw: candidate n of round r1, or "<round>:<n>" of another round."""
    if isinstance(n, str):
        rnd, k = n.split(":")
        return REPO / "art" / rnd / "raw" / f"{slide}-{k}.png"
    return RAW / f"{slide}-{n}.png"


def main() -> None:
    picks = {k: v for k, v in json.loads((HERE / "picks.json").read_text(encoding="utf-8")).items() if not k.startswith("_")}
    only = set(sys.argv[1:])
    if only - picks.keys():
        raise SystemExit(f"no pick for {sorted(only - picks.keys())}")
    sources = {slide: source(slide, n) for slide, n in picks.items() if not only or slide in only}
    missing = [str(p) for p in sources.values() if not p.exists()]
    if missing:
        raise SystemExit(f"missing draws: {missing}")
    for slide, src in sources.items():
        im = crop_16x9(Image.open(src).convert("RGB")).resize((WIDTH, WIDTH * 9 // 16), Image.LANCZOS)
        out = SHIP / f"{slide}.webp"
        im.save(out, "WEBP", quality=QUALITY, method=6)
        print(f"{src.name} -> {out.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main()
