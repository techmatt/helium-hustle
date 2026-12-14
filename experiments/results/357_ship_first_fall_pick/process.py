"""357: ships Matt's pick from picker first_fall_swarm_r1 as First Fall's slide s2_2.

picks.json maps the slide to "<round>:<key>"; the source is art/<round>/raw/s2_2-<key>.png
(1536x1024). It is cut to its center 16:9 crop at 1920x1080 (215's, 304's and 314's recipe)
and saved as web/src/assets/scenes/s2_2.webp, which content/scenes.json's slide s2_2 already
names as its image.

Run from anywhere (Python with Pillow). The source and the slide are checked before anything
is written.
"""

import json
import pathlib

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
SCENE_DIR = REPO / "web" / "src" / "assets" / "scenes"
SCENES = REPO / "content" / "scenes.json"
SLIDES = {"s2_2"}
SLIDE_WIDTH = 1920
QUALITY = 82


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
    raw = json.loads((HERE / "picks.json").read_text(encoding="utf-8"))
    picks = {k: v for k, v in raw.items() if not k.startswith("_")}
    if set(picks) != SLIDES:
        raise SystemExit(f"process: picks {sorted(picks)} are not {sorted(SLIDES)}")
    images = {l["id"]: l.get("image") for s in json.loads(SCENES.read_text(encoding="utf-8")) for l in s.get("slides", [])}
    plan = []
    for row in sorted(SLIDES):
        rnd, key = picks[row].split(":")
        src = REPO / "art" / rnd / "raw" / f"{row}-{key}.png"
        if not src.exists():
            raise SystemExit(f"process: {src} missing")
        if images.get(row) != row:
            raise SystemExit(f"process: slide {row} shows {images.get(row)}, not {row}")
        plan.append((row, src))
    for row, src in plan:
        im = crop_16x9(Image.open(src).convert("RGB")).resize((SLIDE_WIDTH, SLIDE_WIDTH * 9 // 16), Image.LANCZOS)
        out = SCENE_DIR / f"{row}.webp"
        im.save(out, "WEBP", quality=QUALITY, method=6)
        print(f"process: slide {row}: {out.relative_to(REPO)} from {src.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main()
