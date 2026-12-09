"""303: builds the one-row picker, art/pickers/act2_pictures_r2/, for Earth's Armada.

Run from the repo root: python experiments/results/303_art_armada_redraw/build_picker.py
Runs scripts/art/picker.py into out/ (whole picture, --crop none, round 1's pick first as
`current`), then gives each option's image a strip on its right with the picture at Story's
thumbnail size (2x and 1x of 60x40), as 301's picker did.
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ROUND = "act2_pictures_r2"
OUT = REPO / "art" / "pickers" / ROUND
TMP = REPO / "out" / "303_art_armada_redraw" / "picker"


def with_thumbs(src, dst):
    im = Image.open(src).convert("RGB")
    w, h = im.size
    strip = 160
    tw, th = 60, 40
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
assert [r["id"] for r in m["rows"]] == ["armada"]
for row in m["rows"]:
    assert "default" not in row
    for o in row["options"]:
        assert o.get("label"), o["key"]
        with_thumbs(TMP / o["image"], OUT / o["image"])
m["name"] = ROUND
text = json.dumps(m, indent=1, ensure_ascii=False) + "\n"
(OUT / "manifest.json").write_bytes(text.encode("utf-8"))
print(len(m["rows"][0]["options"]), "options ->", OUT)
