"""Builds picker new_buildings_art_r1 from captions.json and the round's draws.

Run from the repo root, after gen.mjs (the cards, portrait and scenes recipes) and
glyphs/glyphs.mjs:  python experiments/results/274_art_new_buildings/picker.py

Per option, by the row's kind:
- card: art/new_buildings_art_r1/raw/<row>-<n>.png gives art/new_buildings_art_r1/<row>-<n>_cut.png
  (trimmed cut-out) and <row>-<n>_192.png (the card picture as 020 ships building art: its tight
  crop, 192 px, 2x the card's 96 px box); the picker image is the cut-out large on the dark card
  color, then the 96 px card picture at 1x on the dark and the light card (097's layout).
- nav: a trimmed cut-out (<row>-<n>_cut.png, 256 px) large on the dark card, then at 48 and the
  nav's 24 px on the dark and light card, beside two shipped nav icons (Research, Launch Pads).
- portrait: the draw at 360 px, then at the card's 128 px on the dark card.
- slide: the 16:9 center crop the story view shows, 1600 px wide.
- glyph: glyphs.mjs's SVG (the chip at 96, 44, 22 and 14 px on the dark card, 44 and 22 on the light).
Writes art/pickers/new_buildings_art_r1/manifest.json (no row has a default) and
out/274_art_new_buildings/overview.jpg (every card option at 96 px).
"""
import importlib.util
import json
import pathlib
import sys

from PIL import Image, ImageDraw

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
spec = importlib.util.spec_from_file_location("p020", REPO / "experiments/results/020_building_card_art/process.py")
p020 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p020)

ROUND = "new_buildings_art_r1"
RAW = REPO / "art" / ROUND / "raw"
SET = REPO / "art" / ROUND
PICK = REPO / "art" / "pickers" / ROUND
OUT = REPO / "out" / "274_art_new_buildings"
CAPS = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
DARK, LIGHT = p020.CARDS["dark"], p020.CARDS["light"]
BG = (24, 24, 28)
BIG = 400


def cut_of(src):
    im = Image.open(src).convert("RGBA")
    if im.getchannel("A").getextrema()[0] > 0:
        print(f"picker: {src.name}: no transparency, keyed the white out")
        im = p020.key_white(im)
    box = im.getchannel("A").point(lambda x: 255 if x > 24 else 0).getbbox()
    return im.crop(box)


