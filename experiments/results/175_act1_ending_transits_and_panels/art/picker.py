"""Writes the picker art/pickers/scene_panels_r2/ for 175's end-of-Act-1 scene panels (172's
picker.py with round 2's paths and texts): one row per slide,
one option per kept candidate (process.py's art/scene_panels_r2/web/<slide>-<n>.webp), keyed
"1", "2", "3", labeled from captions.json. Nothing selected, no default; the first option is
the panel the game ships until Matt picks. Each option image is a 1280x720 mock of the slide
as the game shows it: the 16:9 panel, a dark fade band at its foot with the slide's text in a
light sans font, or for a card the act title across the center. Slide text is read from
content/scenes.json (and the quest story it points into), so it tracks the content. Also writes
overview.png in out/175_act1_ending_transits_and_panels/: a contact sheet of every candidate, small. Run after process.py.
"""

import json
import pathlib
import re

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
WEB = REPO / "art" / "scene_panels_r2" / "web"
PICK = REPO / "art" / "pickers" / "scene_panels_r2"
W, H = 1280, 720
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
DRAWS = json.loads((HERE / "prompts.json").read_text(encoding="utf-8"))["draws"]
SLIDES = list(dict.fromkeys(k.rsplit("-", 1)[0] for k in DRAWS))
FONTS = pathlib.Path("C:/Windows/Fonts")


def font(size: int, light: bool = True) -> ImageFont.FreeTypeFont:
    for name in (["segoeuil.ttf", "segoeui.ttf"] if light else ["segoeui.ttf"]):
        if (FONTS / name).exists():
            return ImageFont.truetype(str(FONTS / name), size)
    return ImageFont.load_default()


def slide_texts() -> dict[str, dict]:
    """slide id -> {"card": bool, "text": str} from content/scenes.json."""
    scenes = json.loads((REPO / "content" / "scenes.json").read_text(encoding="utf-8"))
    events = {e["id"]: e for e in json.loads((REPO / "content" / "events.json").read_text(encoding="utf-8"))}
    acts = {a["act"]: a["name"] for a in json.loads((REPO / "content" / "acts.json").read_text(encoding="utf-8"))}
    out = {}
    for sc in scenes:
        for s in sc["slides"]:
            if s.get("card"):
                # The game's card: "Act N: <name>" from acts.json, a row's own title where it has one.
                out[s["id"]] = {"card": True, "text": s.get("title") or f"Act {sc['act']}: {acts[sc['act']]}"}
                continue
            text = s.get("text", "")
            if not text and "from" in s:
                story = events.get(s["from"].get("quest"), {}).get("story", "")
                paras = [p.strip() for p in re.split(r"\n\s*\n", story) if p.strip() and p.strip() != "--"]
                i = s["from"].get("paragraph", 0)
                text = paras[i] if i < len(paras) else ""
            out[s["id"]] = {"card": False, "text": text}
    return out


def wrap(d: ImageDraw.ImageDraw, text: str, f, width: int) -> list[str]:
    lines, cur = [], ""
    for word in text.split():
        t = f"{cur} {word}".strip()
        if d.textlength(t, font=f) <= width:
            cur = t
        else:
            lines.append(cur)
            cur = word
    if cur:
        lines.append(cur)
    return lines


def mock(src: pathlib.Path, info: dict) -> Image.Image:
    im = Image.open(src).convert("RGB").resize((W, H), Image.LANCZOS).convert("RGBA")
    shade = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shade)
    if info["card"]:
        # A soft dark wash across the middle for the title.
        for y in range(H):
            a = max(0.0, 1 - abs(y - H * 0.55) / (H * 0.22))
            sd.line([(0, y), (W, y)], fill=(0, 0, 0, int(120 * a)))
    else:
        top = int(H * 0.62)
        for y in range(top, H):
            a = min(1.0, (y - top) / (H * 0.16))
            sd.line([(0, y), (W, y)], fill=(4, 4, 8, int(215 * a)))
    im = Image.alpha_composite(im, shade)
    d = ImageDraw.Draw(im)
    if info["card"]:
        f = font(64)
        tw = d.textlength(info["text"], font=f)
        d.text(((W - tw) / 2, H * 0.55 - 40), info["text"], font=f, fill=(238, 232, 220))
    else:
        f = font(22)
        lines = wrap(d, info["text"], f, int(W * 0.72))
        lh = 31
        y = H - 40 - lh * len(lines)
        for ln in lines:
            d.text((W * 0.14, y), ln, font=f, fill=(232, 226, 214))
            y += lh
    return im.convert("RGB")


def main() -> None:
    PICK.mkdir(parents=True, exist_ok=True)
    texts = slide_texts()
    rows, sheet = [], []
    for slide in SLIDES:
        info = texts.get(slide, {"card": slide.endswith("_card"), "text": ""})
        opts = []
        for src in sorted(WEB.glob(f"{slide}-*.webp"), key=lambda p: int(p.stem.rsplit("-", 1)[1])):
            key = src.stem.rsplit("-", 1)[1]
            if src.stem not in CAP:
                raise SystemExit(f"picker: no caption for {src.stem} in captions.json")
            name = f"{src.stem}.jpg"
            mock(src, info).save(PICK / name, quality=86, optimize=True)
            opts.append({"key": key, "image": name, "label": CAP[src.stem]})
            sheet.append((src, src.stem))
        if not opts:
            print(f"picker: {slide}: no candidates, row left out")
            continue
        words = " ".join(info["text"].split()[:7])
        label = f"{slide}: {words}" + ("" if info["card"] else "...")
        rows.append({"id": slide, "label": label, "options": opts})
    manifest = {
        "name": "scene_panels_r2",
        "title": "End of Act 1 scene panels, round 2 (faint transits)",
        "intro": ("New full-screen panels for the end of Act 1 under your faint-transits ruling: "
                  "slides a1_end1 to a1_end4 with their final text, and the Act 2 card (its round 1 "
                  "panel showed the void). No void, no dark patch, no ships; a transit or light-curve "
                  "hint appears only small. Each option is the panel cropped to 16:9 as the game "
                  "shows it, with a mock of the dark text band and the slide's text, or for the card "
                  "the act title, drawn over it. Pick one per slide. The first option of each row is "
                  "what the game shows until you pick."),
        "rows": rows,
    }
    (PICK / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"picker: {len(rows)} rows, {sum(len(r['options']) for r in rows)} options")

    # overview.png: every candidate at 240x135, one row per slide.
    tw, th, pad = 240, 135, 8
    cols = max((sum(1 for _, s in sheet if s.rsplit("-", 1)[0] == sl) for sl in SLIDES), default=1)
    f = font(13, light=False)
    ov = Image.new("RGB", (110 + cols * (tw + pad), pad + len(SLIDES) * (th + 22)), "#16161a")
    d = ImageDraw.Draw(ov)
    for r, sl in enumerate(SLIDES):
        y = pad + r * (th + 22)
        d.text((8, y + th / 2 - 8), sl, font=f, fill="#a39e96")
        for c, (src, stem) in enumerate([x for x in sheet if x[1].rsplit("-", 1)[0] == sl]):
            x = 110 + c * (tw + pad)
            ov.paste(Image.open(src).convert("RGB").resize((tw, th), Image.LANCZOS), (x, y))
            d.text((x, y + th + 2), stem, font=f, fill="#a39e96")
    (REPO / "out" / "175_act1_ending_transits_and_panels").mkdir(parents=True, exist_ok=True)
    ov.save(REPO / "out" / "175_act1_ending_transits_and_panels" / "overview.png", optimize=True)
    print("picker: overview.png")


if __name__ == "__main__":
    main()
