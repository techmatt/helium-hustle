"""579: builds picker placeholders_r1 (art/pickers/placeholders_r1/manifest.json).

Run from the repo root after gen.mjs and icons.mjs:
python experiments/results/579_art_placeholder_pictures_and_icons/picker.py

Painted rows (274's card layout: large, then the card's 96 px on the dark and the light card):
art/placeholders_r1/raw/<row>-<key>.png gives <row>-<key>_cut.png (trimmed) and <row>-<key>_192.png
(what ships: 192 px, 2x the card's box). An institute stands on ground, so its square is 020's
`tight` crop; a drydock floats, so the whole cut-out is fitted, nothing cut or faded.
`current` is the shipped card picture. The other rows' images are icons.mjs's.
"""
import importlib.util
import json
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ROUND = "placeholders_r1"
SET = REPO / "art" / ROUND
PICK = REPO / "art" / "pickers" / ROUND
SHIPPED = REPO / "web" / "src" / "assets" / "projects"
CURRENT = {"drydock": "orbital_drydock", "institute": "science_institute_grant"}
SIDE = 192

spec = importlib.util.spec_from_file_location("p274", HERE.parent / "274_art_new_buildings" / "picker.py")
p274 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p274)


def fitted(cut):
    side = max(cut.size)
    sq = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    sq.paste(cut, ((side - cut.width) // 2, (side - cut.height) // 2))
    return sq.resize((SIDE, SIDE), Image.LANCZOS)


def painted(row, key):
    """The option's picker image; writes its cut-out and its 192 px card picture."""
    if key == "current":
        thumb = Image.open(SHIPPED / f"{CURRENT[row]}.webp").convert("RGBA")
        # Shown on the 192 px square (the Drydock's copy of the Tender sprite is smaller).
        return p274.card_image(thumb, fitted(thumb))
    cut = p274.cut_of(SET / "raw" / f"{row}-{key}.png")
    cut.thumbnail((600, 600), Image.LANCZOS)
    cut.save(SET / f"{row}-{key}_cut.png")
    thumb = fitted(cut) if row == "drydock" else p274.p020.tight(cut).resize((SIDE, SIDE), Image.LANCZOS)
    thumb.save(SET / f"{row}-{key}_192.png")
    return p274.card_image(cut, thumb)


caps = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
PICK.mkdir(parents=True, exist_ok=True)
rows = []
for r in caps["rows"]:
    opts = []
    for key, label in r["options"].items():
        name = f"{r['id']}-{key}.png"
        if r["id"] in CURRENT:
            painted(r["id"], key).save(PICK / name)
        assert (PICK / name).exists(), name
        opts.append({"key": key, "image": name, "label": label})
    assert opts[0]["key"] == "current"
    rows.append({"id": r["id"], "label": r["label"], "note": r["note"], "options": opts})
manifest = {"name": ROUND, "title": caps["title"], "intro": caps["intro"], "rows": rows}
(PICK / "manifest.json").write_bytes((json.dumps(manifest, indent=1, ensure_ascii=False) + "\n").encode("utf-8"))
print(len(rows), "rows,", sum(len(r["options"]) for r in rows), "options ->", PICK)
