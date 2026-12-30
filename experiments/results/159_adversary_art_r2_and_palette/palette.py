"""159's adversary palette proposal: checks each proposed adversary color against the game's
ideology, resource and rival colors, read from the source (web/src/style.css tokens and
web/src/ui/icons.tsx chip maps), and draws palette.png beside this file.

For each adversary it proposes three values, as the axes have: a chip color (the same in both
themes, like the chip maps) and a text color per theme (as the `--axis-*` tokens are). The
table it prints gives, per value, the nearest ideology color (CIEDE2000, against every axis
value: chip, light text, dark text) and the nearest resource and rival chip, and each text
color's contrast on its theme's card. Run from the repo root: python <this file>.
"""

import math
import pathlib
import re

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
CSS = (REPO / "web" / "src" / "style.css").read_text(encoding="utf-8")
ICONS = (REPO / "web" / "src" / "ui" / "icons.tsx").read_text(encoding="utf-8")

# The proposal. chip: the chip square (both themes); light/dark: the name's text color.
PROPOSAL = {
    "speculators": {"label": "Speculators", "hue": "yellow/gold",
                    "chip": "#e3a91b", "light": "#8a6200", "dark": "#f2c14e"},
    "rivals": {"label": "Rivals", "hue": "violet",
               "chip": "#9a3fbf", "light": "#7b2d9e", "dark": "#d29bf0"},
    "swarm": {"label": "Swarm", "hue": "cyan/teal",
              "chip": "#00a3ad", "light": "#00727a", "dark": "#4fd6dc"},
}


def block(theme):
    m = re.search(r":root\[data-theme='%s'\]\s*\{(.*?)\n\}" % theme, CSS, re.S)
    return dict(re.findall(r"--([\w-]+):\s*(#[0-9a-fA-F]{6})", m.group(1)))


def chipmap(name):
    m = re.search(r"const %s[^{]*\{(.*?)\};" % name, ICONS, re.S)
    if not m:  # 306 removed RIVAL_COLORS with the draft rivals
        return {}
    return dict(re.findall(r"^\s*'?([\w -]+?)'?:\s*'(#[0-9a-fA-F]{6})'", m.group(1), re.M))


LIGHT, DARK = block("light"), block("dark")
RES, AXES, RIVALS = chipmap("RESOURCE_COLORS"), chipmap("AXIS_COLORS"), chipmap("RIVAL_COLORS")
IDEOLOGY = {}  # every value an axis is drawn in
for a in AXES:
    IDEOLOGY[f"{a} chip"] = AXES[a]
    IDEOLOGY[f"{a} light text"] = LIGHT[f"axis-{a}"]
    IDEOLOGY[f"{a} dark text"] = DARK[f"axis-{a}"]
# Theme colors an adversary could be mistaken for (not ideologies; noted, not disjoint).
THEME = {}
for tok in ("accent", "accent-text", "gold", "gold-text", "neg"):
    THEME[f"--{tok} (light)"] = LIGHT[tok]
    THEME[f"--{tok} (dark)"] = DARK[tok]
# Research category chips (ResearchChip): the same UI, so compared too.
CATS = chipmap("CATEGORY_COLORS")


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def lab(h):
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (lin(c) for c in rgb(h))
    x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883
    f = lambda t: t ** (1 / 3) if t > 0.008856 else 7.787 * t + 16 / 116
    return 116 * f(y) - 16, 500 * (f(x) - f(y)), 200 * (f(y) - f(z))


def de2000(h1, h2):
    L1, a1, b1 = lab(h1)
    L2, a2, b2 = lab(h2)
    C1, C2 = math.hypot(a1, b1), math.hypot(a2, b2)
    Cb = (C1 + C2) / 2
    G = 0.5 * (1 - math.sqrt(Cb ** 7 / (Cb ** 7 + 25 ** 7)))
    a1p, a2p = a1 * (1 + G), a2 * (1 + G)
    C1p, C2p = math.hypot(a1p, b1), math.hypot(a2p, b2)
    h1p = math.degrees(math.atan2(b1, a1p)) % 360
    h2p = math.degrees(math.atan2(b2, a2p)) % 360
    dL, dC = L2 - L1, C2p - C1p
    dh = h2p - h1p
    if C1p * C2p == 0:
        dh = 0
    elif dh > 180:
        dh -= 360
    elif dh < -180:
        dh += 360
    dH = 2 * math.sqrt(C1p * C2p) * math.sin(math.radians(dh / 2))
    Lb, Cbp = (L1 + L2) / 2, (C1p + C2p) / 2
    hs = h1p + h2p
    if C1p * C2p == 0:
        hb = hs
    elif abs(h1p - h2p) <= 180:
        hb = hs / 2
    else:
        hb = (hs + 360) / 2 if hs < 360 else (hs - 360) / 2
    T = (1 - 0.17 * math.cos(math.radians(hb - 30)) + 0.24 * math.cos(math.radians(2 * hb))
         + 0.32 * math.cos(math.radians(3 * hb + 6)) - 0.20 * math.cos(math.radians(4 * hb - 63)))
    dth = 30 * math.exp(-(((hb - 275) / 25) ** 2))
    Rc = 2 * math.sqrt(Cbp ** 7 / (Cbp ** 7 + 25 ** 7))
    Sl = 1 + 0.015 * (Lb - 50) ** 2 / math.sqrt(20 + (Lb - 50) ** 2)
    Sc, Sh = 1 + 0.045 * Cbp, 1 + 0.015 * Cbp * T
    Rt = -math.sin(math.radians(2 * dth)) * Rc
    return math.sqrt((dL / Sl) ** 2 + (dC / Sc) ** 2 + (dH / Sh) ** 2 + Rt * (dC / Sc) * (dH / Sh))


