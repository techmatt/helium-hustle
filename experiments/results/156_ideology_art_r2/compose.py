"""Lays each kept 156 draw (art/ideology_art_r2/raw/<id>.png) and the shipped Nationalist and
Rationalist emblems into one picker sheet each, at 1x on the dark theme's page color, into
art/pickers/ideology_art_r2/<id>.png (the shipped ones as current-<axis>.png).

A sheet shows, left to right: the candidate as the Ideologies card's 4:5 emblem panel at
240x300 (the square draw center-cropped to the shipped emblems' 4:5), the same panel at the
card's 160x200 slot size, the shipped Humanist emblem at 240x300 for reference (Matt keeps it;
the new pair has to sit beside it), and the full square draw at 300x300 with the 4:5 crop's
edges marked. A shipped emblem has no square original in the repo, so its last slot is blank.
Ids come from captions.json (only kept draws have a caption). Run from the repo root after
gen.mjs.
"""

import json
import pathlib

from PIL import Image, ImageColor, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "ideology_art_r2" / "raw"
OUT = REPO / "art" / "pickers" / "ideology_art_r2"
SHIPPED = REPO / "web" / "src" / "assets" / "ideology"
OUT.mkdir(parents=True, exist_ok=True)
P = json.loads((HERE / "prompts.json").read_text(encoding="utf-8"))
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))

PAGE, LINE, MUTED = "#16161a", "#34343c", "#a39e96"
CHIP = {"nationalist": "#c62828", "humanist": "#2e7d32", "rationalist": "#1565c0"}
FONTS = pathlib.Path("C:/Windows/Fonts")
F_LABEL = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 12)


def panel_of(sq):
    """The 4:5 center crop of a square image."""
    s = sq.size[0]
    cw = round(s * 0.8)
    return sq.crop(((s - cw) // 2, 0, (s - cw) // 2 + cw, s))


def framed(im, d, img, x, y, color):
    """Pastes img at (x, y) with rounded corners and, like the game's .axis-emblem, a 2 px rule
    on its right edge in the chip color mixed 55% with the line color."""
    w, h = img.size
    mask = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, w + 15, h - 1), 8, fill=255)
    im.paste(img, (x, y), mask)
    a, b = ImageColor.getrgb(color), ImageColor.getrgb(LINE)
    rule = tuple(round(0.55 * p + 0.45 * q) for p, q in zip(a, b))
    d.rectangle((x + w, y, x + w + 1, y + h - 1), fill=rule)


HUMANIST = Image.open(SHIPPED / "humanist.webp").convert("RGB").resize((240, 300), Image.LANCZOS)


def sheet(name, axis, panel, square):
    W, H = 1160, 346
    im = Image.new("RGB", (W, H), PAGE)
    d = ImageDraw.Draw(im)
    y = 30
    x = 20
    d.text((x, 10), f"{axis.capitalize()}: emblem panel 240x300", font=F_LABEL, fill=MUTED)
    framed(im, d, panel.resize((240, 300), Image.LANCZOS), x, y, CHIP[axis])
    x += 270
    d.text((x, 10), "card slot 160x200", font=F_LABEL, fill=MUTED)
    framed(im, d, panel.resize((160, 200), Image.LANCZOS), x, y, CHIP[axis])
    x += 190
    d.text((x, 10), "Humanist (kept), reference", font=F_LABEL, fill=MUTED)
    framed(im, d, HUMANIST, x, y, CHIP["humanist"])
    x += 290
    if square is None:
        d.text((x, 10), "shipped as 4:5, no square original", font=F_LABEL, fill=MUTED)
        d.rectangle((x, y, x + 299, y + 299), outline=LINE)
    else:
        d.text((x, 10), "full draw (square), 4:5 crop marked", font=F_LABEL, fill=MUTED)
        im.paste(square.resize((300, 300), Image.LANCZOS), (x, y))
        d.rectangle((x + 30, y, x + 30, y + 299), fill=MUTED)
        d.rectangle((x + 269, y, x + 269, y + 299), fill=MUTED)
    im.save(OUT / f"{name}.png", optimize=True)
    print(f"compose: {name}.png")


for axis in ("nationalist", "rationalist"):
    cur = Image.open(SHIPPED / f"{axis}.webp").convert("RGB")
    sheet(f"current-{axis}", axis, cur, None)

for id_ in CAP:
    if not (RAW / f"{id_}.png").exists():
        raise SystemExit(f"compose: {id_} has a caption but no draw")
    raw = Image.open(RAW / f"{id_}.png").convert("RGB")
    w, h = raw.size
    s = min(w, h)
    sq = raw.crop(((w - s) // 2, (h - s) // 2, (w - s) // 2 + s, (h - s) // 2 + s))
    sheet(id_, P["draws"][id_][0], panel_of(sq), sq)
