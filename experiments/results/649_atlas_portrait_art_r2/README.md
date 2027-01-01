# 649: ATLAS's portrait, round 2 (picker `atlas_portrait_r2`)

Picker: `art/pickers/atlas_portrait_r2/manifest.json` (the shared, uncommitted `art/` folder): one row,
what the slot shows today first (`current`), then seven candidates, nothing selected. `index.html`
beside it shows the same pictures on one page, unscaled. Nothing is wired: a later item ships the pick.

Matt picked none of round 1 ([647](../647_atlas_portrait_art_r1/README.md)) and named story slide
`atlas_2` as the baseline. Every candidate here is that slide's machine from another view: the lit bowl
at its center, rusted iron buttresses around it, rails and orange ore trains, gray regolith. Its
white-blue light replaces round 1's violet.

Each picture holds the candidate at 972 px over the slide (labeled as the baseline) and the
speculators' portrait, and at the right, pixel for pixel, the game's own cards, dark over light,
captured as in round 1.

## The candidates

| Key | View |
|---|---|
| `slide` | nearest the slide: its own view, made square |
| `steep` | from a steep angle, close: the core in the middle, six buttresses pointing in at it |
| `core` | close on the bowl and its rusted rim |
| `rails` | low from the rails, looking up: the lit core high above three great buttresses, an ore car close by |
| `overhead` | straight down: rings round the core, eight rails running out |
| `rim` | from the crater's rim: the core's light rising into the black sky |
| `quarter` | off center: the core at the upper right, three buttresses fanning out from it, a train running down |

**Executor's pick: `steep`.** At 128 px it is the clearest: one big white core, with six dark buttresses
all pointing at it. It is the most like something watching without being a face, and the train still
says iron trade. Runner-up: `rails`, the most imposing and the only one that looks up at him, but it strays
furthest from the slide.

## Cuts and redraws

| Draw | Why |
|---|---|
| `atlas-gate` (one buttress with a train coming out of its gate, the core above) | cut: close to `rim`, and its one squat block began to look like a head |
| `atlas-steep`, first (`.try1`) | too many small lights and plates at 128 px, the core small; redrawn closer and simpler |
| `atlas-rails`, first (`.try1`) | the rails outweighed a thin sliver of core; redrawn closer, the bowl tilted to the viewer |
| `atlas-rails`, second (`.try2`) | not a low view: it looked down into the bowl; redrawn from the track bed |
| `atlas-quarter`, first (`.try1`) | lit grids and a big train competed with a core cut by the corner, and the wheels' marks looked like digits |

12 draws, about a minute each, none refused (`art/atlas_portrait_r2/raw/log.jsonl`).
`art/prompts.json` holds the last prompt of each.

## Recipe

Round 1's, with this folder's scripts. From the repo root, after `npm ci` and `npm run build` in
`web/`, with a `vite preview` running:

1. `python experiments/results/649_atlas_portrait_art_r2/art/refs.py`: the slide's full-size original
   (`art/atlas_slides_r1/raw/atlas_2-crater.png`) and a close crop of its core.
2. `node scripts/art/gen.mjs --recipe=experiments/results/649_atlas_portrait_art_r2/art --round=atlas_portrait_r2 [<id> …]`:
   square originals (1254 px) in `art/atlas_portrait_r2/raw/atlas-<key>.png`.
3. `python …/art/portraits.py`: each at 384 px WebP in `out/649_atlas_portrait_art_r2/webp/`.
4. `HH_URL=http://localhost:<port>/ node …/art/shots.mjs`: the card captures (under a minute).
5. `python …/art/compose.py`: the picker.

For the wiring item: round 1's README, *For the wiring item*, with this round's `<key>.webp` (30 to 47 KB).
