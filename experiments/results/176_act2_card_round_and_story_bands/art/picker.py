"""Writes the picker art/pickers/act2_card_r1/ for 176's Act 2 card round (175's picker.py
with this round's paths): one row, the Act 2 card. Its first option ("current") is the card
the game ships now (web/src/assets/scenes/a2_card.webp, scene_panels_r2's pick); then one
option per kept candidate (process.py's art/act2_card_r1/web/a2_card-<n>.webp), keyed "1",
"2", ..., labeled from captions.json. Nothing selected, no default.

Each option image shows the two places the card appears: on top a 1280x720 mock of the card
slide (the 16:9 panel, the act title across the center as the game draws it), under it a mock
of Story's act band (the same painting cropped 3:1 at its center, "ACT 2" and the act's name
at the left). The title is read from content/acts.json. Also writes overview.png in
out/176_act2_card_round_and_story_bands/: a contact sheet of every option, small. Run after process.py.
"""

import json
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[3]
WEB = REPO / "art" / "act2_card_r1" / "web"
CURRENT = REPO / "web" / "src" / "assets" / "scenes" / "a2_card.webp"
PICK = REPO / "art" / "pickers" / "act2_card_r1"
W, H = 1280, 720
BH = W // 3
GAP = 24
CAP = json.loads((HERE / "captions.json").read_text(encoding="utf-8"))
FONTS = pathlib.Path("C:/Windows/Fonts")


def font(size: int, light: bool = True) -> ImageFont.FreeTypeFont:
    for name in (["segoeuil.ttf", "segoeui.ttf"] if light else ["segoeuisb.ttf", "segoeui.ttf"]):
        if (FONTS / name).exists():
            return ImageFont.truetype(str(FONTS / name), size)
    return ImageFont.load_default()


def act_name(act: int) -> str:
    acts = json.loads((REPO / "content" / "acts.json").read_text(encoding="utf-8"))
    return next(a["name"] for a in acts if a["act"] == act)


def card(im: Image.Image, title: str) -> Image.Image:
    im = im.resize((W, H), Image.LANCZOS).convert("RGBA")
    shade = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shade)
    for y in range(H):
        a = max(0.0, 1 - abs(y - H * 0.55) / (H * 0.22))
        sd.line([(0, y), (W, y)], fill=(0, 0, 0, int(120 * a)))
    im = Image.alpha_composite(im, shade)
    d = ImageDraw.Draw(im)
    f = font(64)
    tw = d.textlength(title, font=f)
    d.text(((W - tw) / 2, H * 0.55 - 40), title, font=f, fill=(238, 232, 220))
    return im.convert("RGB")


def band(im: Image.Image, name: str) -> Image.Image:
    """Story's act band: background-size cover, centered, 3:1."""
    w, h = im.size
    bh = w // 3
    y = (h - bh) // 2
    b = im.crop((0, y, w, y + bh)).resize((W, BH), Image.LANCZOS)
    d = ImageDraw.Draw(b)
    d.rectangle([0, 0, W - 1, BH - 1], outline=(110, 80, 30), width=2)
    f1, f2 = font(22, light=False), font(52, light=False)
    cy = BH // 2
    for dx, dy in ((2, 2), (0, 0)):
        col = (0, 0, 0) if dx else None
        d.text((48 + dx, cy - 48 + dy), "A C T   2", font=f1, fill=col or (247, 185, 85))
        d.text((48 + dx, cy - 22 + dy), name, font=f2, fill=col or (243, 238, 230))
    return b


def option(src: pathlib.Path, title: str, name: str) -> Image.Image:
    im = Image.open(src).convert("RGB")
    out = Image.new("RGB", (W, H + GAP + BH), "#16161a")
    out.paste(card(im, title), (0, 0))
    out.paste(band(im, name), (0, H + GAP))
    return out


def main() -> None:
    PICK.mkdir(parents=True, exist_ok=True)
    name = act_name(2)
    title = f"Act 2: {name}"
    srcs = [("current", CURRENT, CAP.get("current", "the card the game shows now"))]
    for src in sorted(WEB.glob("a2_card-*.webp"), key=lambda p: int(p.stem.rsplit("-", 1)[1])):
        if src.stem not in CAP:
            raise SystemExit(f"picker: no caption for {src.stem} in captions.json")
        srcs.append((src.stem.rsplit("-", 1)[1], src, CAP[src.stem]))
    opts = []
    for key, src, label in srcs:
        img = f"a2_card-{key}.jpg"
        option(src, title, name).save(PICK / img, quality=86, optimize=True)
        opts.append({"key": key, "image": img, "label": label})
    manifest = {
        "name": "act2_card_r1",
        "title": "Act 2 card, round 1 (briefing room or the Deep Space Telescope)",
        "intro": ("New candidates for the Act 2 card, which now also paints Act 2's band in "
                  "Story. Two subjects: the briefing room on Earth (astronomers, officials and "
                  "politicians around a table of star charts and light curves, nobody alarmed) "
                  "and the far-side Deep Space Telescope at night (one great segmented mirror in "
                  "its crater). No Swarm, ships, void or drama (the faint-transits ruling). Each "
                  "option shows the card slide as the game draws it, with the act title, and "
                  "under it Story's act band (the same painting cropped 3:1). The first option "
                  "is what the game shows now and keeps until you pick."),
        "rows": [{"id": "a2_card", "label": f"a2_card: {title}", "options": opts}],
    }
    (PICK / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"picker: 1 row, {len(opts)} options")

    # overview.png: every option at 320x180 in rows of three.
    tw, th, pad, cols = 320, 180, 8, 3
    f = font(13, light=False)
    rows = (len(srcs) + cols - 1) // cols
    ov = Image.new("RGB", (pad + cols * (tw + pad), pad + rows * (th + 22)), "#16161a")
    d = ImageDraw.Draw(ov)
    for i, (key, src, _) in enumerate(srcs):
        x, y = pad + (i % cols) * (tw + pad), pad + (i // cols) * (th + 22)
        ov.paste(Image.open(src).convert("RGB").resize((tw, th), Image.LANCZOS), (x, y))
        d.text((x, y + th + 2), f"a2_card-{key}", font=f, fill="#a39e96")
    (REPO / "out" / "176_act2_card_round_and_story_bands").mkdir(parents=True, exist_ok=True)
    ov.save(REPO / "out" / "176_act2_card_round_and_story_bands" / "overview.png", optimize=True)
    print("picker: overview.png")


if __name__ == "__main__":
    main()
