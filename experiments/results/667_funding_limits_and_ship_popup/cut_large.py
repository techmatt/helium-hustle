"""667: the same paintings as the Space screen's, cut larger for a finished ship's popup.

    python experiments/results/667_funding_limits_and_ship_popup/cut_large.py

The Space screen's sprites are twice their size on its field (a light ship 144 px), too small for a
popup that draws one ship across half its width. No new art: each raw draw is the one 241's
cut_sprites.py (the six ships, the Moon) or 261's cut.py (AEGIS) picked, cut out the same way, and
written as `web/src/assets/space/large/<id>.webp`. Needs Pillow, numpy, scipy.
"""
import importlib.util
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
DEST = REPO / "web" / "src" / "assets" / "space" / "large"


def module(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


c241 = module(HERE.parent / "241_space_view_rework" / "cut_sprites.py", "cut241")
c261 = module(HERE.parent / "261_wire_first_contact_art" / "cut.py", "cut261")
SHIPS = ["tender", "hornet", "cutter", "dreadnought", "ranger", "carrier"]
# Longest side, px.
SHIP, AEGIS, MOON = 840, 1040, 1400


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    picks = {s: (c241.PICKS[s], SHIP) for s in SHIPS}
    picks["aegis"] = (c261.SPRITE_PICKS["aegis"][0], AEGIS)
    picks["moon"] = (c241.PICKS["moon"], MOON)
    for sid, (raw, size) in picks.items():
        cut = c241.c240.cutout(raw)
        sprite = c241.c240.fit(cut, min(size, max(cut.size)))
        out = DEST / f"{sid}.webp"
        sprite.save(out, "WEBP", quality=84, method=6)
        print(f"{sid}: {raw.name} {cut.size} -> {sprite.size} {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
