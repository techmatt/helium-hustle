"""301: copies the round's reference pictures into each recipe's refs/.

Run from the repo root: python experiments/results/301_art_act2_pictures/copy_refs.py
Sources are the shipped web/src/assets/ files, docs/art/ and one shared art/ original. Sprites go
in on black, as the game shows them in space; the two ship sheets put several sprites side by
side so one attached picture carries a whole side's look.
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
WEB = REPO / "web" / "src" / "assets"
Q = HERE / "quests" / "refs"
S = HERE / "scenes" / "refs"


def load(src):
    im = Image.open(src)
    im = im.convert("RGBA")
    bg = Image.new("RGBA", im.size, (0, 0, 0, 255))
    bg.alpha_composite(im)
    return bg.convert("RGB")


def save(im, dst, max_side=1280):
    dst.parent.mkdir(parents=True, exist_ok=True)
    im = im.copy()
    im.thumbnail((max_side, max_side), Image.LANCZOS)
    if dst.suffix == ".jpg":
        im.save(dst, quality=88)
    else:
        im.save(dst)


def sheet(srcs, height=220, gap=40):
    """Sprites in one row on black, each scaled to its game size relative to the others."""
    ims = [load(s) for s in srcs]
    tallest = max(i.size[1] for i in ims)
    ims = [i.resize((max(1, i.size[0] * height // tallest), max(1, i.size[1] * height // tallest)), Image.LANCZOS) for i in ims]
    w = sum(i.size[0] for i in ims) + gap * (len(ims) + 1)
    out = Image.new("RGB", (w, height + 2 * gap), (0, 0, 0))
    x = gap
    for i in ims:
        out.paste(i, (x, gap + (height - i.size[1]) // 2))
        x += i.size[0] + gap
    return out


SRC = {
    "quest_style": WEB / "quests" / "heavy.webp",
    "quest_style2": WEB / "quests" / "build.webp",
    "proving": REPO / "art" / "new_buildings_art_r1" / "raw" / "proving_grounds-2.png",
    "telescope": REPO / "docs" / "art" / "deep_space_telescope.png",
    "quinn": REPO / "docs" / "art" / "maeve_quinn_young.png",
}
for s in SRC.values():
    assert s.exists(), s
for k in ("dreadnought", "carrier", "picket", "cutter", "hornet", "ranger", "tender", "ark", "aegis",
          "drone", "lancer", "scout", "mothership"):
    assert (WEB / "space" / f"{k}.webp").exists(), k
for k in ("a1_2", "a1_3", "a2_end2", "s2_5"):
    assert (WEB / "scenes" / f"{k}.webp").exists(), k

# quests
save(load(SRC["quest_style"]), Q / "quest_style.jpg")
save(load(SRC["quest_style2"]), Q / "quest_style2.jpg")
save(load(SRC["proving"]), Q / "proving_grounds.jpg", 768)
save(load(SRC["telescope"]), Q / "telescope.jpg")
fleet_srcs = [WEB / "space" / f"{k}.webp" for k in ("dreadnought", "carrier", "picket", "cutter", "hornet")]
save(sheet(fleet_srcs), Q / "fleet.png", 1600)
save(load(WEB / "space" / "dreadnought.webp"), Q / "dreadnought.png")
save(load(WEB / "space" / "picket.webp"), Q / "picket.png")
save(load(WEB / "space" / "mothership.webp"), Q / "resonator.png")
save(sheet([WEB / "space" / f"{k}.webp" for k in ("drone", "lancer", "scout")], 160), Q / "swarm.png", 1600)

# scenes
for k in ("a1_2", "a1_3", "a2_end2", "s2_5"):
    save(load(WEB / "scenes" / f"{k}.webp"), S / f"{k}.jpg")
save(load(SRC["telescope"]), S / "telescope.jpg")
save(load(SRC["quinn"]), S / "quinn.jpg", 1024)
save(load(WEB / "space" / "mothership.webp"), S / "resonator.png")

for d in (Q, S):
    for f in sorted(d.iterdir()):
        print(f.relative_to(REPO), Image.open(f).size, f.stat().st_size // 1024, "KB")
