"""566: ships Matt's picks from picker act2_pictures_r3 as the four teaching quests' pictures.

304's recipe: art/act2_pictures_r3/raw/<row>-<key>.png (1536x1024) scaled to 768x512, saved as
web/src/assets/quests/<key>.webp, and "picture": "<key>" put before the "trigger" of the quest's
line in content/events.json (edited as text, keeping its layout). Everything is checked before
anything is written; a rerun redoes only the files. Run from anywhere (Python with Pillow).
"""

import json
import pathlib

from PIL import Image

REPO = pathlib.Path(__file__).resolve().parents[3]
RAW = REPO / "art" / "act2_pictures_r3" / "raw"
QUEST_DIR = REPO / "web" / "src" / "assets" / "quests"
EVENTS = REPO / "content" / "events.json"

# picker row, Matt's key, quest id
PICKS = [
    ("parallel", "streams", "qparallel_processing"),
    ("letting_go", "rounds", "qletting_go"),
    ("runs_itself", "aerial", "qbase_runs_itself"),
    ("electric_sheep", "asleep", "qelectric_sheep"),
]


def main() -> None:
    lines = EVENTS.read_text(encoding="utf-8").split("\n")
    images = []
    for row, key, qid in PICKS:
        im = Image.open(RAW / f"{row}-{key}.png").convert("RGB")
        if im.size != (1536, 1024):
            raise SystemExit(f"process: {row}-{key} is {im.size}")
        at = [i for i, l in enumerate(lines) if f'{{"id": "{qid}",' in l]
        if len(at) != 1:
            raise SystemExit(f"process: {qid}: {len(at)} lines")
        line = lines[at[0]]
        if f'"picture": "{key}",' not in line:
            if '"picture":' in line or line.count('"trigger":') != 1:
                raise SystemExit(f"process: {qid}: has another picture or not one trigger")
            if (QUEST_DIR / f"{key}.webp").exists():
                raise SystemExit(f"process: stem {key} already ships")
            lines[at[0]] = line.replace('"trigger":', f'"picture": "{key}", "trigger":')
        images.append((qid, key, im))
    text = "\n".join(lines)
    pictures = {e["id"]: e.get("picture") for e in json.loads(text)}
    for _, key, qid in PICKS:
        if pictures[qid] != key:
            raise SystemExit(f"process: {qid} would get {pictures[qid]}")

    for qid, key, im in images:
        out = QUEST_DIR / f"{key}.webp"
        im.resize((768, 512), Image.LANCZOS).save(out, "WEBP", quality=82, method=6)
        print(f"process: {qid}: {out.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")
    EVENTS.write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
