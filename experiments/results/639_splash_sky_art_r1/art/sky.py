"""Paints new skies into the splash screen's painting (art/splash_background_r2/final/behind.png).

    python experiments/results/639_splash_sky_art_r1/art/sky.py [<key> ...]

Writes art/splash_sky_r1/final/<key>.png, 2560 x 1440, and checks each: every pixel that is not sky
(hills, ground, buildings, Earth's whole disk, the beacon's glow) is the original's. The original's sky is
plain black, so a sky is light added to it, where `sky_mask` says there is sky; its own stars are taken out first.
What sets one sky apart from another is in SKIES. The same script always paints the same picture.
"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation, distance_transform_edt, label, map_coordinates

REPO = Path(__file__).resolve().parents[4]
SRC = REPO / "art/splash_background_r2/final/behind.png"
OUT = REPO / "art/splash_sky_r1/final"
W, H = 2560, 1440
DARK = 10  # the sky's own noise and the soft edge of a hill are no brighter than this

EARTH = (1737.0, 521.5, 162.5)  # center and radius; its dark side is nearly as black as the sky
BEACON = (2249, 793, 78)  # its light patch (splashScene.ts) holds the sky round it, so nothing is painted there
SHUTTLE = [(2572.8, 604.8), (2355.2, 288.0), (2022.4, 100.8)]  # splashScene.ts: start, bend, end
TITLE = (1480, 360)  # kept quiet up to here; the title ends at (1087, 327) of the painting in a 2560 x 1330 window

WARM, WHITE, COOL = np.array([1.0, 0.84, 0.66]), np.array([1.0, 0.98, 0.95]), np.array([0.76, 0.87, 1.0])

# stars: how many, and how bright the brightest few may be. bright: stars of their own, apart from each other.
# band: how bright (levels of 255), how many stars it adds, how deep its dark lanes are.
SKIES = {
    "stars": {"seed": 11, "stars": 2300, "bright": 34},
    "faintband": {"seed": 23, "stars": 1500, "bright": 26, "band": {"glow": 15, "stars": 5000, "lanes": 0.55}},
    "band": {"seed": 23, "stars": 1500, "bright": 26, "band": {"glow": 36, "stars": 11000, "lanes": 0.75}},
    "orion": {"seed": 42, "stars": 1900, "bright": 14, "orion": {"at": (1440, 565), "scale": 24, "lean": 20}},
}

# Orion, and the stars under his feet that clear the hills: right ascension (hours), declination (degrees), magnitude, warmth (-1 cool, 1 warm)
ORION = [
    (5.9195, 7.407, 0.5, 1.0), (5.2423, -8.202, 0.1, -0.8), (5.4189, 6.350, 1.6, -0.8), (5.5334, -0.299, 2.2, -0.8),
    (5.6036, -1.202, 1.7, -0.8), (5.6793, -1.943, 1.8, -0.8), (5.7959, -9.670, 2.1, -0.7), (5.5856, 9.934, 3.3, -0.6),
    (5.5804, 9.490, 4.4, -0.4), (5.6149, 9.291, 4.1, 0.6), (5.5905, -5.910, 2.8, -0.6), (5.5880, -5.390, 4.0, -0.3),
    (5.5900, -4.838, 4.6, -0.4), (5.4080, -2.397, 3.4, -0.6), (5.6457, -2.600, 3.8, -0.6), (5.2934, -6.844, 3.6, -0.5),
    (4.9149, 10.151, 4.7, 0.0), (4.8436, 8.900, 4.4, 0.0), (4.8307, 6.961, 3.2, 0.1), (4.8534, 5.605, 3.7, -0.5),
    (4.9042, 2.441, 3.7, -0.5), (4.9758, 1.714, 4.5, 0.7), (4.9395, 13.514, 4.1, 0.7), (6.0397, 9.647, 4.1, 0.0),
    (6.1261, 14.768, 4.4, -0.5), (6.1990, 14.209, 4.5, -0.5), (5.1308, -5.086, 2.8, 0.0), (5.2155, -16.205, 3.3, -0.2), (5.7826, -14.822, 3.6, 0.0), (5.9401, -14.168, 3.7, 0.1),
    (5.2206, -12.941, 4.4, -0.4),
]


def smooth(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def sky_mask(a):
    """The open sky, how much of each of its pixels is sky (0 to 1, at Earth's edge), and the painting
    with its own stars taken out."""
    top = a.max(axis=2)
    seen, n = label(top > 2)
    size = np.bincount(seen.ravel())
    ground = seen == seen[H - 1, 0]
    land = size.argsort()[::-1]
    big = np.isin(seen, [i for i in land[:12] if i and size[i] > 400])
    yy, xx = np.mgrid[0:H, 0:W]
    disk = np.hypot(xx - EARTH[0], yy - EARTH[1])
    far = distance_transform_edt(~(big | ground)) > 20
    stars = (seen > 0) & far & (disk > EARTH[2] + 12) & (np.hypot(xx - BEACON[0], yy - BEACON[1]) > BEACON[2])
    stars = binary_dilation(stars, iterations=3) & far & (disk > EARTH[2] + 12)
    clean = np.where(stars[..., None], 0, a)
    edge = earth_edge(clean.max(axis=2), np.degrees(np.arctan2(yy - EARTH[1], xx - EARTH[0])), disk)
    dark, _ = label((clean.max(axis=2) <= DARK) & (disk > edge - 0.5))
    mask = dark == dark[5, 5]
    return mask, np.clip(disk - (edge - 0.5), 0, 1) * mask, clean


def earth_edge(top, turn, disk):
    """Earth's radius as painted, at each angle: where it has fallen to half of what it is just inside.
    Its dark side is too faint to tell from the sky by brightness alone."""
    at = np.arange(-180, 180, 6)
    rs = np.arange(EARTH[2] - 8, EARTH[2] + 6, 0.5)
    near = np.abs(disk - EARTH[2]) < 9
    t, r, v = turn[near], disk[near], top[near].astype(float)
    found = []
    for a in at:
        side = np.abs((t - a + 180) % 360 - 180) < 6
        fall = np.array([v[side & (np.abs(r - q) < 0.6)].mean() for q in rs])
        found.append(rs[np.argmax(fall < fall[:5].mean() / 2)])
    return np.interp(turn, np.append(at, 180), np.append(found, found[0]))


def noise(rng, scale, shape=(H, W)):
    """Smooth noise, mean 0 and spread 1, its features about `scale` pixels."""
    h, w = int(shape[0] / scale) + 4, int(shape[1] / scale) + 4
    g = rng.standard_normal((h, w))
    y, x = np.mgrid[0 : shape[0], 0 : shape[1]] / scale + 1
    n = map_coordinates(g, [y, x], order=3, mode="reflect")
    return (n - n.mean()) / n.std()


def shuttle_way():
    t = np.linspace(0, 1, 200)[:, None]
    p = [np.array(q) for q in SHUTTLE]
    return (1 - t) ** 2 * p[0] + 2 * t * (1 - t) * p[1] + t**2 * p[2]


def quiet(x, y):
    """0 behind the title and menu, 1 in the open sky: how far stars may be bright there."""
    side = smooth(x, 1040, 1380)
    title = 1 - (1 - smooth(x, TITLE[0] - 60, TITLE[0] + 160)) * (1 - smooth(y, TITLE[1] - 20, TITLE[1] + 50))
    return side * title


class Sky:
    def __init__(self, mask, seed):
        self.mask, self.rng = mask, np.random.default_rng(seed)
        self.light = np.zeros((H, W, 3))
        self.room = distance_transform_edt(mask)  # to the nearest thing that is not sky
        yy, xx = np.mgrid[0:H, 0:W]
        self.xx, self.yy = xx, yy
        self.beacon = np.hypot(xx - BEACON[0], yy - BEACON[1])
        self.way = shuttle_way()

    def star(self, x, y, peak, tint):
        """One star, whole or not at all: never cut by a hill, a building or Earth."""
        size = 0.72 + 0.62 * min(peak, 255) / 255 + 0.5 * max(peak - 255, 0) / 255
        r = 4 if peak < 120 else 9
        ix, iy = int(round(x)), int(round(y))
        if not (r <= ix < W - r and r <= iy < H - r) or self.room[iy, ix] < r + 2 or self.beacon[iy, ix] < BEACON[2] + r:
            return False
        ys, xs = np.mgrid[iy - r : iy + r + 1, ix - r : ix + r + 1]
        d2 = (xs - x) ** 2 + (ys - y) ** 2
        g = peak * np.exp(-d2 / (2 * size**2))
        if peak >= 120:  # a breath of glow, as the painting's lamps have
            g += peak * 0.07 * np.exp(-d2 / (2 * 2.8**2))
        self.light[iy - r : iy + r + 1, ix - r : ix + r + 1] += np.minimum(g, 250)[..., None] * tint
        return True

    def tint(self, warmth=None, most=0.75):
        w = self.rng.normal(0, 0.5) if warmth is None else warmth
        w = np.clip(w, -1, 1) if warmth is not None else np.clip(w, -most, most)
        return WHITE + (WARM - WHITE) * max(w, 0) + (COOL - WHITE) * max(-w, 0)

    def scatter(self, n, density, lo, hi, slope):
        """`n` faint stars, thicker where `density` is, far more of them faint than not."""
        p = (density * self.mask).ravel()
        c = np.cumsum(p)
        at = np.searchsorted(c, self.rng.random(n) * c[-1])
        for i in at:
            x, y = i % W + self.rng.random() - 0.5, i // W + self.rng.random() - 0.5
            peak = lo * self.rng.random() ** (-1 / slope)
            q = quiet(x, y)
            if np.hypot(*(self.way - (x, y)).T).min() < 30:  # the shuttle is the brightest thing on its way
                peak = min(peak, 80)
            self.star(x, y, min(peak, 70 + (hi - 70) * q), self.tint())

    def bright(self, n, clear=None):
        """A few stars that catch the eye, apart from each other and off the shuttle's way, and out of
        `clear` (x, y, radius)."""
        placed, tries = [], 0
        while len(placed) < n and tries < 20000:
            tries += 1
            x, y = self.rng.random() * W, self.rng.random() * 900
            if self.rng.random() > quiet(x, y) or np.hypot(*(self.way - (x, y)).T).min() < 60:
                continue
            if clear and np.hypot(x - clear[0], y - clear[1]) < clear[2]:
                continue
            if any(np.hypot(x - u, y - v) < self.rng.uniform(70, 190) for u, v in placed):
                continue
            peak = 105 + 210 * self.rng.random() ** 2.5
            if self.star(x, y, peak, self.tint(most=0.9)):
                placed.append((x, y))

    def uneven(self):
        """Where the faint stars gather: soft drifts and gaps of several sizes."""
        d = 0.5 * noise(self.rng, 420) + 0.45 * noise(self.rng, 170) + 0.35 * noise(self.rng, 60)
        return np.exp(0.85 * d)

    def band(self, glow, stars, lanes):
        """The Milky Way: from the upper right down behind Earth's top, gone before the menu."""
        rng = self.rng
        along = (self.xx - 1735) * np.cos(np.radians(29)) - (self.yy - 380) * np.sin(np.radians(29))
        across = (self.xx - 1735) * np.sin(np.radians(29)) + (self.yy - 380) * np.cos(np.radians(29))

        def brushed(scale, stretch):  # noise drawn out along the band, as brush strokes would be
            size = (1900, 3000)
            n = noise(rng, scale, size)
            return map_coordinates(n, [across + 950, (along + 1500 * stretch) / stretch], order=1, mode="reflect")

        across = across + 24 * brushed(420, 1.5) + 7 * brushed(70, 2)
        wide = 150 + 26 * brushed(300, 1.3)
        body = np.exp(-0.5 * (across / wide) ** 2)
        heart = np.exp(-0.5 * (across / (wide * 0.48)) ** 2)
        cloud = 0.45 * brushed(150, 1.8) + 0.5 * brushed(62, 1.8) + 0.45 * brushed(27, 1.8) + 0.3 * brushed(12, 1.8)
        shape = (0.5 * body + 0.5 * heart) * np.exp(0.38 * cloud)
        lane = np.exp(-0.5 * ((across + 12 + 15 * brushed(200, 1.6) + 9 * brushed(40, 1.8)) / (24 + 7 * brushed(90, 1.8))) ** 2)
        lane = lane * smooth(brushed(150, 1.8) + 0.8 * brushed(45, 1.8), -1.1, 1.0)
        shape = shape * (1 - lanes * lane)
        ends = smooth(self.xx, 1090, 1640) * (1 - (1 - smooth(self.xx, 1400, 1700)) * (1 - smooth(self.yy, 300, 420)))
        shape = shape * ends
        level = glow * shape / np.percentile(shape, 99.5)
        level = np.where(level > glow, glow + (level - glow) * 0.4, level)
        level *= smooth(self.beacon, BEACON[2], BEACON[2] + 120)
        warm = (0.45 * heart)[..., None]  # a little warmer at its heart, gray to cool at its edges
        self.light += level[..., None] * (np.array([0.89, 0.91, 1.0]) * (1 - warm) + np.array([1.0, 0.87, 0.76]) * warm)
        self.scatter(stars, shape ** 1.15, 13, 120, 1.8)

    def orion(self, at, scale, lean):
        c, s = np.cos(np.radians(lean)), np.sin(np.radians(lean))
        for ra, dec, mag, warmth in ORION:
            east, north = (5.56 - ra) * 15 * np.cos(np.radians(dec)), dec + 1
            x, y = at[0] + scale * (east * c + north * s), at[1] - scale * (north * c - east * s)
            peak = float(np.interp(mag, [0.1, 1.7, 2.2, 3.4, 4.7], [420, 340, 310, 130, 70]))
            if mag > 3 and quiet(x, y) < 0.5:
                peak = min(peak, 70)
            self.star(x, y, peak, self.tint(warmth))


def paint(key, a, mask, open_, clean):
    o = SKIES[key]
    sky = Sky(mask, o["seed"])
    if "band" in o:
        sky.band(**o["band"])
    if "orion" in o:
        sky.orion(**o["orion"])
    clear = (*o["orion"]["at"], 330) if "orion" in o else None
    thick, top = sky.uneven(), 150
    if clear:  # Orion's own stars lead: fewer and only faint ones among them
        thick = thick * (0.35 + 0.65 * smooth(np.hypot(sky.xx - clear[0], sky.yy - clear[1]), 200, 420))
        top = 105
    sky.scatter(o["stars"], thick, 20, top, 1.45)
    sky.bright(o["bright"], clear)
    lit = sky.light.max(axis=2, keepdims=True)
    dither = (sky.rng.random((H, W, 1)) - sky.rng.random((H, W, 1))) * np.clip(lit, 0, 1) * 0.5
    light = np.clip(sky.light + dither, 0, 255) * open_[..., None]
    out = np.clip(clean + np.floor(light + 0.5), 0, 255).astype(np.uint8)
    # what the prompt asks of every sky
    assert (out[~mask] == a[~mask]).all(), "a pixel that is not sky changed"
    near = sky.beacon < 76
    assert (out[near] == a[near]).all(), "the beacon's patch of sky changed"
    return out


def main():
    keys = sys.argv[1:] or list(SKIES)
    OUT.mkdir(parents=True, exist_ok=True)
    a = np.asarray(Image.open(SRC).convert("RGB"))
    mask, open_, clean = sky_mask(a)
    print(f"sky: {mask.mean():.1%} of the painting")
    with ProcessPoolExecutor(4) as pool:
        done = list(pool.map(paint, keys, [a] * len(keys), [mask] * len(keys), [open_] * len(keys), [clean] * len(keys)))
    for key, out in zip(keys, done):
        Image.fromarray(out).save(OUT / f"{key}.png")
        left = out[:, :1024][mask[:, :1024]].max(axis=1)
        print(key, "brightest in the left 40%:", left.max(), " sky's mean there:", left.mean().round(2), " right:", out[:, 1024:][mask[:, 1024:]].mean().round(2), flush=True)


if __name__ == "__main__":
    main()
