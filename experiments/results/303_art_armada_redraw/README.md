# 303: Earth's Armada redrawn (picker `act2_pictures_r2`)

Picker: `art/pickers/act2_pictures_r2/manifest.json` (the shared, uncommitted `art/` folder),
one row `armada`, 6 options: round 1's pick `armada-launch` first as `current`, then 5 new
candidates, nothing selected. Each image carries a strip with Story's 60x40 thumbnail at 2x and
1x. Nothing is wired: a later item ships Matt's pick.

Matt's note on `armada-launch` (301): "just show one or two impressive ships, not a set of ships
all in a line." Every candidate keeps launch's subject and mood (a brand-new Dreadnought leaving
its orbital yard, amber scaffold lamps, blue engines lighting, Earth below) with one ship, or two
of different classes at different depths and headings.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/303_art_armada_redraw/copy_refs.py`: `art/act2_pictures_r2/refs/` gets 301's
   style picture (`heavy.webp`) and Dreadnought ref, and a Carrier ref cut from the shipped
   sprite. 301's five-class fleet sheet is left out on purpose: a sheet of classes side by side
   is what invites a row of ships.
2. `node scripts/art/gen.mjs --recipe=experiments/results/303_art_armada_redraw/quests --round=act2_pictures_r2 --pool=3`:
   originals into `art/act2_pictures_r2/raw/armada-<key>.png` (1536x1024). Style parts are 301's
   quest recipe word for word (`no_text` adds "no hull numbers"); a new ship-count part goes in
   every draw: `one_ship` (no other craft anywhere, not even distant specks, no half-built hulls
   in the scaffolding) or `two_ships` (two classes, different distances and headings, no third
   ship, no rows or formations, never two copies of a hull).
3. `python experiments/results/303_art_armada_redraw/build_picker.py`: runs `scripts/art/picker.py`
   (`--crop none`, `current` from `art/act2_pictures_r1/raw/armada-launch.png`) and adds the
   thumbnail strip.

With no ids, `gen.mjs` draws only what is missing from `raw/`; the two redraws below named
their ids (`... --pool=2 armada-maiden armada-escort`). 7 draws, 37-62 s each, none failed or
refused (`art/act2_pictures_r2/raw/log.jsonl`).

## Candidates and redraws

| Key | Ships | Composition |
|---|---|---|
| `maiden` | Dreadnought | head-on, prow nearest the viewer, the yard frame behind it |
| `escort` | Dreadnought + Carrier | Dreadnought large leaving the yard; a Carrier small, upper right, heading the other way |
| `keel` | Dreadnought | low angle on its underside as it clears the girders |
| `berth` | Carrier + Dreadnought | a Carrier's flank close in the foreground; the Dreadnought launching beyond |
| `wake` | Dreadnought | from behind and above, engines large, heading for Earth |

Every draw was checked at full size for ship count and text: no draw has a third ship, a second
copy of a hull, or digits. Two first draws (kept as `.try1`) were redrawn for composition, not
count: `maiden` came out a side view nearly the same as round 1's (prompt now forces the
head-on angle), and `escort`'s Carrier flew parallel to the Dreadnought (redrawn heading the other
way, bow to the left; the prompt asked for its bow toward the viewer and it came out still
mostly broadside, seen from above).

Thumbnail read: `maiden`, `keel` and `wake` read best at 60 px (one mass); `berth` is the
busiest at 60 px, the Carrier's flank and the yard blending into one tan block, and the
Carrier, not the Dreadnought its prompt asked for, is the main subject.

## Shippable source files, for the wiring item

| Key | Source | Ships as |
|---|---|---|
| any | `art/act2_pictures_r2/raw/armada-{maiden,escort,keel,berth,wake}.png` (1536x1024) | `web/src/assets/quests/<stem>.webp`, 768x512 (080's `process.py`); `"picture"` on Earth's Armada's quest row |

The picker JPEGs are previews, not sources; the `.try1` files are rejected first draws. The
stem is a word, never a quest number (docs/rulings/story-ui.md); none of the five keys clashes
with a shipped `web/src/assets/quests/` stem or with round 1's other keys.