def lum(h):
    c = [x / 255 for x in rgb(h)]
    c = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def contrast(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def nearest(h, pool):
    k = min(pool, key=lambda n: de2000(h, pool[n]))
    return k, de2000(h, pool[k])


# Pairs to compare like with like: a chip against chips, a text color against the ideology
# text color of its own theme (and every chip, which shows in both).
print("| adversary | value | hex | nearest ideology (ΔE00) | nearest resource chip (ΔE00) | nearest rival chip (ΔE00) "
      "| nearest research category chip (ΔE00) | nearest theme token (ΔE00) | contrast on card |")
print("|---|---|---|---|---|---|---|---|---|")
for k, p in PROPOSAL.items():
    for v in ("chip", "light", "dark"):
        h = p[v]
        cells = []
        for pool in (IDEOLOGY, RES, RIVALS, CATS, THEME):
            n, e = nearest(h, pool)
            cells.append(f"{n} `{pool[n]}` ({e:.0f})")
        card = {"light": LIGHT["card"], "dark": DARK["card"]}.get(v)
        cr = f"{contrast(h, card):.1f}:1" if card else "-"
        print(f"| {p['label']} | {v} | `{h}` | " + " | ".join(cells) + f" | {cr} |")
print()
print("First try at Rivals, #7e57c2: nearest ideology %s (%.0f)" % nearest("#7e57c2", IDEOLOGY))
print()
print("Ideology values against each other (the bar a disjoint color should clear):")
names = list(IDEOLOGY)
pairs = [(de2000(IDEOLOGY[a], IDEOLOGY[b]), a, b) for i, a in enumerate(names) for b in names[i + 1:]
         if a.split()[0] != b.split()[0]]
print("closest two different axes: %.0f (%s vs %s)" % min(pairs))

# ---- palette.png ----
FONTS = pathlib.Path("C:/Windows/Fonts")
F = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 13)
FB = ImageFont.truetype(str(FONTS / "segoeuib.ttf"), 15)
FS = ImageFont.truetype(str(FONTS / "segoeui.ttf"), 11)
FH = ImageFont.truetype(str(FONTS / "seguisb.ttf"), 18)


def chip(d, x, y, h, s=28):
    d.rounded_rectangle((x, y, x + s, y + s), 4, fill=h, outline=(0, 0, 0))


def theme_panel(theme):
    t = LIGHT if theme == "light" else DARK
    W, H = 1180, 560
    im = Image.new("RGB", (W, H), t["page"])
    d = ImageDraw.Draw(im)
    d.text((20, 12), f"{theme} theme", font=FH, fill=t["text"])
    y = 48

    def section(title, items, y, big=False):
        d.text((20, y), title, font=FB, fill=t["muted"])
        y += 24
        x = 20
        s = 40 if big else 28
        for name, hx, txt in items:
            if x > W - 80:
                x, y = 20, y + s + 26
            chip(d, x, y, hx, s)
            lab_y = y + s + 4
            d.text((x, lab_y), name, font=FS, fill=t["muted"])
            if txt:
                d.text((x, lab_y + 14), name.split()[0].capitalize(), font=FB, fill=txt)
            x += 128 if big else 72
        return y + (40 if big else 28) + (48 if big else 26)

    axis_items = [(a, AXES[a], t[f"axis-{a}"]) for a in AXES]
    adv_items = [(p["label"].lower(), p["chip"], p[theme]) for p in PROPOSAL.values()]
    y = section("Ideologies (chip; name in the theme's axis text color)", axis_items, y, big=True)
    y = section("Proposed adversaries (chip; name in the proposed text color)", adv_items, y, big=True)
    y = section("Resource chips", [(n, h, None) for n, h in RES.items()], y)
    y = section("Rival AI chips (one per rival)", [(n, h, None) for n, h in RIVALS.items()], y)
    # One mock card title per adversary, as the Adversaries card draws its name.
    d.text((20, y), "As a card's name (on --card)", font=FB, fill=t["muted"])
    y += 24
    x = 20
    for p in PROPOSAL.values():
        d.rounded_rectangle((x, y, x + 260, y + 44), 6, fill=t["card"], outline=t["line"])
        chip(d, x + 10, y + 8, p["chip"])
        d.text((x + 48, y + 10), p["label"], font=FH, fill=p[theme])
        x += 280
    return im.crop((0, 0, W, y + 60))


panels = [theme_panel("dark"), theme_panel("light")]
out = Image.new("RGB", (panels[0].width, sum(p.height for p in panels)))
yy = 0
for p in panels:
    out.paste(p, (0, yy))
    yy += p.height
(REPO / "out" / "159_adversary_art_r2_and_palette").mkdir(parents=True, exist_ok=True)
out.save(REPO / "out" / "159_adversary_art_r2_and_palette" / "palette.png", optimize=True)
print("palette: palette.png")
