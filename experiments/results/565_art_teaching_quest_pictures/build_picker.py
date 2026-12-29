"""565: builds the four-row picker, art/pickers/act2_pictures_r3/, for the Act 2 teaching quests.

Run from the repo root: python experiments/results/565_art_teaching_quest_pictures/build_picker.py
Runs scripts/art/picker.py into out/ (whole picture, --crop none), then gives each option's image
303's strip on its right: the picture at Story's thumbnail size, 2x and 1x (60x40; the side quest's
45x30, style.css `.side-title .quest-pic-thumb`).
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ROUND = "act2_pictures_r3"
OUT = REPO / "art" / "pickers" / ROUND
TMP = REPO / "out" / "565_art_teaching_quest_pictures" / "picker"
ROWS = ["parallel", "letting_go", "runs_itself", "electric_sheep"]
SIDE = {"electric_sheep"}


def with_thumbs(src, dst, side):
    im = Image.open(src).convert("RGB")
    w, h = im.size
    strip = 160
    tw, th = (45, 30) if side else (60, 40)
    out = Image.new("RGB", (w + strip, h), (24, 24, 24))
    out.paste(im, (0, 0))
    out.paste(im.resize((tw * 2, th * 2), Image.LANCZOS), (w + (strip - tw * 2) // 2, 40))
    out.paste(im.resize((tw, th), Image.LANCZOS), (w + (strip - tw) // 2, 160))
    out.save(dst, quality=88)


if TMP.exists():
    shutil.rmtree(TMP)
subprocess.run([sys.executable, str(REPO / "scripts" / "art" / "picker.py"), "--round", ROUND,
                "--captions", str(HERE / "quests" / "captions.json"), "--crop", "none", "--width", "1200",
                "--out", str(TMP)], check=True)
m = json.loads((TMP / "manifest.json").read_text(encoding="utf-8"))
OUT.mkdir(parents=True, exist_ok=True)
assert [r["id"] for r in m["rows"]] == ROWS
for row in m["rows"]:
    assert "default" not in row
    for o in row["options"]:
        assert o.get("label"), o["key"]
        with_thumbs(TMP / o["image"], OUT / o["image"], row["id"] in SIDE)
m["name"] = ROUND
text = json.dumps(m, indent=1, ensure_ascii=False) + "\n"
(OUT / "manifest.json").write_bytes(text.encode("utf-8"))
print(len(m["rows"]), "rows,", sum(len(r["options"]) for r in m["rows"]), "options ->", OUT)
