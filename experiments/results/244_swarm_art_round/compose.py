"""244: builds the `swarm_art` picker from art/swarm_art/raw/<row>-<key>.png.

    python experiments/results/244_swarm_art_round/compose.py

240's pipeline (its compose.py's keying, display sizes and starfield, imported, not copied), plus
Earth's picked Hornet (art/space_art/raw/hornet-b.png, `space_art` row hornet, key b) beside
every option at its own display size, so the contrast with Earth's fleet shows at a glance.
Each option image: a CLOSE px close-up on the left (rows under CLOSE), then the swarm craft at
display size, then a faint divider and the Hornet at its display size. Writes
art/pickers/swarm_art/manifest.json, one PNG per option, and one lineup per key (a-d, the
concepts are per type, so a lineup is a mix, not a family). Needs Pillow, numpy, scipy.
"""
import importlib.util
import json
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "swarm_art" / "raw"
OUT = REPO / "art" / "pickers" / "swarm_art"
HORNET = REPO / "art" / "space_art" / "raw" / "hornet-b.png"

_spec = importlib.util.spec_from_file_location(
    "compose240", REPO / "experiments" / "results" / "240_space_art_round" / "compose.py")
c240 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(c240)
cutout, fit, starfield = c240.cutout, c240.fit, c240.starfield
DISPLAY, CLOSE, PAD = c240.DISPLAY, c240.CLOSE, c240.PAD
ORDER = ["drone", "lancer", "mothership", "scout", "surveyor"]


def option_image(row, sprite, hornet, seed):
    d = DISPLAY[row]
    parts = []
    if d < CLOSE:
        parts.append(fit(sprite, CLOSE))
    parts.append(fit(sprite, d))
    h = max(max(p.size[1] for p in parts), CLOSE if d < CLOSE else 0) + 2 * PAD
    w = sum(p.size[0] for p in parts) + PAD * (len(parts) + 1) + PAD + hornet.size[0] + PAD
    canvas = starfield(w, h, seed)
    x = PAD
    for p in parts:
        canvas.paste(p, (x, (h - p.size[1]) // 2), p)
        x += p.size[0] + PAD
    # A faint divider, then Earth's Hornet at its own display size: the reference, not an option.
    ImageDraw.Draw(canvas).line([(x, PAD // 2), (x, h - PAD // 2)], fill=(40, 46, 62), width=1)
    x += PAD
    canvas.paste(hornet, (x, (h - hornet.size[1]) // 2), hornet)
    return canvas


def lineup(key, hornet, seed):
    sprites = [fit(cutout(RAW / f"{r}-{key}.png"), DISPLAY[r]) for r in ORDER] + [hornet]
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
    hornet = fit(cutout(HORNET), DISPLAY["hornet"])
    hornet.save(OUT / "hornet-b-reference.png")
    rows, missing = [], []
    for n, r in enumerate(labels["rows"]):
        d = DISPLAY[r["id"]]
        note = (f"At display size ({d} px long), on the battle's dark space"
                + (f"; left, a {CLOSE} px close-up" if d < CLOSE else "")
                + f". Right of the divider, for contrast: Earth's picked Hornet (space_art B) at its "
                f"{DISPLAY['hornet']} px display size; it is a reference, not an option.")
        opts = []
        for m, (key, label) in enumerate(r["options"].items()):
            src = RAW / f"{r['id']}-{key}.png"
            if not src.exists():
                missing.append(src.name)
                continue
            name = f"{r['id']}-{key}.png"
            option_image(r["id"], cutout(src), hornet, n * 10 + m).save(OUT / name)
            opts.append({"key": key, "image": name, "label": label})
        rows.append({"id": r["id"], "label": r["label"], "note": note, "options": opts})
    for key in "abcd":
        if all((RAW / f"{r}-{key}.png").exists() for r in ORDER):
            lineup(key, hornet, 99).save(OUT / f"lineup_{key}.png")
    manifest = {
        "name": "swarm_art",
        "title": "Swarm ship art, round 2: engineered and alien, not organic",
        "intro": (
            "Round 2 of the swarm's five craft for the Space (battle) view, after round 1 (space_art) read too "
            "organic. The swarm here is built, not grown, by a logic that isn't human: dark obsidian-glass hulls, "
            "unfamiliar symmetry, parts that float unattached, light from inside. Colors are Matt's round-1 picks: "
            "Drone, mothership and Surveyor cyan; Lancer and Scout violet-magenta. Each row has four different shapes "
            "(a-d) in one color; pick per type. Every option is shown at the display size 240 assumed (Drone 36 px, "
            "Lancer 64, Scout 56, Surveyor 84, mothership 280), small rows with a 256 px close-up, and Earth's "
            "picked Hornet (space_art B, 72 px) right of a divider for contrast. Ships face right. lineup_<a-d>.png "
            "in this folder set each key's five side by side with the Hornet. Images only: wiring the picks into "
            "the view is a later item."
        ),
        "rows": rows,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{sum(len(r['options']) for r in rows)} options in {len(rows)} rows -> {OUT}")
    if missing:
        print("missing:", " ".join(missing))


if __name__ == "__main__":
    main()
