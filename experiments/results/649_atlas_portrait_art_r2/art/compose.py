"""The picker of round atlas_portrait_r2, from shots.mjs's captures.

python experiments/results/649_atlas_portrait_art_r2/art/compose.py
Writes art/pickers/atlas_portrait_r2/: manifest.json, one JPEG per option of captions.json, and
index.html, the same pictures on one page unscaled. Each picture: the candidate large over the
baseline (slide atlas_2 as it ships, labeled) and the speculators' portrait; at the right, pixel for
pixel, the two adversaries' cards (their tops) and system cards (their tops), dark over light.
"""
import html
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
ROUND = "atlas_portrait_r2"
SHOTS = REPO / "out" / "649_atlas_portrait_art_r2" / "shots"
OUT = REPO / "art" / "pickers" / ROUND
BACK = {"dark": (21, 20, 22), "light": (236, 232, 224)}
GAP, PAD, LABEL = 12, 16, 30
BIG, LOW = 972, 342  # the candidate; the height of the pair under it
SLIDE = 608  # the 16:9 slide at LOW
CARD_H, SYSTEM_H = 188, 246


def rgb(path):
    return Image.open(path).convert("RGB")


def theme_block(key, theme):
    """ATLAS's card over the speculators', then the two system cards side by side."""
    atlas, spec = (rgb(SHOTS / f"{k}_card_{theme}.png").crop((0, 0, 854, CARD_H)) for k in (key, "speculators"))
    systems = [rgb(SHOTS / f"{k}_system_{theme}.png").crop((0, 0, 560, SYSTEM_H)) for k in (key, "speculators")]
    block = Image.new("RGB", (2 * 560 + GAP + 2 * PAD, 2 * CARD_H + SYSTEM_H + 2 * GAP + 2 * PAD), BACK[theme])
    block.paste(atlas, (PAD, PAD))
    block.paste(spec, (PAD, PAD + CARD_H + GAP))
    for n, im in enumerate(systems):
        block.paste(im, (PAD + n * (560 + GAP), PAD + 2 * (CARD_H + GAP)))
    return block


def large(key):
    if key != "current":
        return rgb(REPO / "art" / ROUND / "raw" / f"atlas-{key}.png").resize((BIG, BIG), Image.LANCZOS)
    im = Image.open(REPO / "web" / "src" / "assets" / "nav" / "adversaries.webp").convert("RGBA")
    im = im.resize((BIG, BIG * im.height // im.width), Image.LANCZOS)
    base = Image.new("RGB", (BIG, BIG), (40, 39, 43))
    base.paste(im, (0, (BIG - im.height) // 2), im)
    return base


def main():
    caps = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    slide = rgb(REPO / "web" / "src" / "assets" / "scenes" / "atlas_2.webp").resize((SLIDE, LOW), Image.LANCZOS)
    speculators = rgb(REPO / "art" / "adversary_art_r2" / "raw" / "huddle.png").resize((LOW, LOW), Image.LANCZOS)
    font = ImageFont.truetype("segoeui.ttf", 18)
    options = []
    for key, label in caps["options"].items():
        blocks = [theme_block(key, t) for t in ("dark", "light")]
        h = sum(b.height for b in blocks)
        sheet = Image.new("RGB", (BIG + GAP + blocks[0].width, max(h, BIG + LABEL + LOW)), BACK["dark"])
        sheet.paste(large(key), (0, 0))
        draw = ImageDraw.Draw(sheet)
        for x, im, text in ((0, slide, "Baseline: story slide atlas_2"), (SLIDE + GAP, speculators, "The speculators' portrait")):
            draw.text((x + 4, BIG + 2), text, font=font, fill=(232, 228, 220))
            sheet.paste(im, (x, BIG + LABEL))
        y = 0
        for b in blocks:
            sheet.paste(b, (BIG + GAP, y))
            y += b.height
        sheet.save(OUT / f"{key}.jpg", quality=92, subsampling=0)
        options.append({"key": key, "image": f"{key}.jpg", "label": label})
        print(key, sheet.size)
    manifest = {"name": ROUND, "title": caps["title"], "intro": caps["intro"], "rows": [{**caps["row"], "options": options}]}
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    parts = "\n".join(
        f'<h2>{html.escape(o["key"])}: {html.escape(o["label"])}</h2>\n<img src="{o["image"]}" alt="">' for o in options
    )
    (OUT / "index.html").write_text(
        f"""<!doctype html><html lang="en"><meta charset="utf-8"><title>{html.escape(caps["title"])}</title>
<style>body {{ background: #151416; color: #e8e4dc; font: 15px system-ui, sans-serif; margin: 16px; }} h2 {{ font-size: 17px; margin: 32px 0 8px; }} img {{ display: block; max-width: none; }}</style>
<h1>{html.escape(caps["title"])}</h1>
{parts}
</html>
""",
        encoding="utf-8",
        newline="\n",
    )


if __name__ == "__main__":
    main()
