# 313: ATLAS's two slides (picker `atlas_slides_r1`)

Picker: `art/pickers/atlas_slides_r1/manifest.json` (the shared, uncommitted `art/` folder),
2 rows (`atlas_1`, `atlas_2`), 5 candidates each, nothing selected, shown as the game's 16:9
center crop. Neither slide had a painting, so no row has a `current`. Nothing is wired: a later
item ships Matt's picks (and his final text, which replaces the draft in `content/scenes.json`).

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/313_art_atlas_slides/copy_refs.py`: the shipped slides `a1_2`
   (HELIOS's base) and `a1_3` (HELIOS's first rack) into `art/atlas_slides_r1/refs/`.
2. `node scripts/art/gen.mjs --recipe=experiments/results/313_art_atlas_slides/slides --round=atlas_slides_r1 --pool=4`:
   originals into `art/atlas_slides_r1/raw/<row>-<key>.png` (1536x1024). With no ids it also
   draws the cut `atlas_2-bridge` (kept in `prompts.json` as the record of the cut); the round
   then redrew `atlas_2-hall` with its revised subject and drew `atlas_2-crater`
   (the same command with `--pool=2 atlas_2-hall atlas_2-crater`).
   Style parts (`painterly`, `shape`, `slide`, `no_text`, `no_people`) are 301's scene recipe
   word for word; the preamble is 301's with the swarm left out (its "later helps Earth defend
   itself" clause and its swarm sentence), "Earth's ships and buildings" made "HELIOS's machines
   and buildings", and a sentence on ATLAS added. The slides with no HELIOS
   subject use `a1_2` as a style-only ref (`style`: "do not copy its subject").
3. `python scripts/art/picker.py --round atlas_slides_r1 --captions experiments/results/313_art_atlas_slides/slides/captions.json --width 1200`.

12 draws, 35-70 s each, none failed or refused (`art/atlas_slides_r1/raw/log.jsonl`).

## ATLAS's look (new; no ruling yet)

ATLAS had no art anywhere. The part `atlas_look` in `slides/prompts.json` sets one for this
round: heavy, blocky, riveted iron industry in dark gunmetal and rust-brown plate, lit by strict
grids of small cold white-blue lights (smelters, ore crushers, slag heaps, ore trains, square
stacks), against HELIOS's white, orange and amber. Impersonal and immense, never sinister (no
red eyes, faces or evil glow), per the brief's "a rival landholder, not a villain". Whichever
pick Matt makes fixes his look for later art (his adversary card has none yet).

## Cuts and redraws

| Draw | Why |
|---|---|
| `atlas_2-bridge` | a near copy of `citadel` (HELIOS's rack on the left, a cable to an iron wall on the right), and it put the rack's solar panel indoors. Replaced by `crater` |
| `atlas_2-hall`, first draw (`.try1`) | warm amber ceiling lamps (HELIOS's color) and a plain chamber with no hint of anything inside; redrawn all cold light, a glow at the sealed door's seams |

## Notes for picking

- No digits or readable text in any draw (checked at full size on the busiest: `sprawl`, `patchwork`).
- `sprawl` and `fracking` keep `a1_2`'s base on the left almost as painted there (the ref's
  subject carried over); the rest of each picture is new.
- `atlas_1-fracking`: HELIOS's excavators are working with their lamps on rather than clearly
  shut down; the cracks and dust read, the shutdown less so.
- `atlas_2-citadel` is the only `atlas_2` candidate with HELIOS in it ("meeting him there");
  `crater` shows his base as a speck at the top edge, near the 16:9 crop.
- `atlas_2-lattice` reads closest to a 3D render of the set.

## Shippable source files, for the wiring item

Every option's original is `art/atlas_slides_r1/raw/<row>-<key>.png` (1536x1024; the picker
image of the same stem is a JPEG preview, not a source).

| Row | Slot | Sources | Ships as |
|---|---|---|---|
| `atlas_1` | scene `atlas_first`, slide `atlas_1` | `atlas_1-{sprawl,patchwork,grid,fracking,border}.png` | `web/src/assets/scenes/atlas_1.webp`, 1920x1080 16:9 center crop |
| `atlas_2` | scene `atlas_first`, slide `atlas_2` | `atlas_2-{hall,citadel,clockwork,lattice,crater}.png` | `web/src/assets/scenes/atlas_2.webp`, same |

Not sources: `atlas_2-bridge.png` (cut) and `atlas_2-hall.try1.png` (superseded).
