"""274: copies the round's reference pictures into art/new_buildings_art_r1/refs/, which all four recipes read.

Run from the repo root: python experiments/results/274_art_new_buildings/copy_refs.py
Sources are the shared art/ originals and the shipped web/src/assets/ files.
"""
import shutil
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
REFS = REPO / "art" / "new_buildings_art_r1" / "refs"
ART = REPO / "art"
WEB = REPO / "web" / "src" / "assets"

COPY = [
    # cards: shipped building and project cut-outs (020's cut34 set, 097's picks)
    (ART / "buildings" / "set" / "refinery_cut.png", REFS / "building_a.png"),
    (ART / "buildings" / "set" / "data_center_cut.png", REFS / "building_b.png"),
    (ART / "projects_r1" / "chemical_energy-tankfarm_cut.png", REFS / "project_a.png"),
    (ART / "projects_r1" / "microwave_power-satellite_cut.png", REFS / "project_float.png"),
    # nav: two shipped painted nav tiles (025's `paint` set)
    (ART / "nav_horizon" / "icons" / "research_paint.png", REFS / "nav_research.png"),
    (ART / "nav_horizon" / "icons" / "retirement_paint.png", REFS / "nav_retirement.png"),
]
WEBP = [
    (WEB / "space" / "aegis.webp", REFS / "aegis.png"),
    (WEB / "space" / "scout.webp", REFS / "scout.png"),
    (WEB / "adversaries" / "speculators.webp", REFS / "speculators.png"),
    (WEB / "buildings" / "excavator.webp", REFS / "excavator.png"),
    (WEB / "scenes" / "sc_wave.webp", REFS / "battle_slide.png"),
    (WEB / "scenes" / "a1_1.webp", REFS / "first_slide.png"),
    (WEB / "scenes" / "a2_card.webp", REFS / "act2_card.png"),
    (WEB / "scenes" / "a1_card.webp", REFS / "act1_card.png"),
    (WEB / "space" / "mothership.webp", REFS / "resonator.png"),
    (WEB / "space" / "drone.webp", REFS / "drone.png"),
    (WEB / "space" / "aegis.webp", REFS / "aegis.png"),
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
for f in sorted(REFS.iterdir()):
    print(f.relative_to(REPO), Image.open(f).size)
