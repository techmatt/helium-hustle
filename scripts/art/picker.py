"""Builds an art round's picker: art/pickers/<round>/manifest.json beside one JPEG per option.

    python scripts/art/picker.py --round <name> --captions <captions.json>
        [--crop 16:9|none] [--width 1600] [--title "..."] [--out <dir>]

Option images come from art/<round>/raw/<row>-<key>.png (gen.mjs's draw ids), each written as
<row>-<key>.jpg. --crop 16:9 (default) shows a story slide as the game does: the 16:9 center crop;
none keeps the whole picture. --width is the JPEG's width. --out writes somewhere other than
art/pickers/<round>/ (a test). Needs Pillow.

captions.json:
    {"title": "...", "intro": "...",                 title optional (--title wins, else the round)
     "rows": [{"id": "s2_3", "label": "...",         the row: what is being picked
               "note": "...",                        optional, shown under the row label
               "current": {"image": "<path>", "label": "..."},
                   optional: the image in use now, shown first with key "current"; a path
                   relative to the repo root or absolute, cropped and sized like the rest
               "options": {"1": "label", "2": "label"}}]}
"""
import argparse
import json
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[2]


def crop_16x9(im):
    w, h = im.size
    if w * 9 >= h * 16:
        nw = h * 16 // 9
        x = (w - nw) // 2
        return im.crop((x, 0, x + nw, h))
    nh = w * 9 // 16
    y = (h - nh) // 2
    return im.crop((0, y, w, y + nh))


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--round", required=True)
    ap.add_argument("--captions", required=True, type=Path)
    ap.add_argument("--crop", choices=["16:9", "none"], default="16:9")
    ap.add_argument("--width", type=int, default=1600)
    ap.add_argument("--title")
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()

    raw = REPO / "art" / a.round / "raw"
    out = a.out or REPO / "art" / "pickers" / a.round
    caps = json.loads(a.captions.read_text(encoding="utf-8"))

    def write_jpg(src, name):
        im = Image.open(src).convert("RGB")
        if a.crop == "16:9":
            im = crop_16x9(im)
        w, h = im.size
        im.resize((a.width, round(h * a.width / w)), Image.LANCZOS).save(out / name, quality=88)
        return name

    missing = [
        f"{r['id']}-{k}.png" for r in caps["rows"] for k in r["options"] if not (raw / f"{r['id']}-{k}.png").exists()
    ]
    if missing:
        raise SystemExit(f"picker: missing in {raw}: {', '.join(missing)}")
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for r in caps["rows"]:
        opts = []
        if "current" in r:
            src = Path(r["current"]["image"])
            src = src if src.is_absolute() else REPO / src
            opts.append({"key": "current", "image": write_jpg(src, f"{r['id']}-current.jpg"), "label": r["current"]["label"]})
        for key, label in r["options"].items():
            name = f"{r['id']}-{key}"
            opts.append({"key": key, "image": write_jpg(raw / f"{name}.png", f"{name}.jpg"), "label": label})
        row = {"id": r["id"], "label": r["label"]}
        if "note" in r:
            row["note"] = r["note"]
        row["options"] = opts
        rows.append(row)
    manifest = {
        "name": a.round,
        "title": a.title or caps.get("title") or a.round,
        "intro": caps["intro"],
        "rows": rows,
    }
    text = json.dumps(manifest, indent=1, ensure_ascii=False) + "\n"
    (out / "manifest.json").write_bytes(text.encode("utf-8"))
    print(len(rows), "rows,", sum(len(r["options"]) for r in rows), "options ->", out)


if __name__ == "__main__":
    main()
