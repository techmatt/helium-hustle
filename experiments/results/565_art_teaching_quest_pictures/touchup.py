"""565: paints out small blemishes in two draws. The untouched draw stays beside each as <id>.try1.png.

Run from the repo root: python experiments/results/565_art_teaching_quest_pictures/touchup.py
runs_itself-aerial: two speck-sized astronauts by the half-built dome (the round shows no people)
and lettering-like smudges on the far excavator. electric_sheep-asleep: vent slots on the dark rack
that read as faint glyphs, and its lit row of uneven ticks, smoothed along the slats. Coordinates
fit these two draws only: it always starts from .try1, so a rerun gives the same picture, and it
stops if a .try2 shows that the draw was redone since.
"""
import shutil
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

RAW = Path(__file__).resolve().parents[3] / "art" / "act2_pictures_r3" / "raw"


def load(draw_id):
    keep = RAW / f"{draw_id}.try1.png"
    if (RAW / f"{draw_id}.try2.png").exists():
        raise SystemExit(f"{draw_id} was redrawn: this touch-up no longer fits it")
    if not keep.exists():
        shutil.copy(RAW / f"{draw_id}.png", keep)
    return Image.open(keep).convert("RGB")


def soft_paste(im, patch, box, feather=1.0):
    """Pastes patch (the box's size) with a soft edge."""
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rectangle((box[0], box[1], box[2] - 1, box[3] - 1), fill=255)
    mask = mask.filter(ImageFilter.GaussianBlur(feather))
    full = im.copy()
    full.paste(patch, box[:2])
    return Image.composite(full, im, mask)


def clone(im, box, dx, dy):
    return soft_paste(im, im.crop((box[0] + dx, box[1] + dy, box[2] + dx, box[3] + dy)), box)


def fill_down(im, box):
    """Fills the box by blending the row above it into the row below it."""
    a = np.asarray(im).astype(float)
    x0, y0, x1, y1 = box
    t = np.linspace(0, 1, y1 - y0)[:, None, None]
    fill = a[y0 - 1, x0:x1][None] * (1 - t) + a[y1, x0:x1][None] * t
    out = a.copy()
    out[y0:y1, x0:x1] = fill
    return Image.fromarray(out.round().astype("uint8"))


im = load("runs_itself-aerial")
im = clone(im, (1157, 240, 1169, 263), -13, 0)
im = clone(im, (1171, 306, 1182, 322), 14, 3)
for box in ((216, 350, 243, 361), (251, 345, 262, 358), (248, 325, 260, 334)):
    im = fill_down(im, box)
im = clone(im, (261, 350, 275, 357), 0, -7)
im.save(RAW / "runs_itself-aerial.png")

im = load("electric_sheep-asleep")
a = np.asarray(im)
H, W = a.shape[:2]
ys, xs = np.mgrid[0:H, 0:W]
# The slats fall to the right, less steeply lower down.
slope = np.interp(ys, [215, 390, 540], [0.17, 0.10, 0.04])
samples = [a[np.clip(np.round(ys + slope * d).astype(int), 0, H - 1), np.clip(xs + d, 0, W - 1)]
           for d in range(-16, 17, 2)]
smooth = Image.fromarray(np.median(np.stack(samples), axis=0).astype("uint8"))
mask = Image.new("L", im.size, 0)
d = ImageDraw.Draw(mask)
d.polygon([(628, 222), (766, 246), (766, 372), (628, 362)], fill=255)
d.polygon([(628, 422), (766, 432), (766, 520), (628, 520)], fill=255)
im = Image.composite(smooth, im, mask.filter(ImageFilter.GaussianBlur(2)))
bar = Image.fromarray(np.mean(np.stack(samples), axis=0).astype("uint8"))
mask = Image.new("L", im.size, 0)
ImageDraw.Draw(mask).polygon([(626, 374), (764, 387), (764, 412), (626, 401)], fill=255)
im = Image.composite(bar, im, mask.filter(ImageFilter.GaussianBlur(1)))
im.save(RAW / "electric_sheep-asleep.png")
print("touched up runs_itself-aerial, electric_sheep-asleep")
