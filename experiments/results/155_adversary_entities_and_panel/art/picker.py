"""Writes the picker art/pickers/adversary_art_r1/manifest.json over compose.py's sheets: one
row (the Speculators' card portrait, kind "many"), the placeholder the game ships first as
`current`, then the kept draws in captions.json in order, keyed 1, 2, ..., each labeled with
its one-line caption. Nothing selected, no default. Also writes overview.png in out/155_adversary_entities_and_panel/:
every option at the 128x128 slot size in one strip. Run from the repo root last; stops if a
sheet is missing.
"""

import json
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
PICK = REPO / "art" / "pickers" / "adversary_art_r1"
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))

opts = [{"key": "current", "image": "current.png", "label": "no portrait (a plain tile; in the game the Adversaries nav painting stands in until a pick)"}]
for n, i in enumerate(CAP, 1):
    if not (PICK / f"{i}.png").exists():
        raise SystemExit(f"picker: {PICK / i}.png missing: run compose.py")
    opts.append({"key": str(n), "image": f"{i}.png", "label": CAP[i]})

manifest = {
    "name": "adversary_art_r1",
    "title": "Speculators portrait, round 1",
    "intro": ("The Adversaries view gets one card per adversary, with a square portrait in its "
              "left slot (128x128, maybe 160x160). The Speculators are Earth speculator funds "
              "that notice your cargo moving Earth's markets and pile onto the goods you sell; "
              "a fund is a financial entity, so no drones and no people. Each image: the "
              "portrait in a mock dark card at 128 and 160 px (title and count drawn by the "
              "sheet, not the game) and the full square draw at 360 px. The first option is "
              "no portrait (the game shows the Adversaries nav painting in the slot until you pick); pick any you like."),
    "rows": [{"id": "speculators", "label": "Speculators' card portrait", "kind": "many",
              "options": opts}],
}
(PICK / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print(f"picker: {len(opts)} options")

# overview.png: the 128x128 portrait of each sheet (it sits at x 32, y 42), one strip.
f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 12)
ov = Image.new("RGB", (20 + len(opts) * 148, 30 + 128 + 20), "#16161a")
d = ImageDraw.Draw(ov)
for c, o in enumerate(opts):
    x = 20 + c * 148
    ov.paste(Image.open(PICK / o["image"]).convert("RGB").crop((32, 42, 160, 170)), (x, 30))
    d.text((x, 12), o["key"] if o["key"] == "current" else f"{o['key']}: {o['image'][:-4]}",
           font=f, fill="#a39e96")
(REPO / "out" / "155_adversary_entities_and_panel").mkdir(parents=True, exist_ok=True)
ov.save(REPO / "out" / "155_adversary_entities_and_panel" / "overview.png", optimize=True)
print("picker: overview.png")
