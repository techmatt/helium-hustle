# 565: pictures for the four Act 2 teaching quests (picker `act2_pictures_r3`)

Picker: `art/pickers/act2_pictures_r3/manifest.json` (the shared, uncommitted `art/` folder), 4 rows
of 4 options, nothing selected and no `current` (the quests are new). Each image carries a strip with
Story's thumbnail at 2x and 1x: 60x40, the side quest's 45x30. Nothing is wired: a later item ships
Matt's picks.

## Recipe

From the repo root (Node 24, Python with Pillow and numpy, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/565_art_teaching_quest_pictures/copy_refs.py`: `art/act2_pictures_r3/refs/` gets
   301's two style pictures, the shipped `cortex.webp` for HELIOS's server rack, and sheets of the
   shipped building cards each draw needs.
2. `node scripts/art/gen.mjs --recipe=experiments/results/565_art_teaching_quest_pictures/quests --round=act2_pictures_r3 --pool=3`:
   originals into `art/act2_pictures_r3/raw/<row>-<key>.png` (1536x1024). Style parts are 301's quest
   recipe, the preamble cut to the base; `no_text` also covers screens, pads and hulls, and a new
   `helios` part says it has no body (no humanoid robot, face or people).
3. `python experiments/results/565_art_teaching_quest_pictures/touchup.py`: paints out small
   blemishes in two draws (below). Its coordinates fit those two draws only, so it stops if either
   has been redrawn.
4. `python experiments/results/565_art_teaching_quest_pictures/build_picker.py`.

20 draws, none failed or refused (`art/act2_pictures_r3/raw/log.jsonl`).

## Redraws and touch-ups

The earlier version of each is kept beside it as `.try1.png`; never ship one.

| Draw | Why |
|---|---|
| `parallel-jobs` | redrawn: five small machines in a stiff row, half the frame empty |
| `parallel-arms` | redrawn: marks on a circuit board looked like letters; it is now a plain solar tile |
| `electric_sheep-drift` | redrawn: one sheep had two heads, and the sheep were too small for the thumbnail |
| `electric_sheep-leap` | redrawn: slender, long-eared sheep that read as rabbits |
| `runs_itself-aerial` | touched up: two speck-sized astronauts and lettering-like smudges on an excavator |
| `electric_sheep-asleep` | touched up: vent slots and a lit row of ticks on the rack that looked like letters |

## Notes for picking

- Every picture was looked at whole at full size for text and digits, and the likeliest spots
  enlarged (racks, screens, hulls, the busy bases): none is left. Rack lights are plain bars and dots.
- Thumbnail read: best are `streams`, `racks`, `rounds`, `window`, `graze`, `drift` and `leap`. In
  `asleep` the sheep becomes a warm glowing mound. Weakest are `wide` (small shapes under a black
  sky, which is its point), and `aerial` and `nightshift` (busy; the rocket's plume carries them).
- `rounds` and `window` show the Excavator from almost the same angle; the settings differ.
- `nightshift` shows a second rocket standing on its pad, but no building going up; the other three
  `runs_itself` pictures show one.

## Shippable source files, for the wiring item

Each ships as `web/src/assets/quests/<key>.webp`, 768x512, with `"picture": "<key>"` on the quest's
row. 080's `process.py` shows the WebP step, but it names files `<row>_<key>` and lists Act 1's picks. The picker JPEGs are previews, not sources.

| Row | Quest | Sources in `art/act2_pictures_r3/raw/` |
|---|---|---|
| `parallel` | Parallel Processing | `parallel-streams.png`, `parallel-racks.png`, `parallel-jobs.png`, `parallel-arms.png` |
| `letting_go` | Letting Go | `letting_go-wide.png`, `letting_go-rounds.png`, `letting_go-window.png`, `letting_go-loop.png` |
| `runs_itself` | The Base Runs Itself | `runs_itself-aerial.png`, `runs_itself-pads.png`, `runs_itself-raising.png`, `runs_itself-nightshift.png` |
| `electric_sheep` | Electric Sheep (side) | `electric_sheep-graze.png`, `electric_sheep-drift.png`, `electric_sheep-asleep.png`, `electric_sheep-leap.png` |

All 16 keys are words, unique across the rows, and none clashes with a shipped
`web/src/assets/quests/` stem.
