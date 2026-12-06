# 275: ship Matt's picks from `new_buildings_art_r1`

All 50 rows of 274's picker were picked (Dec 6, 10:27am); every one is wired, the three
placeholder buildings and their resource chips included, since their rows already exist in
`content/` (buildings, resources). [picks.json](picks.json) records the picks (row to option key).

`python experiments/results/275_wire_new_buildings_art/wire.py` writes them from 274's processed
files in the shared `art/new_buildings_art_r1/` folder (each recipe is in its docstring):

| Slot | Count | Written to | From |
|---|---|---|---|
| Building cards | 10 | `web/src/assets/buildings/<id>.webp` | 274's `_192.png` (020's tight crop), q88 |
| Project cards | 11 | `web/src/assets/projects/<id>.webp` | same, as 100's `projects.py` |
| Nav tiles | 8 | `web/src/assets/nav/<id>.webp`, the placeholder `<id>.svg` deleted | 274's `_cut.png` on a square with the shipped tiles' margin, 96 px, q90 (027) |
| Rival AIs portrait | 1 | `web/src/assets/adversaries/rivals.webp` | the raw draw, 384 px square, q86 (160) |
| Story slides | 4 | `web/src/assets/scenes/<id>.webp` | the raw draw's 16:9 center crop, 1920 px, q82 (215, 261) |
| Research chips | 11 | `web/src/assets/research/<id>.svg` | 274's bare glyph, as is |
| Resource chips | 5 | `web/src/assets/chips/<id>.svg` | same |

No code change was needed: every slot finds its file by id (`cardArt.ts`, `icons.tsx`,
`adversaries.tsx`, `art.tsx`). `a3_card` is also Act 3's Story band, since a band shows its act's
card. The Space tracker's Scouts row draws the Space nav icon, so it changed too.

The shipped glyphs are the ones Matt saw: each one's inside matches its picker SVG, apart from the
`"BG"` knock-out fill, which the picker baked in the chip color and the game fills the same way.

## Check

[check.mjs](check.mjs) (against `vite preview`, from 2.1's checkpoint with the save patched to
open every new building, project, panel and the Rival AIs) passed 22 of 22: each picture loads
from its own file on its card, tile, chip, portrait, band and slide. Shots are in
`out/275_wire_new_buildings_art/shots` (not kept).

## AEGIS's Space size

Left at `SHOWN.aegis = 340` (`web/src/ui/spaceDraw.ts`, 261: twice the Dreadnought). The prompt
allowed up to about 300; it is already past that, and this round's AEGIS pick is the project
card, not the sprite.
