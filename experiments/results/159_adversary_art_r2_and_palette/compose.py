"""Lays each kept 159 draw (art/adversary_art_r2/raw/<id>.png) and the game's current
stand-in into one picker sheet each, at 1x on the dark theme's colors, into
art/pickers/adversary_art_r2/<id>.png (the stand-in as current.png).

A sheet shows, left to right: the portrait in a mock Adversaries card at the 128x128 slot (a
title "Speculators" and a "2 funds" line beside it, drawn here, not by the game), the same card
with a 160x160 slot below it, and the full square draw at 360x360. The title is drawn in the
proposed speculators' dark-theme gold (palette.py), not the game's current red. `current` is
what the game shows today: the Adversaries nav painting at 96 px, 80% opacity, on the strip
color. Ids come from captions.json (only kept draws have a caption). Run from the repo root
after gen.mjs.
"""

import json
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAW = REPO / "art" / "adversary_art_r2" / "raw"
OUT = REPO / "art" / "pickers" / "adversary_art_r2"
OUT.mkdir(parents=True, exist_ok=True)
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
NAV = REPO / "web" / "src" / "assets" / "nav" / "adversaries.webp"

# The dark theme (web/src/style.css): page, card, line, text, muted, strip; the proposed
# speculators' gold (dark-theme text) for the title.
PAGE, CARD, LINE, TEXT, MUTED, STRIP = "#16161a", "#232329", "#34343c", "#eeeae4", "#a39e96", "#2a2a31"
GOLD = "#f2c14e"
FONTS = pathlib.Path("C:/Windows/Fonts")
F_LABEL = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 12)
F_TITLE = ImageFont.truetype(str(FONTS / "segoeuib.ttf"), 17)
F_BODY = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 13)


def standin(size=512):
    """What the slot shows today (adversaries.tsx, `Portrait`; style.css `.adv-art`): the
    Adversaries nav painting at 96 of 128 px, 80% opacity, centered on the strip color."""
    im = Image.new("RGB", (size, size), STRIP)
    nav = Image.open(NAV).convert("RGBA")
    n = size * 96 // 128
    nav = nav.resize((n, n), Image.LANCZOS)
    alpha = nav.getchannel("A").point(lambda a: a * 8 // 10)
    im.paste(nav, ((size - n) // 2, (size - n) // 2), alpha)
    return im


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
    d.text((tx, y + 14), "Speculators", font=F_TITLE, fill=GOLD)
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


sheet("current", standin(), "today's stand-in at 360x360 (no portrait)")
for id_ in CAP:
    if not (RAW / f"{id_}.png").exists():
        raise SystemExit(f"compose: {id_} has a caption but no draw")
    raw = Image.open(RAW / f"{id_}.png").convert("RGB")
    w, h = raw.size
    s = min(w, h)
    sq = raw.crop(((w - s) // 2, (h - s) // 2, (w - s) // 2 + s, (h - s) // 2 + s))
    sheet(id_, sq, "full draw (square) at 360x360")
