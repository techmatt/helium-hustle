"""304: ships Matt's Act 2 picks (pickers act2_pictures_r1 and act2_pictures_r2) into the game.

picks.json maps each picker row to its key; a pick "<round>:<key>" reads that round's draw,
any other reads art/act2_pictures_r1/raw/<row>-<key>.png (1536x1024, 3:2).

- A quest row (QUESTS below): scaled to 768x512 (080's recipe), saved as
  web/src/assets/quests/<key>.webp (the stem is the picked key: a word, never a quest number),
  and its quest's line in content/events.json gets "picture": "<key>" before its "trigger".
- A slide row (a1_retire, a2_end2): the center 16:9 crop at 1920x1080 (215's recipe), saved as
  web/src/assets/scenes/<row>.webp; content/scenes.json's slide of that id shows that image.

Run from anywhere (Python with Pillow). Every source, quest line and slide is checked before
anything is written; events.json and scenes.json are edited as text, keeping their layout.
"""

import json
import pathlib
import re

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
ART = REPO / "art"
QUEST_DIR = REPO / "web" / "src" / "assets" / "quests"
SCENE_DIR = REPO / "web" / "src" / "assets" / "scenes"
EVENTS = REPO / "content" / "events.json"
SCENES = REPO / "content" / "scenes.json"
QUEST_SIZE = (768, 512)
SLIDE_WIDTH = 1920
QUALITY = 82

# picker row -> quest id
QUESTS = {
    "frontier": "qexperiments_service",
    "cognition": "qartificial_cognition",
    "yards": "qfeed_the_yards",
    "armada": "qearths_armada",
    "encounter": "qfirst_encounter",
    "resonator": "qsilenced",
    "thyself": "qknow_thyself",
    "own_ship": "qship_of_your_own",
}
SLIDES = {"a1_retire", "a2_end2"}


def source(row: str, pick) -> tuple[pathlib.Path, str]:
    """A pick's draw and its key."""
    if isinstance(pick, str) and ":" in pick:
        rnd, key = pick.split(":")
    else:
        rnd, key = "act2_pictures_r1", str(pick)
    return ART / rnd / "raw" / f"{row}-{key}.png", key


def crop_16x9(im: Image.Image) -> Image.Image:
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def main() -> None:
    picks = {k: v for k, v in json.loads((HERE / "picks.json").read_text(encoding="utf-8")).items() if not k.startswith("_")}
    if set(picks) != set(QUESTS) | SLIDES:
        raise SystemExit(f"process: picks {sorted(picks)} are not the quest and slide rows")
    shipped = {p.stem for p in QUEST_DIR.glob("*.webp")}

    events = EVENTS.read_text(encoding="utf-8")
    lines = events.split("\n")
    quest_plan = []
    for row, qid in QUESTS.items():
        src, key = source(row, picks[row])
        if not src.exists():
            raise SystemExit(f"process: {src} missing")
        if not re.fullmatch(r"[a-z][a-z0-9_]*", key) or re.search(r"\d", key):
            raise SystemExit(f"process: stem {key} is not a word")
        idx = [i for i, l in enumerate(lines) if f'{{"id": "{qid}",' in l]
        if len(idx) != 1:
            raise SystemExit(f"process: {qid}: {len(idx)} lines")
        line = lines[idx[0]]
        rerun = f'"picture": "{key}",' in line  # wired by an earlier run: redo only the file
        if key in shipped and not rerun:
            raise SystemExit(f"process: stem {key} already ships in web/src/assets/quests/")
        if not rerun:
            if '"picture":' in line or line.count('"trigger":') != 1:
                raise SystemExit(f"process: {qid}: has another picture or not one trigger")
            lines[idx[0]] = line.replace('"trigger":', f'"picture": "{key}", "trigger":')
        quest_plan.append((row, qid, src, key))
    new_events = "\n".join(lines)
    check = {e["id"]: e.get("picture") for e in json.loads(new_events)}
    for _, qid, _, key in quest_plan:
        if check[qid] != key:
            raise SystemExit(f"process: {qid} would get {check[qid]}")
    if len({k for *_, k in quest_plan}) != len(quest_plan):
        raise SystemExit("process: two quests share a stem")

    scenes = SCENES.read_text(encoding="utf-8")
    slide_plan = []
    for row in sorted(SLIDES):
        src, _ = source(row, picks[row])
        if not src.exists():
            raise SystemExit(f"process: {src} missing")
        pat = re.compile(r'(\{"id": "' + row + r'", "image": ")([a-z0-9_]+)(")')
        if len(pat.findall(scenes)) != 1:
            raise SystemExit(f"process: scenes.json: not one slide {row}")
        scenes = pat.sub(lambda m: m.group(1) + row + m.group(3), scenes)
        slide_plan.append((row, src))
    slides = {l["id"]: l.get("image") for s in json.loads(scenes) for l in s.get("slides", [])}
    for row, _ in slide_plan:
        if slides[row] != row:
            raise SystemExit(f"process: slide {row} would show {slides[row]}")

    for row, qid, src, key in quest_plan:
        im = Image.open(src).convert("RGB")
        if im.size[0] * 2 != im.size[1] * 3:
            raise SystemExit(f"process: {src} is {im.size}, not 3:2")
        out = QUEST_DIR / f"{key}.webp"
        im.resize(QUEST_SIZE, Image.LANCZOS).save(out, "WEBP", quality=QUALITY, method=6)
        print(f"process: {qid}: {out.relative_to(REPO)} from {src.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")
    for row, src in slide_plan:
        im = crop_16x9(Image.open(src).convert("RGB")).resize((SLIDE_WIDTH, SLIDE_WIDTH * 9 // 16), Image.LANCZOS)
        out = SCENE_DIR / f"{row}.webp"
        im.save(out, "WEBP", quality=QUALITY, method=6)
        print(f"process: slide {row}: {out.relative_to(REPO)} from {src.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")
    EVENTS.write_text(new_events, encoding="utf-8", newline="\n")
    SCENES.write_text(scenes, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
