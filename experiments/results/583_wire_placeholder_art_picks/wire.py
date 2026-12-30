"""583: ships Matt's file picks from picker placeholders_r1 (579's round).

    python experiments/results/583_wire_placeholder_art_picks/wire.py

From 579's processed files in the shared art/placeholders_r1/ folder: the two project pictures as
275's wire.py ships them (192 px, WebP q88), the research glyph copied as is. The fourth pick, the
ship icons, is colors in web/src/ui/battleData.ts and battleDraw.ts. Needs Pillow.
"""
import pathlib
import shutil

from PIL import Image

REPO = pathlib.Path(__file__).resolve().parents[3]
SET = REPO / "art" / "placeholders_r1"
WEB = REPO / "web" / "src" / "assets"

CARDS = {"orbital_drydock": "drydock-slips_192.png", "science_institute_grant": "institute-campus_192.png"}
GLYPH = SET / "glyphs" / "speed_200-streak.svg"

pictures = {}
for project, name in CARDS.items():
    im = Image.open(SET / name).convert("RGBA")
    if im.size != (192, 192):
        raise SystemExit(f"{name}: {im.size}, not 192 px square")
    pictures[WEB / "projects" / f"{project}.webp"] = im
if not GLYPH.exists():
    raise SystemExit(f"no {GLYPH}")

for out, im in pictures.items():
    im.save(out, "WEBP", quality=88, method=6)
    print(out.relative_to(REPO), out.stat().st_size)
shutil.copyfile(GLYPH, WEB / "research" / "priority_scheduling.svg")
print("research/priority_scheduling.svg")
