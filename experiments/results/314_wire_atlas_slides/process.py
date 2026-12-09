"""314: ships Matt's picks from picker atlas_slides_r1 as ATLAS's two slides.

picks.json maps each slide (atlas_1, atlas_2) to its key; the source is
art/atlas_slides_r1/raw/<row>-<key>.png (1536x1024). Each is cut to its center 16:9 crop at
1920x1080 (215's and 304's recipe) and saved as web/src/assets/scenes/<row>.webp, which
content/scenes.json's slide of that id already names as its image. The slides' text is edited
in scenes.json by hand, not here.

Run from anywhere (Python with Pillow). Every source is checked before anything is written.
"""

import json
import pathlib

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "atlas_slides_r1" / "raw"
SCENE_DIR = REPO / "web" / "src" / "assets" / "scenes"
SCENES = REPO / "content" / "scenes.json"
SLIDES = {"atlas_1", "atlas_2"}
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
    picks = {k: v for k, v in json.loads((HERE / "picks.json").read_text(encoding="utf-8")).items() if not k.startswith("_")}
    if set(picks) != SLIDES:
        raise SystemExit(f"process: picks {sorted(picks)} are not {sorted(SLIDES)}")
    images = {l["id"]: l.get("image") for s in json.loads(SCENES.read_text(encoding="utf-8")) for l in s.get("slides", [])}
    plan = []
    for row in sorted(SLIDES):
        src = RAW / f"{row}-{picks[row]}.png"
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
