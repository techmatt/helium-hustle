"""240: builds the `space_art` picker from art/space_art/raw/<row>-<key>.png.

    python experiments/results/240_space_art_round/compose.py

Each draw is on flat black; the black connected to the picture's border, and any enclosed dark
region of HOLE pixels or more (space seen through a gap), is keyed out (soft: alpha rises with
brightness up to KEY, color un-darkened to match, so glows keep their tails). The
cut-out is cropped to its bounds and scaled so its longest side is the row's display size,
then laid on a dark starfield (the battle canvas's #04060c). Rows whose display size is under
CLOSE also get a close-up at CLOSE px on the left; the display-size copy is always on the
right. Writes art/pickers/space_art/manifest.json, one PNG per option and six family lineups
(every Earth ship, every swarm type, one per treatment) beside it. Needs Pillow, numpy, scipy.
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "space_art" / "raw"
OUT = REPO / "art" / "pickers" / "space_art"
KEY = 40
HOLE = 1500
CLOSE = 256
PAD = 28
BG = (4, 6, 12)

# Display sizes (px, the longest side) this round assumes for the Space view's fixed framing:
# Earth large in frame, the Moon beside it, ships "shown big" (240's prompt).
DISPLAY = {
    "earth": 480, "moon": 150,
    "picket": 72, "cutter": 72, "hornet": 72, "tender": 72, "ranger": 80,
    "carrier": 150, "dreadnought": 170, "ark": 160,
    "drone": 36, "lancer": 64, "mothership": 280, "scout": 56, "surveyor": 84,
}


def cutout(path):
    im = Image.open(path).convert("RGB")
    a = np.asarray(im).astype(np.int32)
    mx = a.max(axis=2)
    dark = mx < KEY
    lab, count = ndimage.label(dark)
    border = set(np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))) - {0}
    # Space seen through a gap (the Ark's ring, a drydock frame) is black too, but enclosed:
    # a dark region of at least HOLE pixels is keyed as well; smaller ones are painted shadow.
    sizes = ndimage.sum_labels(dark, lab, index=np.arange(1, count + 1))
    holes = {i + 1 for i, s in enumerate(sizes) if s >= HOLE}
    bg = np.isin(lab, list(border | holes))
    alpha = np.where(bg, (mx * 255 // KEY).clip(0, 255), 255).astype(np.uint8)
    # Drawn on black, a keyed pixel's color is its true color times its alpha: undo that so
    # glow tails keep their brightness over any background.
    rgb = np.asarray(im).astype(np.int32)
    a = np.maximum(alpha, 1)[..., None].astype(np.int32)
    rgb = np.where(bg[..., None], (rgb * 255 // a).clip(0, 255), rgb).astype(np.uint8)
    rgba = np.dstack([rgb, alpha])
    out = Image.fromarray(rgba, "RGBA")
    ys, xs = np.nonzero(alpha > 24)
    return out.crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))


def fit(im, size):
    w, h = im.size
    s = size / max(w, h)
    return im.resize((max(1, round(w * s)), max(1, round(h * s))), Image.LANCZOS)


def starfield(w, h, seed):
    rng = np.random.default_rng(seed)
    bg = Image.new("RGB", (w, h), BG)
    px = bg.load()
    for _ in range(w * h // 900):
        x, y = int(rng.integers(0, w)), int(rng.integers(0, h))
        v = int(rng.integers(60, 200))
        px[x, y] = (v, v, min(255, v + 25))
    return bg


def option_image(row, sprite, seed):
    d = DISPLAY[row]
    shown = fit(sprite, d)
    parts = []
    if d < CLOSE:
        parts.append(fit(sprite, CLOSE))
    parts.append(shown)
    h = max(p.size[1] for p in parts) + 2 * PAD
    h = max(h, CLOSE + 2 * PAD) if d < CLOSE else h
    w = sum(p.size[0] for p in parts) + PAD * (len(parts) + 1)
    canvas = starfield(w, h, seed)
    x = PAD
    for p in parts:
        canvas.paste(p, (x, (h - p.size[1]) // 2), p)
        x += p.size[0] + PAD
    return canvas


def lineup(rows, key, seed):
    sprites = [fit(cutout(RAW / f"{r}-{key}.png"), DISPLAY[r]) for r in rows]
    h = max(s.size[1] for s in sprites) + 2 * PAD
    w = sum(s.size[0] for s in sprites) + PAD * (len(sprites) + 1)
    canvas = starfield(w, h, seed)
    x = PAD
    for s in sprites:
        canvas.paste(s, (x, (h - s.size[1]) // 2), s)
        x += s.size[0] + PAD
    return canvas


def main():
    labels = json.loads((HERE / "labels.json").read_text(encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    missing = []
    for n, r in enumerate(labels["rows"]):
        d = DISPLAY[r["id"]]
        note = f"At display size ({d} px across), on the battle's dark space." + (
            f" Left: a {CLOSE} px close-up; right: display size." if d < CLOSE else "")
        opts = []
        for m, (key, label) in enumerate(r["options"].items()):
            src = RAW / f"{r['id']}-{key}.png"
            if not src.exists():
                missing.append(src.name)
                continue
            name = f"{r['id']}-{key}.png"
            option_image(r["id"], cutout(src), n * 10 + m).save(OUT / name)
            opts.append({"key": key, "image": name, "label": label})
        rows.append({"id": r["id"], "label": r["label"], "note": note, "options": opts})
    ships = ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"]
    swarm = ["drone", "lancer", "scout", "surveyor", "mothership"]
    for key in "abc":
        for name, group in (("earth_fleet", ships), ("swarm", swarm)):
            if all((RAW / f"{r}-{key}.png").exists() for r in group):
                lineup(group, key, 99).save(OUT / f"lineup_{name}_{key}.png")
    manifest = {
        "name": "space_art",
        "title": "Space view art, round 1: Earth, the Moon, Earth's ships, the swarm",
        "intro": (
            "Painted art for the Space (battle) view, every option at the display size this round assumes "
            "for the view's one fixed, close framing (Earth large, the Moon to one side, ships shown big): "
            "Earth 480 px across, the Moon 150, small ships 72-80 px long, big ships 150-170, swarm 36-84 "
            "and the mothership 280. Ships face right, as the battle draws them. Earth and the Moon are painted "
            "in the panel icons' style. Earth's ship rows share three treatments (A white hull with orange trim, "
            "B gunmetal with a stripe in the type's battle color, C warm titanium with amber lights) and the swarm "
            "rows three glows (A crimson, B cyan, the swarm's adversary color, C violet-magenta): pick one column "
            "for a uniform family or mix per type. lineup_earth_fleet_<a|b|c>.png and lineup_swarm_<a|b|c>.png in "
            "this folder show each family side by side. Images only: wiring the picks into the view is a later item."
        ),
        "rows": rows,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{sum(len(r['options']) for r in rows)} options in {len(rows)} rows -> {OUT}")
    if missing:
        print("missing:", " ".join(missing))


if __name__ == "__main__":
    main()
