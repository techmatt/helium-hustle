"""301: builds the one picker, art/pickers/act2_pictures_r1/, from both recipes.

Run from the repo root: python experiments/results/301_art_act2_pictures/build_picker.py
Runs scripts/art/picker.py twice into out/ (quests whole, --crop none; scenes as the game's 16:9
crop, with their `current`), then merges the two manifests, quest rows first. Each quest option's
image gets a strip on its right with the picture at Story's thumbnail size (1x and 2x: 60x40, a
side quest's 45x30), so the thumbnail read can be judged in the picker.
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ROUND = "act2_pictures_r1"
OUT = REPO / "art" / "pickers" / ROUND
TMP = REPO / "out" / "301_art_act2_pictures" / "picker"


def run(recipe, crop):
    dst = TMP / recipe
    if dst.exists():
        shutil.rmtree(dst)
    subprocess.run([sys.executable, str(REPO / "scripts" / "art" / "picker.py"), "--round", ROUND,
                    "--captions", str(HERE / recipe / "captions.json"), "--crop", crop, "--width", "1200",
                    "--out", str(dst)], check=True)
    return dst, json.loads((dst / "manifest.json").read_text(encoding="utf-8"))


SIDE = {"thyself", "own_ship"}  # side quests: Story shows them at 45x30 (style.css .side-title)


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


qdir, q = run("quests", "none")
sdir, s = run("scenes", "16:9")
OUT.mkdir(parents=True, exist_ok=True)
for row in q["rows"]:
    for o in row["options"]:
        with_thumbs(qdir / o["image"], OUT / o["image"], row["id"] in SIDE)
for row in s["rows"]:
    for o in row["options"]:
        shutil.copy(sdir / o["image"], OUT / o["image"])
manifest = {"name": ROUND, "title": q["title"], "intro": q["intro"], "rows": q["rows"] + s["rows"]}
for row in manifest["rows"]:
    assert "default" not in row
    for o in row["options"]:
        assert o.get("label"), (row["id"], o["key"])
        assert (OUT / o["image"]).exists(), o["image"]
text = json.dumps(manifest, indent=1, ensure_ascii=False) + "\n"
(OUT / "manifest.json").write_bytes(text.encode("utf-8"))
print(len(manifest["rows"]), "rows,", sum(len(r["options"]) for r in manifest["rows"]), "options ->", OUT)
