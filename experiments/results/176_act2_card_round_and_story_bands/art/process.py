"""Turns 176's raw Act 2 card draws (art/act2_card_r1/raw/a2_card-<n>.png, 3:2) into webp
(175's process.py with this round's paths).

- Every kept candidate: art/act2_card_r1/web/a2_card-<n>.webp (center 16:9 crop, 1920 wide).
- The shipped card, web/src/assets/scenes/a2_card.webp, changes only once Matt has picked:
  picks.json here ({"a2_card": "<n>"}) ships that candidate. Without it (or with the key
  "current") the card stays scene_panels_r2's pick, which 175 shipped.

Candidates listed in cut.json (near-duplicates) are skipped. Run from anywhere; needs Pillow.
"""

import json
import pathlib

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
RAW = REPO / "art" / "act2_card_r1" / "raw"
WEB = REPO / "art" / "act2_card_r1" / "web"
SHIP = REPO / "web" / "src" / "assets" / "scenes"
WIDTH = 1920
QUALITY = 82

DRAWS = json.loads((HERE / "prompts.json").read_text(encoding="utf-8"))["draws"]
SLIDES = list(dict.fromkeys(k.rsplit("-", 1)[0] for k in DRAWS))
CUT_FILE = HERE / "cut.json"
CUT = set(json.loads(CUT_FILE.read_text(encoding="utf-8"))) if CUT_FILE.exists() else set()
PICKS_FILE = HERE / "picks.json"
PICKS = json.loads(PICKS_FILE.read_text(encoding="utf-8")) if PICKS_FILE.exists() else {}


def crop_16x9(im: Image.Image) -> Image.Image:
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def panel(src: pathlib.Path) -> Image.Image:
    im = crop_16x9(Image.open(src).convert("RGB"))
    return im.resize((WIDTH, WIDTH * 9 // 16), Image.LANCZOS)


def kept(slide: str) -> list[str]:
    """The slide's kept candidate keys, in order."""
    keys = []
    for p in sorted(RAW.glob(f"{slide}-*.png")):
        n = p.stem[len(slide) + 1:]
        if n.isdigit() and p.stem not in CUT:
            keys.append(n)
    return sorted(keys, key=int)


def main() -> None:
    WEB.mkdir(parents=True, exist_ok=True)
    for slide in SLIDES:
        keys = kept(slide)
        for n in keys:
            panel(RAW / f"{slide}-{n}.png").save(WEB / f"{slide}-{n}.webp", quality=QUALITY, method=6)
        pick = PICKS.get(slide)
        if pick in keys:
            (SHIP / f"{slide}.webp").write_bytes((WEB / f"{slide}-{pick}.webp").read_bytes())
            print(f"process: {slide}: {len(keys)} kept, ships {pick}")
        else:
            print(f"process: {slide}: {len(keys)} kept, shipped card unchanged")


if __name__ == "__main__":
    main()
