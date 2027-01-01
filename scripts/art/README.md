# Art rounds

One committed copy of the art pipeline: `gen.mjs` draws candidates with Codex CLI's image tool,
`picker.py` builds the picker Matt chooses from. Copy a recipe, not these scripts.
**Pending art:** `python scripts/art/gaps.py` lists every building, project, research item, quest
and slide with no art of its own or borrowing another's, by kind, with counts (its test:
`python scripts/art/test_gaps.py`).

## A round

1. **A recipe folder** in the item's `experiments/results/<item>/` (committed, so the next round
   can start from it): `prompts.json` and `captions.json`, and a script that puts the round's reference
   pictures in `art/<name>/refs/` (git holds no images outside what ships; 580).
   The schemas are in the scripts' header comments; `example/prompts.json` is round
   `quinn_scenes_r3`'s (item 218).
2. **Draw:** `node scripts/art/gen.mjs --recipe=<folder> --round=<name> [<id> …] [--pool=N]`.
   Originals land in `art/<name>/raw/<id>.png` (`art/` is Matt's Drive, linked into every
   worktree, never committed); a redraw keeps the old one as `<id>.try<n>.png`; every attempt is
   a line in `log.jsonl`. With no ids it draws only what is missing, so a rerun after a usage
   limit picks up where it stopped (or after a safety-filter refusal: the image tool refuses an
   occasional prompt, e.g. a warship's weapon, and the same prompt usually draws on a rerun). `--dry` prints each prompt and its files, drawing nothing. Each draw costs Matt's Codex quota: run only what the item asks.
3. **Picker:** `python scripts/art/picker.py --round <name> --captions <folder>/captions.json`
   writes `art/pickers/<name>/manifest.json` and one JPEG per option. Options come from
   `art/<name>/raw/<row>-<key>.png`, so **name draws `<row>-<key>`** (`s2_3-1`): the row is the
   slot being picked, the key the candidate. `--crop none` keeps the whole picture (default: the
   16:9 center crop a story slide shows); a row's `current` puts the image in use now first.
4. **Picks:** Matt's choices are recorded in the item that wires the art, as a `picks.json` of
   row id to key (what ships is the files under `web/src/assets/<kind>/`), e.g.
   `experiments/results/215_quinn_scenes_wiring/picks.json` (a pick from
   another round is written `"<round>:<key>"`).

## Reference images

`codex exec -i <file>` attaches a picture; `gen.mjs` puts every `-i` before the other flags. The
model only knows what a picture is for if told, so the prompt says it in order: "The first
attached picture: …", from the ref's description in `prompts.json` `refs`. A ref may also be
another draw's id (repaint that draw); that draw is drawn first in the same run, and its file is
only checked when the dependent draw starts.

Dr. Quinn's references are her young look (`docs/art/README.md`); at 85 the image tool draws
her too young unless the prompt says "clearly eighty-five, never middle-aged, deeply
wrinkled" (212), and never with a cane (Matt).

## Slides and sprites

- Each recipe has one `body` (one prompt shape), so a round that mixes slides and sprites uses
  two recipe folders.
- `picker.py` shows a slide's bare crop; to show the slide's text over it as the game does:
  `experiments/results/591_quinn_forum_team_art/art/compose.mjs`.
- `picker.py` has no sprite layout: a ship round composes its own sheet (e.g.
  `experiments/results/240_space_art_round/compose.py`).
- Shipped sprites are `web/src/assets/space/*.webp`, their display sizes in
  `web/src/ui/battleData.ts` `LOOK`'s `shown` (Earth and the Moon: `spacePlace.ts` `BODY`); slides are `web/src/assets/scenes/`.
- Image-tool quirks: a style ref with a strong subject gets that subject copied, and "tug"
  without "space" can come back as a sea tug.
- The tool draws at most 1672 x 941 in 16:9, even when asked for more. For a picture shown larger,
  `experiments/results/631_splash_background_art_r1/art/finish.py` enlarges it to 2560 x 1440 and
  keeps it sharp. That round's `compose.mjs` also writes a full-window page beside the manifest,
  for a switch or a live view the picker page can't show. Both serve a later round too: `--round=<name>`
  for the first, the round's recipe folder for the second (636).
- To change only part of a picture (a new sky, the rest the same to the pixel), paint it by script under a
  mask rather than redraw: `experiments/results/639_splash_sky_art_r1/art/sky.py`.
- It ignores a size asked for by words or percent when a ref shows the thing bigger. Something
  hanging whole on plain black (Earth) is easily scaled after:
  `experiments/results/636_splash_background_art_r2/art/earth.py`.

## The example's refs

Not copied here (6 MB). `example/prompts.json` reads these from its round's `art/<name>/refs/`:

- `pick.png`: `art/quinn_scenes_r1/raw/s2_3-1.png` (Matt's round 1 pick),
- `quinn.png`: `art/quinn_young_r1/raw/lab.png` (her character reference),
- `a1_2.png`: item 212's `refs/a1_2.png` in its conductor kept folder (the Act 1 base slide;
  `web/src/assets/scenes/a1_2.webp` is the game's copy).
