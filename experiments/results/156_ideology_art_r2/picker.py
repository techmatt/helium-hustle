"""Writes the picker art/pickers/ideology_art_r2/manifest.json over compose.py's sheets: one row
per redrawn axis (Nationalist, Rationalist), the shipped emblem first as `current`, then the
kept draws in captions.json, each labeled with its one-line caption. Humanist keeps its emblem
(Matt, 2026-11-28) and appears in every sheet for reference, not as a row. Rows start with
nothing selected. Also writes overview.png in out/156_ideology_art_r2/: every option of both axes as a
160x200 card slot, one axis per line, to judge the pair apart at a glance. Run from the repo
root last; stops if a sheet is missing or an axis has no candidate.
"""

import json
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
PICK = REPO / "art" / "pickers" / "ideology_art_r2"
P = json.loads((HERE / "prompts.json").read_text(encoding="utf-8"))
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))

NOTE = ("Each image: the emblem as the Ideologies card's 4:5 panel at 240x300 and at the card's "
        "160x200 slot size, the kept Humanist emblem beside it for reference, and the full "
        "square draw with the 4:5 crop marked. 1x, dark theme.")
LABEL = {"nationalist": "Nationalist (red): force and protection",
         "rationalist": "Rationalist (blue): evidence and measured order"}
CURRENT = {"nationalist": "Current: a white claim obelisk with a red star plate and a red beacon",
           "rationalist": "Current: the Research Archive vault, its open door showing blue data cores"}

rows, lines = [], []
for axis in ("nationalist", "rationalist"):
    ids = [i for i in CAP if P["draws"][i][0] == axis]
    if not ids:
        raise SystemExit(f"picker: {axis} has no candidate")
    opts = [{"key": "current", "image": f"current-{axis}.png", "label": CURRENT[axis]}]
    for i in ids:
        if not (PICK / f"{i}.png").exists():
            raise SystemExit(f"picker: {PICK / i}.png missing: run compose.py")
        opts.append({"key": i.split("-", 1)[1], "image": f"{i}.png", "label": CAP[i]})
    rows.append({"id": axis, "label": LABEL[axis], "note": NOTE, "options": opts})
    lines.append([PICK / f"{o['image']}" for o in opts])

manifest = {
    "name": "ideology_art_r2",
    "title": "Ideology emblems, round 2: Nationalist and Rationalist",
    "intro": ("Matt's direction (2026-11-28): the Nationalist and Rationalist emblems looked too "
              "alike. Nationalist now reads as force and protection (dark armored gunmetal, "
              "fortification, defense, crimson light); Rationalist stays close to the archive "
              "(clean white geometry, instruments, measured order, cobalt light). Humanist keeps "
              "its garden dome, shown in every sheet for reference. Pick one per row (the first "
              "option is the shipped emblem); a later item ships the picks."),
    "rows": rows,
}
(PICK / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print(f"picker: {len(rows)} rows, {sum(len(r['options']) for r in rows)} options")

# overview.png: the 160x200 slot crop of each sheet (it sits at x 290, y 30), one axis per line.
n = max(len(l) for l in lines)
ov = Image.new("RGB", (20 + n * 170, 30 + len(lines) * 230), "#16161a")
d = ImageDraw.Draw(ov)
f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 12)
for r, line in enumerate(lines):
    for c, p in enumerate(line):
        x, y = 20 + c * 170, 30 + r * 230
        ov.paste(Image.open(p).crop((290, 30, 450, 230)), (x, y))
        d.text((x, y - 16), p.stem.split("-", 1)[0 if p.stem.startswith("current") else 1],
               font=f, fill="#a39e96")
(REPO / "out" / "156_ideology_art_r2").mkdir(parents=True, exist_ok=True)
ov.save(REPO / "out" / "156_ideology_art_r2" / "overview.png", optimize=True)
print("picker: overview.png")
