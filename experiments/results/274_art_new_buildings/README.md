# 274: art for everything the game shows with no picture (picker `new_buildings_art_r1`)

Picker: `art/pickers/new_buildings_art_r1/manifest.json` (the shared, uncommitted `art/` folder),
50 rows, 151 options, nothing selected. Nothing is wired into the game: a later item ships
Matt's picks. [overview.jpg](overview.jpg) shows every card option at the card's 96 px.

## What had no art

`content/` against `web/src/assets/` (and the code that reads each asset folder):

| Slot | Missing | Today |
|---|---|---|
| Building cards | Lava-Tube Vault, Mass Driver, Regolith Electrolysis, Superconductive Data Center, Fusion Plant, Meditation Garden, Proving Grounds; placeholders Tachyon Condenser, Neodymium Mine, Dyson Foundry | no picture |
| Project cards | Artificial Cognition, Fringe Institute, AEGIS, Swarm Jammer, Earth Grid Expansion, Lunar Laser Uplink, Broadcast Tower, The Fusion Accord, Lunar Land Grant, Philanthropy Foundation, 100 starting science | no picture |
| Adversaries card | Rival AIs portrait | the Adversaries nav painting |
| Story slides | `a2_end1`, `a2_end2`, `a3_card` (also Act 3's Story band: no `act3.webp`), `drones` | no picture |
| Research chips | Accelerated Scheduling, Proving Grounds Charter, Recreation Dome Blueprints, Panel Efficiency, Thought Experiments, Deep Core Survey, Grid Recalibration, Ice Extractors +25%, Momentum Tether, Rapid Cycling, Dream +50% | no chip at all (`ResearchChip` draws nothing without a glyph) |
| Resource chips | Earth Tech, Insight; placeholders Tachyon Crystals, Neodymium, Dyson Material | a plain color square |
| Nav icons | Programs, Timeline, Earth Tech, Space (also the Adversaries tracker's Scouts row), Meta, Vault, Dyson, Achievements | a flat placeholder `nav/<id>.svg` (`icons.tsx`: "until one is painted") |

Checked and complete: the other nav icons, ship and swarm sprites (every `configs/battle.json`
type), quest and event pictures, ideology emblems, rival chips, the other scenes. Not in this
round: achievements have no art slot; Earth Tech track emblems (`EarthTechView.tsx`), Cortex node
glyphs (`Cortex.tsx`) and Timeline pins (`kindIcons.tsx`) are placeholder glyphs drawn in code,
not asset files, so a new look there is a UI item rather than an art round.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/274_art_new_buildings/copy_refs.py`: the reference pictures into
   each recipe's `refs/` (shipped building and project cut-outs, two painted nav tiles, the
   AEGIS, scout, drone and Resonator sprites, the Speculators portrait, two story slides and the
   Act 1 and 2 cards).
2. `node scripts/art/gen.mjs --recipe=experiments/results/274_art_new_buildings/<cards|nav|portrait|scenes> --round=new_buildings_art_r1`:
   originals into `art/new_buildings_art_r1/raw/<row>-<n>.png`. Card prompts are 097's project
   style parts (020's building wording), lightly adapted (`cards/prompts.json` `_note`), with two
   shipped cut-outs attached; nav prompts 025's word for word; the portrait follows 159's;
   slides 257/259's. Every prompt forbids digits, letters and logos.
3. `node experiments/results/274_art_new_buildings/glyphs/glyphs.mjs`: the chip glyphs, hand-drawn
   in 026/098's 24-unit style (bare SVGs in `art/new_buildings_art_r1/glyphs/<id>.<n>.svg`, ready
   for `src/assets/research/` or `chips/`), and their picker images. `glyphs/sheet.mjs`: a
   contact sheet in `out/`.
4. `python experiments/results/274_art_new_buildings/picker.py`: cut-outs (`<row>-<n>_cut.png`) and
   020's 192 px card pictures (`<row>-<n>_192.png`) beside the raws, the picker images and the
   manifest, in `captions.json`'s row order.

103 draws, 35 to 92 s each, none failed or refused, no usage limit (`art/new_buildings_art_r1/raw/log.jsonl`).
Every card and nav draw came back with real transparency (no white keying).

## Wiring, later

Card pictures: copy the picked `_192.png` to `web/src/assets/buildings|projects/<id>.webp`
(020's / 100's `projects.py` path). Portrait: `web/src/assets/adversaries/rivals.webp`. Slides:
`web/src/assets/scenes/<id>.webp`. Glyphs: the picked bare SVG to `web/src/assets/research/<id>.svg`
or `chips/<id>.svg`. Nav icons: the picked `_cut.png` at 96 px to `web/src/assets/nav/<id>.webp`
(027's `images.py`), deleting the placeholder `<id>.svg`.
