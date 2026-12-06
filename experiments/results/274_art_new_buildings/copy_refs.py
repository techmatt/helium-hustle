"""274: copies the round's reference pictures into each recipe's refs/ (PNG).

Run from the repo root: python experiments/results/274_art_new_buildings/copy_refs.py
Sources are the shared art/ originals and the shipped web/src/assets/ files.
"""
import shutil
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ART = REPO / "art"
WEB = REPO / "web" / "src" / "assets"

COPY = [
    # cards: shipped building and project cut-outs (020's cut34 set, 097's picks)
    (ART / "buildings" / "set" / "refinery_cut.png", HERE / "cards" / "refs" / "building_a.png"),
    (ART / "buildings" / "set" / "data_center_cut.png", HERE / "cards" / "refs" / "building_b.png"),
    (ART / "projects_r1" / "chemical_energy-tankfarm_cut.png", HERE / "cards" / "refs" / "project_a.png"),
    (ART / "projects_r1" / "microwave_power-satellite_cut.png", HERE / "cards" / "refs" / "project_float.png"),
    # nav: two shipped painted nav tiles (025's `paint` set)
    (ART / "nav_horizon" / "icons" / "research_paint.png", HERE / "nav" / "refs" / "nav_research.png"),
    (ART / "nav_horizon" / "icons" / "retirement_paint.png", HERE / "nav" / "refs" / "nav_retirement.png"),
]
WEBP = [
    (WEB / "space" / "aegis.webp", HERE / "cards" / "refs" / "aegis.png"),
    (WEB / "space" / "scout.webp", HERE / "cards" / "refs" / "scout.png"),
    (WEB / "adversaries" / "speculators.webp", HERE / "portrait" / "refs" / "speculators.png"),
    (WEB / "buildings" / "excavator.webp", HERE / "portrait" / "refs" / "excavator.png"),
    (WEB / "scenes" / "sc_wave.webp", HERE / "scenes" / "refs" / "battle_slide.png"),
    (WEB / "scenes" / "a1_1.webp", HERE / "scenes" / "refs" / "first_slide.png"),
    (WEB / "scenes" / "a2_card.webp", HERE / "scenes" / "refs" / "act2_card.png"),
    (WEB / "scenes" / "a1_card.webp", HERE / "scenes" / "refs" / "act1_card.png"),
    (WEB / "space" / "mothership.webp", HERE / "scenes" / "refs" / "resonator.png"),
    (WEB / "space" / "drone.webp", HERE / "scenes" / "refs" / "drone.png"),
    (WEB / "space" / "aegis.webp", HERE / "scenes" / "refs" / "aegis.png"),
]
for src, _ in COPY + WEBP:
    assert src.exists(), src
for src, dst in COPY:
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(src, dst)
for src, dst in WEBP:
    dst.parent.mkdir(parents=True, exist_ok=True)
    im = Image.open(src)
    im = im.convert("RGBA") if im.mode in ("RGBA", "LA", "P") else im.convert("RGB")
    if im.mode == "RGBA":
        # a transparent sprite goes in on black, as the game shows it in space
        bg = Image.new("RGBA", im.size, (0, 0, 0, 255))
        bg.alpha_composite(im)
        im = bg.convert("RGB")
    if src.parent.name == "scenes":  # a full slide: a JPEG of at most 1280 px is plenty for a style ref
        im.thumbnail((1280, 1280), Image.LANCZOS)
        im.save(dst.with_suffix(".jpg"), quality=85)
        continue
    im.save(dst)
for d in ("cards", "portrait", "scenes", "nav"):
    for f in sorted((HERE / d / "refs").iterdir()):
        print(f.relative_to(REPO), Image.open(f).size)
