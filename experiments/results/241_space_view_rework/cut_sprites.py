"""241: cuts Matt's picked Space view art into the page's sprites.

    python experiments/results/241_space_view_rework/cut_sprites.py

Picks: `space_art` (240) for Earth, the Moon and Earth's 8 ships; `swarm_art` (244) for the
swarm's 5 types (they replace `space_art`'s swarm rows). Each raw draw (the shared `art/`
folder) goes through 240's compose.py `cutout()` (black keyed out, soft, cropped to its
bounds), is scaled so its longest side is twice 240's display size (crisp on a 2x screen),
and is written as `web/src/assets/space/<id>.webp` (alpha kept). Also writes
`out/241_space_view_rework/sprites_sheet.png`, every sprite at 240's display size on the
battle's dark space, to check the cut. Needs Pillow, numpy, scipy.

Since 261 the Scout, Surveyor, Drone and Lancer (and AEGIS) are the crystal picks cut by
experiments/results/261_wire_first_contact_art/cut.py: rerun that after this one.
"""
import importlib.util
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
SPACE = REPO / "art" / "space_art" / "raw"
SWARM = REPO / "art" / "swarm_art" / "raw"
DEST = REPO / "web" / "src" / "assets" / "space"
SHEET = REPO / "out" / "241_space_view_rework" / "sprites_sheet.png"

_spec = importlib.util.spec_from_file_location(
    "compose240", REPO / "experiments" / "results" / "240_space_art_round" / "compose.py")
c240 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(c240)

# Matt's picks (saved 3:47pm and 4:01pm, 2026-12-04): sprite id -> raw draw.
PICKS = {
    "earth": SPACE / "earth-4.png",
    "moon": SPACE / "moon-3.png",
    "picket": SPACE / "picket-a.png",
    "cutter": SPACE / "cutter-c.png",
    "hornet": SPACE / "hornet-b.png",
    "tender": SPACE / "tender-a.png",
    "ranger": SPACE / "ranger-a.png",
    "carrier": SPACE / "carrier-c.png",
    "dreadnought": SPACE / "dreadnought-b.png",
    "ark": SPACE / "ark-a.png",
    "drone": SWARM / "drone-b.png",
    "lancer": SWARM / "lancer-d.png",
    "mothership": SWARM / "mothership-b.png",
    "scout": SWARM / "scout-a.png",
    "surveyor": SWARM / "surveyor-b.png",
}
SCALE = 2


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    shown = []
    for sid, raw in PICKS.items():
        cut = c240.cutout(raw)
        size = c240.DISPLAY[sid] * SCALE
        sprite = c240.fit(cut, size)
        out = DEST / f"{sid}.webp"
        sprite.save(out, "WEBP", quality=88, method=6)
        print(f"{sid}: {raw.name} -> {out.relative_to(REPO)} {sprite.size} {out.stat().st_size // 1024} KB")
        shown.append(c240.fit(cut, c240.DISPLAY[sid]))
    pad = c240.PAD
    w = sum(s.size[0] for s in shown) + pad * (len(shown) + 1)
    h = max(s.size[1] for s in shown) + 2 * pad
    sheet = c240.starfield(w, h, 241)
    x = pad
    for s in shown:
        sheet.paste(s, (x, (h - s.size[1]) // 2), s)
        x += s.size[0] + pad
    sheet.save(SHEET)
    print(f"sheet: {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
