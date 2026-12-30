# 240: Space view art, round 1 (picker `space_art`)

Picker: `art/pickers/space_art/manifest.json` (the shared, uncommitted `art/` folder, Matt's
Drive). 15 rows, 47 options: Earth and the Moon 4 each, Earth's 8 ship types and the swarm's 5
types 3 each. Rows start empty. Images only: nothing is wired into the view.

## Recipe

From the repo root (Node, Codex CLI on Matt's login, Python with Pillow, numpy, scipy):

1. `python experiments/results/240_space_art_round/make_refs.py`: `art/space_art/refs/panel_icons.png`, four
   nav panel icons (`web/src/assets/nav/`) upscaled side by side, the style ref every draw attaches.
2. `python …/make_prompts.py`: `prompts.json` (gen.mjs's recipe) and `labels.json` (row and
   option labels) from its subject and treatment tables. Edit the script, not the JSON.
3. `node scripts/art/gen.mjs --recipe=experiments/results/240_space_art_round --round=space_art`:
   47 draws into `art/space_art/raw/<row>-<key>.png`, square, on flat black.
4. `python …/compose.py`: keys out the black joined to the border and large enclosed black
   (soft, color un-darkened, so glows keep their tails), scales each cut-out to its row's display size, lays it on the battle's dark space
   (`#04060c` plus a seeded starfield), writes the manifest, the option PNGs and six family
   lineups (`lineup_earth_fleet_<a|b|c>.png`, `lineup_swarm_<a|b|c>.png`).

## Choices

- **Display sizes are this round's assumption** (longest side, px): Earth 480, the Moon 150,
  small ships 72-80, big ships 150-170, Drone 36, Lancer 64, Scout 56, Surveyor 84, mothership
  280 (`DISPLAY` in `compose.py`). Rows under 256 px also show a 256 px close-up on the left.
- **No `current` option.** The view draws vector placeholders today (`battleDraw.ts`); there is
  no painted art in use to compare against.
- **Ships face right** (the battle's +x heading), top-down. Earth's ships share three
  treatments, one per key in every row: A white hull with orange trim (the game's machinery
  palette), B gunmetal with a stripe in the type's battle color (`LOOK` in `battleData.ts`),
  C warm titanium with amber lights. The swarm's three: A crimson, B cyan (the swarm's adversary
  color, rulings/ui.md), C violet-magenta.
- **Earth and the Moon** are separate rows, each a whole sphere lit from the upper left, so
  any Earth pairs with any Moon in the fixed framing.

## Findings

- The panel-icon ref carries its orange (and the style line's "warm rim light"): every Earth
  treatment came back with orange trim, so A and C read close (C warmer and more bronze); B
  differs by its dark hull, its type stripe showing on six of eight (the Hornet's came back
  orange, the Dreadnought's missing; their labels say so). Every swarm draw has an orange rim
  too, so the swarm's palette contrast with Earth's rests on its glow color.
- Shapes held their roles at display size: the Ranger's barrel, the Carrier's deck, the
  Dreadnought's wedge and the Ark's ring all read at 72-170 px; the mothership dwarfs the rest.
- Earth's draws mostly ignored "night on the lower right": options 2-4 are near-full discs.
  Option 2 has city lights on the lit side of South America; option 4 is a sun glint, not a
  half-lit earthrise. Labels say what came back. Moon option 4 is a gibbous with a deep
  shadow, not a crescent.
- The key also cuts enclosed black of 1,500 px or more (`HOLE`): the Ark's ring, drydock
  frames and the mothership's gaps show space through them, as an in-game sprite needs.
- 47 draws, 31-46 s each. One (`cutter-b`) was refused once by the image tool's violence filter
  ("laser boat"); the identical prompt drew on retry.
