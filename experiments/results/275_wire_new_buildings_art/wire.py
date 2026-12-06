"""275: ships Matt's picks from picker new_buildings_art_r1 (274's round, picked Dec 6, 2026).

    python experiments/results/275_wire_new_buildings_art/wire.py

Reads picks.json (row id -> option key) beside this file and 274's processed files in the
shared art/new_buildings_art_r1/ folder. By the row's kind:
- building or project (content/buildings.json, projects.json): 274's `<row>-<n>_192.png`
  (020's tight 192 px card picture, 2x the card's 96 px box), WebP q88 as 100's projects.py,
  to web/src/assets/buildings|projects/<id>.webp.
- nav icon: 274's trimmed cut-out `<row>-<n>_cut.png`, centered on a transparent square with
  its longest side 240/256 of it (the shipped painted tiles' margin, e.g.
  art/nav_horizon/icons/research_paint.png), 96 px, WebP q90 as 027's images.py, to
  web/src/assets/nav/<id>.webp; the placeholder nav/<id>.svg is deleted.
- the Rival AIs portrait: the raw draw center-cropped square, 384 px (3x the 128 px slot), WebP
  q86 as 160's Speculators portrait, to web/src/assets/adversaries/rivals.webp.
- story slide: the raw draw's 16:9 center crop, 1920 wide, WebP q82 (215's and 261's recipe),
  to web/src/assets/scenes/<stem>.webp.
- research or resource chip: 274's bare 24-unit glyph art/new_buildings_art_r1/glyphs/<id>.<n>.svg
  copied as is to web/src/assets/research/<id>.svg (research.json) or chips/<id>.svg
  (resources.json).
Every pick and source is checked before anything is written. Needs Pillow.
"""
import json
import pathlib
import shutil

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
SET = REPO / "art" / "new_buildings_art_r1"
RAW = SET / "raw"
GLYPHS = SET / "glyphs"
WEB = REPO / "web" / "src" / "assets"
CONTENT = REPO / "content"

NAV = {"programs", "timeline", "earth_lab", "space", "meta", "vault", "dyson", "achievements"}
SLIDES = {"a2_end1", "a2_end2", "a3_card", "drones"}
PORTRAITS = {"rivals"}


def ids(name):
    return {x["id"] for x in json.loads((CONTENT / f"{name}.json").read_text(encoding="utf-8"))}


def crop_16x9(im):
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def nav_tile(cut):
    side = round(max(cut.size) * 256 / 240)
    tile = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    tile.paste(cut, ((side - cut.width) // 2, (side - cut.height) // 2), cut)
    return tile.resize((96, 96), Image.LANCZOS)


def main():
    picks = json.loads((HERE / "picks.json").read_text(encoding="utf-8"))
    kinds = {
        "buildings": ids("buildings"),
        "projects": ids("projects"),
        "research": ids("research"),
        "chips": ids("resources"),
    }
    plan = []  # (kind, id, source)
    for row, key in picks.items():
        if row in NAV:
            plan.append(("nav", row, SET / f"{row}-{key}_cut.png"))
        elif row in SLIDES:
            plan.append(("scenes", row, RAW / f"{row}-{key}.png"))
        elif row in PORTRAITS:
            plan.append(("adversaries", row, RAW / f"{row}-{key}.png"))
        elif row in kinds["buildings"] or row in kinds["projects"]:
            kind = "buildings" if row in kinds["buildings"] else "projects"
            plan.append((kind, row, SET / f"{row}-{key}_192.png"))
        elif row in kinds["research"] or row in kinds["chips"]:
            kind = "research" if row in kinds["research"] else "chips"
            plan.append((kind, row, GLYPHS / f"{row}.{key}.svg"))
        else:
            raise SystemExit(f"{row}: not in content/ (placeholder art is stored only)")
    missing = [str(s) for _, _, s in plan if not s.exists()]
    if missing:
        raise SystemExit(f"missing sources: {missing}")
    counts = {}
    for kind, rid, src in plan:
        folder = WEB / kind
        folder.mkdir(parents=True, exist_ok=True)
        if kind in ("research", "chips"):
            out = folder / f"{rid}.svg"
            shutil.copyfile(src, out)
        elif kind in ("buildings", "projects"):
            im = Image.open(src).convert("RGBA")
            if im.size != (192, 192):
                raise SystemExit(f"{src} is {im.size}, not 192x192")
            out = folder / f"{rid}.webp"
            im.save(out, "WEBP", quality=88, method=6)
        elif kind == "nav":
            out = folder / f"{rid}.webp"
            nav_tile(Image.open(src).convert("RGBA")).save(out, "WEBP", quality=90, method=6)
            placeholder = folder / f"{rid}.svg"
            if placeholder.exists():
                placeholder.unlink()
        elif kind == "adversaries":
            im = Image.open(src).convert("RGB")
            s = min(im.size)
            im = im.crop(((im.width - s) // 2, (im.height - s) // 2, (im.width + s) // 2, (im.height + s) // 2))
            out = folder / f"{rid}.webp"
            im.resize((384, 384), Image.LANCZOS).save(out, "WEBP", quality=86, method=6)
        else:
            im = crop_16x9(Image.open(src).convert("RGB")).resize((1920, 1080), Image.LANCZOS)
            out = folder / f"{rid}.webp"
            im.save(out, "WEBP", quality=82, method=6)
        counts[kind] = counts.get(kind, 0) + 1
        print(f"{rid}: {src.name} -> {out.relative_to(REPO).as_posix()} {out.stat().st_size // 1024} KB")
    print(", ".join(f"{k} {n}" for k, n in counts.items()))


if __name__ == "__main__":
    main()
