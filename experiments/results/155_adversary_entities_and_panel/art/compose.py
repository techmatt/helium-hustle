"""Lays each kept 155 draw (art/adversary_art_r1/raw/<id>.png) and the placeholder portrait into
one picker sheet each, at 1x on the dark theme's colors, into
art/pickers/adversary_art_r1/<id>.png (the placeholder as current.png).

A sheet shows, left to right: the portrait in a mock Adversaries card at the 128x128 slot (a
title "Speculators" and a "2 funds" line beside it, drawn here, not by the game), the same card
with a 160x160 slot below it, and the full square draw at 360x360. The placeholder has no
draw, so its last slot shows it larger. Ids come from captions.json (only kept draws have a
caption). Run from the repo root after gen.mjs.
"""

import json
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
RAW = REPO / "art" / "adversary_art_r1" / "raw"
OUT = REPO / "art" / "pickers" / "adversary_art_r1"
OUT.mkdir(parents=True, exist_ok=True)
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))

# The dark theme (web/src/style.css): page, card, line, text, muted; red for an adversary.
PAGE, CARD, LINE, TEXT, MUTED, RED = "#16161a", "#232329", "#34343c", "#eeeae4", "#a39e96", "#d84343"
FONTS = pathlib.Path("C:/Windows/Fonts")
F_LABEL = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 12)
F_TITLE = ImageFont.truetype(str(FONTS / "segoeuib.ttf"), 17)
F_BODY = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 13)


def placeholder(size=512):
    """The plain tile the game ships until Matt picks: a dark rounded square with a red-orange
    falling chart arrow, no text."""
    s = 4 * size  # drawn large, scaled down for smooth edges
    im = Image.new("RGB", (s, s), "#2a2a31")
    d = ImageDraw.Draw(im)
    w = s // 28
    for i in range(1, 4):  # faint grid
        d.line((s * i // 4, s // 8, s * i // 4, s * 7 // 8), fill="#34343c", width=w // 3)
        d.line((s // 8, s * i // 4, s * 7 // 8, s * i // 4), fill="#34343c", width=w // 3)
    pts = [(0.18, 0.30), (0.38, 0.46), (0.52, 0.38), (0.74, 0.68)]
    pts = [(x * s, y * s) for x, y in pts]
    d.line(pts, fill="#e0603a", width=w, joint="curve")
    tip = (0.84 * s, 0.82 * s)
    d.line((pts[-1], tip), fill="#e0603a", width=w)
    ux, uy = tip[0] - pts[-1][0], tip[1] - pts[-1][1]  # arrowhead along the last segment
    n = (ux * ux + uy * uy) ** 0.5
    ux, uy = ux / n, uy / n
    a, b = s * 0.11, s * 0.06
    bx, by = tip[0] - ux * a, tip[1] - uy * a
    d.polygon([(tip[0] + ux * w, tip[1] + uy * w), (bx - uy * b, by + ux * b), (bx + uy * b, by - ux * b)],
              fill="#e0603a")
    return im.resize((size, size), Image.LANCZOS)


def rounded(im, img, x, y, r=8):
    w, h = img.size
    mask = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, w - 1, h - 1), r, fill=255)
    im.paste(img, (x, y), mask)


def card(im, d, sq, x, y, slot):
    """A mock Adversaries card: portrait at `slot` px on the left, title and count beside it."""
    w, h = 300 + slot, slot + 24
    d.rounded_rectangle((x, y, x + w, y + h), 10, fill=CARD, outline=LINE)
    rounded(im, sq.resize((slot, slot), Image.LANCZOS), x + 12, y + 12)
    tx = x + slot + 28
    d.text((tx, y + 14), "Speculators", font=F_TITLE, fill=RED)
    d.text((tx, y + 42), "2 funds", font=F_BODY, fill=TEXT)
    for i, frac in enumerate((0.95, 0.8, 0.55)):  # stand-in body text
        yy = y + 72 + i * 18
        d.rounded_rectangle((tx, yy, tx + int(240 * frac), yy + 7), 3, fill=LINE)
    return h


def sheet(name, sq, big):
    W, H = 20 + 460 + 30 + 360 + 20, 30 + 152 + 34 + 184 + 20
    im = Image.new("RGB", (W, H), PAGE)
    d = ImageDraw.Draw(im)
    x, y = 20, 30
    d.text((x, 10), "Adversaries card, portrait 128x128", font=F_LABEL, fill=MUTED)
    h = card(im, d, sq, x, y, 128)
    y += h + 34
    d.text((x, y - 20), "same card, portrait 160x160", font=F_LABEL, fill=MUTED)
    card(im, d, sq, x, y, 160)
    x = 20 + 460 + 30
    d.text((x, 10), big, font=F_LABEL, fill=MUTED)
    im.paste(sq.resize((360, 360), Image.LANCZOS), (x, 30))
    im.save(OUT / f"{name}.png", optimize=True)
    print(f"compose: {name}.png")


sheet("current", placeholder(), "placeholder at 360x360 (no draw)")
for id_ in CAP:
    if not (RAW / f"{id_}.png").exists():
        raise SystemExit(f"compose: {id_} has a caption but no draw")
    raw = Image.open(RAW / f"{id_}.png").convert("RGB")
    w, h = raw.size
    s = min(w, h)
    sq = raw.crop(((w - s) // 2, (h - s) // 2, (w - s) // 2 + s, (h - s) // 2 + s))
    sheet(id_, sq, "full draw (square) at 360x360")
