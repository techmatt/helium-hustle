# 244: Swarm ship art, round 2 (picker `swarm_art`)

Picker: `art/pickers/swarm_art/manifest.json` (the shared, uncommitted `art/` folder, Matt's
Drive). 5 rows (Drone, Lancer, mothership, Scout, Surveyor), 4 options each (a-d), rows start
empty. Images only: nothing is wired into the view.

## Recipe

240's pipeline, from the repo root:

1. `art/swarm_art/refs/panel_icons.png` is 240's style ref, copied (`240_space_art_round/make_refs.py` rebuilds
   it in `art/space_art/refs/`).
2. `python experiments/results/244_swarm_art_round/make_prompts.py`: `prompts.json` and
   `labels.json`. Edit the script, not the JSON.
3. `node scripts/art/gen.mjs --recipe=experiments/results/244_swarm_art_round --round=swarm_art`:
   20 draws into `art/swarm_art/raw/<row>-<key>.png`.
4. `python …/compose.py`: imports 240's `compose.py` for its keying, `DISPLAY` sizes, close-up
   size and starfield, lays options out as 240 does, and adds Earth's picked Hornet (`art/space_art/raw/hornet-b.png`, keyed the
   same way, at its 72 px display size) right of a faint divider in every option image. Writes
   the manifest, the option PNGs, `hornet-b-reference.png` and `lineup_<a-d>.png` (each key's
   five types plus the Hornet; keys are concepts per type, so a lineup is a mix, not a family).

## Choices

- **One color per type, four shapes.** Matt's round-1 picks fix the color (Drone, mothership,
  Surveyor cyan; Lancer, Scout violet-magenta), so a row's options differ in concept, not palette.
- **The prompt's "alien" part** asks for dark obsidian-glass hulls, light from inside, unfamiliar
  symmetry, joins that don't touch and floating parts, and bans organic forms (flesh, veins,
  tentacles, fins, eyes, shells) and Earth's cues (white, grey or silver hulls, nozzles, turrets,
  cockpits, orange).
- **The style ref's warm rim is refused in words.** 240 found the panel icons put an orange rim
  on every swarm draw; this round's style line takes the icons' technique, not their palette.
- **Hornet as a reference, not an option.** The picker has no non-selectable slot, so the Hornet
  sits inside each option image, beside the display-size craft, and each row's note says so.

## Findings

- None has an orange rim: every hull is dark glass with cyan or violet light, and beside the
  gunmetal-and-orange Hornet the swarm reads as another fleet at a glance. Two lean organic:
  Scout d's spars are tapered stalks with bulb tips, and Lancer d came back a curved crescent
  blade (horn-like), not the straight one asked.
- The Hornet is re-cut from its raw draw (`art/space_art/raw/hornet-b.png`), not taken from
  `art/pickers/space_art/hornet-b.png`, which has 240's starfield and close-up baked in; the
  same cutout and 72 px fit give the same sprite.
- Mothership c's prompt asked for an "eye-like" core, against the part's own no-eyes line; the
  draw is a plain glowing core and its label says "core".
- Floating parts came through on most draws (the Drone's core, the Lancer's rings, the Scout's
  sensor shards, the Surveyor's detached arrays, the mothership's halo and ring segments).
- The mothership's four are all roughly round (a ring, a lattice, concentric rings with a drone
  forge, a split sphere): unlike any other swarm craft, but c and d are the closest pair.
- Drone d ("split chevron") came back as one solid chevron with a bright seam, not two halves.
  Labels describe what came back (`MISSED` in `make_prompts.py`).
- Every Drone concept still reads at 36 px as a triangle or dart; the Lancer's thin rails and
  rings read as a slim bar at 64 px.
- 20 draws, about 30-40 s each at pool 3, none refused.