def card_image(cut, thumb):
    w, h = BIG + 24 + 96 + 32 + 16, BIG + 32
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    d.rectangle([8, 8, 8 + BIG + 16, 8 + BIG + 16], fill=DARK)
    t = cut.copy()
    t.thumbnail((BIG, BIG), Image.LANCZOS)
    img.paste(t, (16 + (BIG - t.width) // 2, 16 + (BIG - t.height) // 2), t)
    x = BIG + 40
    small = thumb.resize((96, 96), Image.LANCZOS)
    for i, color in enumerate((DARK, LIGHT)):
        y = 8 + i * 128
        d.rectangle([x - 8, y, x + 96 + 8, y + 96 + 16], fill=color)
        img.paste(small, (x, y + 8), small)
    return img


def nav_image(cut, others):
    """The tile icon large on the dark card, then at the nav's 24 px (and 48 px) on the dark and
    light card, beside two shipped nav icons at 24 px for scale and style."""
    w, h = 256 + 16 + 200 + 24, 256 + 16
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    d.rectangle([8, 8, 8 + 256, 8 + 256], fill=DARK)
    t = cut.copy()
    t.thumbnail((232, 232), Image.LANCZOS)
    img.paste(t, (20 + (232 - t.width) // 2, 20 + (232 - t.height) // 2), t)
    x0 = 256 + 24
    for i, color in enumerate((DARK, LIGHT)):
        y = 8 + i * 132
        d.rectangle([x0, y, x0 + 200, y + 124], fill=color)
        m = cut.copy()
        m.thumbnail((48, 48), Image.LANCZOS)
        img.paste(m, (x0 + 12, y + 12), m)
        for j, icon in enumerate([cut, *others]):
            s = icon.copy()
            s.thumbnail((24, 24), Image.LANCZOS)
            img.paste(s, (x0 + 12 + j * 36, y + 84), s)
    return img


NAV_SHIPPED = [REPO / "art" / "nav_horizon" / "icons" / f"{n}_paint.png" for n in ("research", "launch_pads")]


def portrait_image(src):
    im = Image.open(src).convert("RGB")
    img = Image.new("RGB", (360 + 16 + 128 + 32, 376), BG)
    img.paste(im.resize((360, 360), Image.LANCZOS), (8, 8))
    d = ImageDraw.Draw(img)
    d.rectangle([376, 8, 376 + 128 + 16, 8 + 128 + 16], fill=DARK)
    img.paste(im.resize((128, 128), Image.LANCZOS), (384, 16))
    return img


def slide_image(src):
    im = Image.open(src).convert("RGB")
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        im = im.crop(((w - nw) // 2, 0, (w - nw) // 2 + nw, h))
    else:
        nh = w * 9 // 16
        im = im.crop((0, (h - nh) // 2, w, (h - nh) // 2 + nh))
    return im.resize((1600, 900), Image.LANCZOS)


def main():
    PICK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    rows, missing, thumbs = [], [], []
    for row in CAPS["rows"]:
        opts = []
        for key, label in row["options"].items():
            stem = f"{row['id']}-{key}"
            if row["kind"] == "glyph":
                name = f"{stem}.svg"
                if not (PICK / name).exists():
                    missing.append(name)
                    continue
            else:
                src = RAW / f"{stem}.png"
                if not src.exists():
                    missing.append(src.name)
                    continue
                name = f"{stem}.jpg"
                if row["kind"] == "card":
                    cut = cut_of(src)
                    cut.thumbnail((600, 600), Image.LANCZOS)
                    cut.save(SET / f"{stem}_cut.png")
                    thumb = p020.tight(cut).resize((p020.SIDE, p020.SIDE), Image.LANCZOS)
                    thumb.save(SET / f"{stem}_192.png")
                    thumbs.append(thumb)
                    img = card_image(cut, thumb)
                elif row["kind"] == "nav":
                    cut = cut_of(src)
                    cut.thumbnail((256, 256), Image.LANCZOS)
                    cut.save(SET / f"{stem}_cut.png")
                    img = nav_image(cut, [cut_of(p) for p in NAV_SHIPPED])
                elif row["kind"] == "portrait":
                    img = portrait_image(src)
                else:
                    img = slide_image(src)
                img.save(PICK / name, quality=90)
            opts.append({"key": key, "image": name, "label": label})
        out = {"id": row["id"], "label": row["label"], "options": opts}
        if row.get("note"):
            out["note"] = row["note"]
        rows.append(out)
    manifest = {
        "name": ROUND,
        "title": "Art for the new buildings, projects, story slides and chips",
        "intro": "Everything the game shows with no art today: building and project card pictures (each shown large, then at the card's 96 px on the dark and light card), the Rival AIs' card portrait, eight painted nav icons (large, then at the nav's 24 px beside two shipped icons), four story slides (as the 16:9 slide shows them) and research and resource chips (at their game sizes). Pick the one you like in each row; leave a row empty to redraw it. Nothing is wired into the game yet.",
        "rows": rows,
    }
    (PICK / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if thumbs:
        cols = 12
        sheet = Image.new("RGB", (cols * 104, ((len(thumbs) + cols - 1) // cols) * 104), DARK)
        for i, t in enumerate(thumbs):
            s = t.resize((96, 96), Image.LANCZOS)
            sheet.paste(s, ((i % cols) * 104 + 4, (i // cols) * 104 + 4), s)
        sheet.save(OUT / "overview.jpg", quality=90)
    n = sum(len(r["options"]) for r in rows)
    print(f"picker: {len(rows)} rows, {n} options, {len(missing)} missing")
    for m in missing:
        print(f"  missing {m}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
