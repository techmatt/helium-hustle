"""The splash screen's excavator, cut from its sheet (art/splash_motion_r1/raw/exc-1.png).

    python experiments/results/637_splash_background_and_motion/art/pieces.py

Writes web/src/assets/splash/excavator_body.webp (its long shadow on the ground with it) and
excavator_arm.webp, at twice their size in the 2560-wide painting. Prints where each sits in the
machine's own box, in percent, for web/src/ui/splashScene.ts.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

REPO = Path(__file__).resolve().parents[4]
SHEET = REPO / "art/splash_motion_r1/raw/exc-1.png"
OUT = REPO / "web/src/assets/splash"

SCALE = 0.125  # sheet pixels to painting pixels: how far off the machine stands
SHIP = 2  # shipped pixels to a painting pixel
LIGHT = (0.86, 0.83, 0.80)  # the sheet's light brought down to the painting's at that distance
SHADOW = (14, 9, 8, 215)  # the color and weight of the habitat's own shadow

SPLIT = 870  # the arm is left of this, the body right
ARM_PIVOT = (793, 617)
BODY_JOINT = (949, 557)
GROUND = 750  # the foot of the tracks
# the machine's box, in body coordinates: the arm's reach at the left, the shadow's end at the right
BOX = (195, 215, 2010, 790)


def cut(im):
    """Green taken out: alpha from how green a pixel is over its other colors."""
    a = np.asarray(im.convert("RGB"), dtype=np.float32)
    over = a[..., 1] - np.maximum(a[..., 0], a[..., 2])
    alpha = 1 - np.clip((over - 12) / 120, 0, 1)
    rgb = a.copy()
    rgb[..., 1] = np.minimum(a[..., 1], np.maximum(a[..., 0], a[..., 2]))
    rgb *= np.array(LIGHT)
    rgb[alpha < 0.02] = 0
    return Image.fromarray(np.clip(np.dstack([rgb, alpha * 255]) + 0.5, 0, 255).astype(np.uint8), "RGBA")


def ship(im, name):
    k = SCALE * SHIP
    # premultiplied, so the edges carry no dark fringe
    im = im.convert("RGBa").resize((round(im.width * k), round(im.height * k)), Image.LANCZOS).convert("RGBA")
    f = OUT / f"{name}.webp"
    im.save(f, quality=90, method=6)
    print(name, im.size, f.stat().st_size)


def main():
    sheet = cut(Image.open(SHEET))
    w, h = BOX[2] - BOX[0], BOX[3] - BOX[1]
    pct = lambda v, of: round(100 * v / of, 3)

    shadow = Image.new("RGBA", (w, h), SHADOW[:3] + (0,))
    d = ImageDraw.Draw(shadow)
    g, x = GROUND - BOX[1], lambda v: v - BOX[0]
    # low sun from the left: a long flat shape, its top edge the hull's, thinning to the right
    d.polygon([(x(950), g - 26), (x(1590), g - 50), (x(1960), g - 20), (x(1900), g + 4), (x(1560), g + 20), (x(990), g + 20), (x(945), g)], fill=SHADOW)
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    body = Image.new("RGBA", (w, h))
    body.alpha_composite(sheet.crop((SPLIT, 0, sheet.width, sheet.height)), (SPLIT - BOX[0], 0), (0, BOX[1]))
    shadow.alpha_composite(body)
    bb = shadow.getbbox()
    ship(shadow.crop(bb), "excavator_body")
    print("body at", pct(bb[0], w), pct(bb[1], h), "width", pct(bb[2] - bb[0], w))

    arm = sheet.crop((0, 0, SPLIT, sheet.height))
    ab = arm.getbbox()
    ship(arm.crop(ab), "excavator_arm")
    ax, ay = ab[0] - ARM_PIVOT[0] + BODY_JOINT[0] - BOX[0], ab[1] - ARM_PIVOT[1] + BODY_JOINT[1] - BOX[1]
    print("arm at", pct(ax, w), pct(ay, h), "width", pct(ab[2] - ab[0], w))
    print("pivot", pct(ARM_PIVOT[0] - ab[0], ab[2] - ab[0]), pct(ARM_PIVOT[1] - ab[1], ab[3] - ab[1]))
    print("box", pct(w * SCALE, 2560), pct(h * SCALE, 1440), "ground at", pct(g, h))


if __name__ == "__main__":
    main()
