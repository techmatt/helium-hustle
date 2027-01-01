# 647: ATLAS's portrait, round 1 (picker `atlas_portrait_r1`)

Picker: `art/pickers/atlas_portrait_r1/manifest.json` (the shared, uncommitted `art/` folder): one row,
what the slot shows today first (`current`, the Adversaries nav painting), then seven candidates,
nothing selected. `index.html` beside it shows the same pictures on one page, unscaled. Nothing is
wired: a later item ships the pick.

Each picture holds the candidate at 720 px over the speculators' portrait, and at the right, pixel
for pixel, the game's own cards, dark over light: the tops of ATLAS's and the speculators' cards in
the Adversaries view, and of their two system cards. They are captures of the running game with only
ATLAS's portrait slot filled, at the 384 px a portrait ships at, not drawn copies.

## The candidates

| Key | Idea |
|---|---|
| `monolith` | the machine itself: a stepped iron tower split by one violet seam |
| `pit` | the mine as his body, from straight above |
| `controlroom` | the control room with nobody in it: an empty stool under a wall of switches |
| `emblem` | an iron seal: three ingots in a forged ring |
| `press` | the forging press and its row of identical ingots |
| `holdings` | the landholder's table: the Moon in iron, lit plot by plot, a few amber ones still a neighbor's |
| `burden` | an iron gantry holding up a ball of ore like a small moon |

**Executor's pick: `monolith`.** One bold shape that survives 128 px, and the coldest, oldest and
heaviest of the set; its seam of violet is the whole accent. Runner-up: `holdings`, which alone says
what he does to the player (it shows him taking the plot beside the amber ones), but is busier small.

## His look

Iron, rust plate and rivets as in his two slides (313's `atlas_look`), with violet in place of their
white-blue lights, since violet is his color in the UI. The slides keep their blue.

## Cuts and redraws

| Draw | Why |
|---|---|
| `atlas-wheel` (a bucket-wheel excavator) | cut: the violet is a thin line at card size |
| `atlas-relays` (a wall of iron relay drawers) | cut: reads as filing cabinets |
| `atlas-pit`, first (`.try1`) | from an angle the terraces muddled at 128 px; redrawn from overhead |
| `atlas-holdings`, first (`.try1`) | the arm held a clear violet block, like glass or crystal; now an iron stamp |
| `atlas-controlroom`, first (`.try1`) | a big swivel chair at a window: at 128 px an office chair, not a machine, with dim violet |
| `atlas-emblem`, first (`.try1`) | read as an empty picture frame |
| `atlas-emblem`, second (`.try2`) | its jointed clamps read as a robot's shoulders and arms |

14 draws, about a minute each, none refused (`art/atlas_portrait_r1/raw/log.jsonl`).
`art/prompts.json` holds the last prompt of each.

## Recipe

From the repo root, after `npm ci` and `npm run build` in `web/`, with a `vite preview` running:

1. `python experiments/results/647_atlas_portrait_art_r1/art/refs.py`: the speculators' portrait and
   slide `atlas_2` as references.
2. `node scripts/art/gen.mjs --recipe=experiments/results/647_atlas_portrait_art_r1/art --round=atlas_portrait_r1 [<id> …]`:
   square originals (1254 px) in `art/atlas_portrait_r1/raw/atlas-<key>.png`.
3. `python …/art/portraits.py`: each at 384 px WebP in `out/647_atlas_portrait_art_r1/webp/`.
4. `HH_URL=http://localhost:<port>/ node …/art/shots.mjs`: the card captures (about 30 s).
5. `python …/art/compose.py`: the picker.

## For the wiring item

The pick's `<key>.webp` from step 3 (29 to 51 KB; the speculators' is 35) goes to
`web/src/assets/adversaries/atlas.webp`; both cards take it from there by id
(`web/src/ui/adversaryLook.tsx`), whose comment calls ATLAS's art missing, as does
`docs/rulings/ui-adversaries.md` of any adversary without art. The pick also joins
`docs/rulings/art.md`.
