"""Makes a splash background round's full-size paintings: art/<round>/final/<key>.png, 2560 x 1440.

    python experiments/results/631_splash_background_art_r1/art/finish.py <realesrgan-ncnn-vulkan.exe> [--round=splash_background_r2] [<key> ...]

The image tool draws at most 1672 x 941, soft in a 2560-wide window, so each original
(art/<round>/raw/bg-<key>.png; round 1 unless --round says) goes through Real-ESRGAN (realesrgan-x4plus, release
v0.2.5.0 of github.com/xinntao/Real-ESRGAN, the ncnn-vulkan Windows build) and is brought down to
2560 wide. In smooth, dark places the model invents scratches, and it darkens the black sky around a
star, so there the plain resize is used: the two are mixed by how much detail and light the original
has nearby. PATCHES smooths away small flaws of an original (garbled lettering) first.
With no keys, every original without a newer final is done (~15 s each on Matt's GPU).
"""
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

REPO = Path(__file__).resolve().parents[4]
W, H = 2560, 1440
# round 1's key: boxes on the original filled from their left and right edges
PATCHES = {"lamps": [(1100, 471, 1113, 475)]}


def fit(im):
    """The 16:9 center crop at 2560 x 1440."""
    w, h = im.size
    cw = min(w, h * 16 / 9)
    ch = cw * 9 / 16
    x, y = (w - cw) / 2, (h - ch) / 2
    return im.resize((W, H), Image.LANCZOS, box=(x, y, x + cw, y + ch))


def patch(im, box):
    x0, y0, x1, y1 = box
    a = np.asarray(im, dtype=np.float32).copy()
    t = np.linspace(0, 1, x1 - x0)[None, :, None]
    a[y0:y1, x0:x1] = a[y0:y1, x0 - 1 : x0] * (1 - t) + a[y0:y1, x1 : x1 + 1] * t
    return Image.fromarray(a.round().astype(np.uint8))


def finish(exe, raw, out, patches):
    work = REPO / "out/splash_up" / out.parent.parent.name
    work.mkdir(parents=True, exist_ok=True)
    src, big = work / f"{out.stem}.png", work / f"{out.stem}_x4.png"
    im = Image.open(raw).convert("RGB")
    for box in patches.get(out.stem, []):
        im = patch(im, box)
    im.save(src)
    subprocess.run([exe, "-i", str(src), "-o", str(big), "-n", "realesrgan-x4plus", "-s", "4"], check=True, capture_output=True)
    plain = np.asarray(fit(im), dtype=np.float32)
    sharp = np.asarray(fit(Image.open(big).convert("RGB")), dtype=np.float32)
    gray = plain.mean(axis=2)
    detail = np.sqrt(np.maximum(gaussian_filter(gray**2, 6) - gaussian_filter(gray, 6) ** 2, 0))
    mix = gaussian_filter(np.clip((detail - 2.5) / 5, 0, 1) * np.clip((gaussian_filter(gray, 6) - 12) / 8, 0, 1), 4)[..., None]
    Image.fromarray(np.clip(sharp * mix + plain * (1 - mix) + 0.5, 0, 255).astype(np.uint8)).save(out)


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    exe, rest = str(Path(sys.argv[1]).resolve()), sys.argv[2:]
    name = next((a.removeprefix("--round=") for a in rest if a.startswith("--round=")), "splash_background_r1")
    keys = [a for a in rest if not a.startswith("--")]
    folder = REPO / "art" / name
    patches = PATCHES if name == "splash_background_r1" else {}
    (folder / "final").mkdir(exist_ok=True)
    for raw in sorted((folder / "raw").glob("bg-*.png")):
        key = raw.stem.removeprefix("bg-")
        if ".try" in key or (keys and key not in keys):
            continue
        out = folder / "final" / f"{key}.png"
        if not keys and out.exists() and out.stat().st_mtime > raw.stat().st_mtime:
            continue
        finish(exe, raw, out, patches)
        print(key, Image.open(raw).size, "->", (W, H), flush=True)


if __name__ == "__main__":
    main()
