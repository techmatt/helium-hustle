# 314: ATLAS's slides wired

Matt's picks from picker `atlas_slides_r1` (313's draws, saved 2026-12-09 3:19pm), in
[picks.json](picks.json):

| Slide | Pick | Source | Ships as |
|---|---|---|---|
| `atlas_1` | `grid` (HELIOS's solar power bent away down ATLAS's conduits to his smelters) | `art/atlas_slides_r1/raw/atlas_1-grid.png` | `web/src/assets/scenes/atlas_1.webp` |
| `atlas_2` | `crater` (ATLAS's iron core in a crater from above, HELIOS's base a speck) | `art/atlas_slides_r1/raw/atlas_2-crater.png` | `web/src/assets/scenes/atlas_2.webp` |

[process.py](process.py) cuts each 1536x1024 original to its center 16:9 crop and saves it at
1920x1080, WebP quality 82 (215's and 304's recipe). `content/scenes.json` already named the
images `atlas_1` and `atlas_2`, so only the files were missing. HELIOS's base in `crater` sits at
the top right and survives the crop.

Both slides' text is Matt's final text, set by hand in `content/scenes.json`, and their `draft`
flags are cleared; `content/prose.md` is re-exported. The content hash moved (golden constant
updated with `scripts/set_golden.py`); the fingerprint did not, so no revision bump.

Since Matt picked from 313's `atlas_look` part, those two slides now set ATLAS's look in the game
(heavy riveted gunmetal and rust iron, grids of cold white-blue lights); it is not recorded as a
canonical reference image (`docs/art/README.md`) until he says so.
