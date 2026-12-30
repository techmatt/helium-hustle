"""591: The Forum's third slide (s1_3), round quinn_forum_r2.

    python process.py refs          puts the round's reference pictures in art/quinn_forum_r2/refs/
    python process.py ship <key>    writes web/src/assets/scenes/s1_3.webp from raw/s1_3-<key>.png:
                                    the center 16:9 crop, 1920 wide, webp quality 82 (215's recipe)

Run from anywhere; needs Pillow. The draws and the picker: README.md in the folder above.
"""

import pathlib
import shutil
import sys

from PIL import Image

REPO = pathlib.Path(__file__).resolve().parents[4]
ROUND = REPO / "art" / "quinn_forum_r2"
REFS = {
    "quinn.png": REPO / "docs" / "art" / "maeve_quinn_young.png",
    "s1_1.png": REPO / "art" / "quinn_scenes_r1" / "raw" / "s1_1-3.png",
}


def main() -> None:
    if sys.argv[1:] == ["refs"]:
        (ROUND / "refs").mkdir(parents=True, exist_ok=True)
        for name, src in REFS.items():
            shutil.copyfile(src, ROUND / "refs" / name)
        return
    if len(sys.argv) != 3 or sys.argv[1] != "ship":
        raise SystemExit(__doc__)
    im = Image.open(ROUND / "raw" / f"s1_3-{sys.argv[2]}.png").convert("RGB")
    w, h = im.size
    nh = w * 9 // 16
    if nh > h:
        raise SystemExit(f"process: {im.size} is wider than 16:9")
    y = (h - nh) // 2
    out = REPO / "web" / "src" / "assets" / "scenes" / "s1_3.webp"
    im.crop((0, y, w, y + nh)).resize((1920, 1080), Image.LANCZOS).save(out, "WEBP", quality=82, method=6)
    print(f"{out.relative_to(REPO)} ({out.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main()
