"""565: builds the round's reference pictures into art/act2_pictures_r3/refs/ from the shipped art.

Run from the repo root: python experiments/results/565_art_teaching_quest_pictures/copy_refs.py
Style: two shipped quest pictures (301's pair) and `cortex` for HELIOS's server rack. Buildings: the
shipped card cut-outs on neutral gray, alone or a few side by side, left to right as prompts.json's
ref text names them.
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
WEB = REPO / "web" / "src" / "assets"
Q = REPO / "art" / "act2_pictures_r3" / "refs"
CELL = 384

STYLES = {"quest_style": "heavy", "quest_style2": "build", "rack": "cortex"}
SHEETS = {
    "data_center": ["data_center"],
    "excavator": ["excavator"],
    "small_base": ["data_center", "solar_panel", "refinery", "excavator"],
    "five_jobs": ["excavator", "smelter", "launch_pad", "ice_extractor", "research_lab"],
    "big_base": ["launch_pad", "research_lab", "refinery", "smelter", "storage_depot", "data_center",
                 "solar_panel", "excavator"],
    "pads": ["launch_pad", "research_lab", "storage_depot"],
}

Q.mkdir(parents=True, exist_ok=True)
for name, stem in STYLES.items():
    Image.open(WEB / "quests" / f"{stem}.webp").convert("RGB").save(Q / f"{name}.jpg", quality=90)
for name, stems in SHEETS.items():
    cols = min(4, len(stems))
    rows = -(-len(stems) // cols)
    out = Image.new("RGB", (cols * CELL, rows * CELL), (96, 94, 92))
    for i, s in enumerate(stems):
        im = Image.open(WEB / "buildings" / f"{s}.webp").convert("RGBA").resize((CELL, CELL), Image.LANCZOS)
        out.paste(im, (i % cols * CELL, i // cols * CELL), im)
    out.save(Q / f"{name}.jpg", quality=92)

for f in sorted(Q.iterdir()):
    print(f.name, Image.open(f).size, f.stat().st_size // 1024, "KB")
