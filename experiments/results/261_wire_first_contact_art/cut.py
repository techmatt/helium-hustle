"""261: ships Matt's picks from first_contact_art_r1 and _r2 (both picked Dec 5, 2026).

    python experiments/results/261_wire_first_contact_art/cut.py

Scenes: each raw draw (3:2, 1536x1024) gets the center 16:9 crop, 1920 wide, webp quality 82
(215's recipe, experiments/results/215_quinn_scenes_wiring/process.py), written as
`web/src/assets/scenes/<stem>.webp`. Sprites: each raw draw goes through 240's compose.py
`cutout()` (black keyed out), scaled so its longest side is twice the Space screen's
display size (`SHOWN` in web/src/ui/spaceDraw.ts), written as
`web/src/assets/space/<id>.webp` (241's recipe, 241_space_view_rework/cut_sprites.py,
whose earlier swarm picks these replace; the Resonator keeps its 241 sprite). Round 1's
picker folder was emptied when it retired; its picks are read from the raw draws they were
cropped from. Also writes `out/261_wire_first_contact_art/sprites_sheet.png` (every sprite
at its display size on dark space) to check the cut. Needs Pillow, numpy, scipy.
"""
import importlib.util
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
R1 = REPO / "art" / "first_contact_art_r1" / "raw"
R2 = REPO / "art" / "first_contact_art_r2" / "raw"
SCENES = REPO / "web" / "src" / "assets" / "scenes"
SPACE = REPO / "web" / "src" / "assets" / "space"
SHEET = REPO / "out" / "261_wire_first_contact_art" / "sprites_sheet.png"

_spec = importlib.util.spec_from_file_location(
    "compose240", REPO / "experiments" / "results" / "240_space_art_round" / "compose.py")
c240 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(c240)

# Scene panel stem -> raw draw.
SCENE_PICKS = {
    "sc_1": R1 / "sc_1-1.png",
    "sc_2": R1 / "sc_2-2.png",
    "sc_3": R2 / "sc_3-4.png",
    "sc_4": R1 / "sc_4-3.png",
    "fk_1": R1 / "fk_1-1.png",
    "fk_2": R1 / "fk_2-2.png",
    "countdown": R1 / "countdown-2.png",
    "sc_return": R1 / "sc_return-3.png",
    "sc_wave": R1 / "sc_wave-2.png",
}
# Sprite id -> (raw draw, display size: spaceDraw.ts `SHOWN`; AEGIS twice the Dreadnought's 170).
SPRITE_PICKS = {
    "scout": (R1 / "scout-d.png", 56),
    "surveyor": (R1 / "surveyor-b.png", 84),
    "drone": (R2 / "drone-a.png", 36),
    "lancer": (R2 / "lancer-c.png", 64),
    "aegis": (R2 / "aegis-d.png", 340),
}
WIDTH = 1920
QUALITY = 82
SCALE = 2


def crop_16x9(im):
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def main():
    missing = [str(p) for p in [*SCENE_PICKS.values(), *(r for r, _ in SPRITE_PICKS.values())] if not p.exists()]
    if missing:
        raise SystemExit(f"missing draws: {missing}")
    for stem, raw in SCENE_PICKS.items():
        im = crop_16x9(Image.open(raw).convert("RGB")).resize((WIDTH, WIDTH * 9 // 16), Image.LANCZOS)
        out = SCENES / f"{stem}.webp"
        im.save(out, "WEBP", quality=QUALITY, method=6)
        print(f"{stem}: {raw.name} -> {out.relative_to(REPO)} {out.stat().st_size // 1024} KB")
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    shown = []
    for sid, (raw, display) in SPRITE_PICKS.items():
        cut = c240.cutout(raw)
        sprite = c240.fit(cut, display * SCALE)
        out = SPACE / f"{sid}.webp"
        sprite.save(out, "WEBP", quality=88, method=6)
        print(f"{sid}: {raw.name} -> {out.relative_to(REPO)} {sprite.size} {out.stat().st_size // 1024} KB")
        shown.append(c240.fit(cut, display))
    shown.append(c240.fit(Image.open(SPACE / "dreadnought.webp").convert("RGBA"), 170))
    pad = c240.PAD
    w = sum(s.size[0] for s in shown) + pad * (len(shown) + 1)
    h = max(s.size[1] for s in shown) + 2 * pad
    sheet = c240.starfield(w, h, 261)
    x = pad
    for s in shown:
        sheet.paste(s, (x, (h - s.size[1]) // 2), s)
        x += s.size[0] + pad
    sheet.save(SHEET)
    print(f"sheet (last: the Dreadnought for scale): {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
