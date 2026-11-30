"""Turns 175's raw scene panel draws (art/scene_panels_r2/raw/<slide>-<n>.png, 3:2) into webp
(172's process.py with round 2's paths).

- Every kept candidate: art/scene_panels_r2/web/<slide>-<n>.webp (center 16:9 crop, 1920 wide).
- Each slide's shipped panel: web/src/assets/scenes/<slide>.webp, Matt's pick from the picker
  (picks.json, once he has picked), else candidate 1, or the lowest numbered kept candidate when
  1 is missing. Only this round's slides are touched.

Candidates listed in CUT (near-duplicates) are skipped. Run from anywhere; needs Pillow.
"""

import json
import pathlib

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
RAW = REPO / "art" / "scene_panels_r2" / "raw"
WEB = REPO / "art" / "scene_panels_r2" / "web"
SHIP = REPO / "web" / "src" / "assets" / "scenes"
WIDTH = 1920
QUALITY = 82

DRAWS = json.loads((HERE / "prompts.json").read_text(encoding="utf-8"))["draws"]
SLIDES = list(dict.fromkeys(k.rsplit("-", 1)[0] for k in DRAWS))
CUT = set(json.loads((HERE / "cut.json").read_text(encoding="utf-8")))
PICKS_FILE = HERE / "picks.json"
PICKS = json.loads(PICKS_FILE.read_text(encoding="utf-8")) if PICKS_FILE.exists() else {}
# Slides whose shipped file a later round owns: a2_card is 176's act2_card_r1
# (../../176_act2_card_round_and_story_bands/art/process.py), so a rerun here never undoes it.
OWNED_LATER = {"a2_card"}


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
    SHIP.mkdir(parents=True, exist_ok=True)
    for slide in SLIDES:
        if slide in OWNED_LATER:
            print(f"process: {slide}: shipped by a later round, skipped")
            continue
        keys = kept(slide)
        for n in keys:
            panel(RAW / f"{slide}-{n}.png").save(WEB / f"{slide}-{n}.webp", quality=QUALITY, method=6)
        if keys:
            ship = PICKS[slide] if PICKS.get(slide) in keys else keys[0]
            (SHIP / f"{slide}.webp").write_bytes((WEB / f"{slide}-{ship}.webp").read_bytes())
            print(f"process: {slide}: {len(keys)} kept, ships {ship}")
        else:
            print(f"process: {slide}: no draw, nothing shipped")


if __name__ == "__main__":
    main()
