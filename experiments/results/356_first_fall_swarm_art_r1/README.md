# 356: First Fall slide 2 with a smaller swarm (picker `first_fall_swarm_r1`)

Picker: `art/pickers/first_fall_swarm_r1/manifest.json` (the shared, uncommitted `art/` folder),
one row (`s2_2`): the shipped slide first (`current`), then 4 candidates, nothing selected, all
shown as the game's 16:9 center crop. The shipped image is untouched; nothing is wired.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/356_first_fall_swarm_art_r1/copy_refs.py`: the shipped slide's
   original, `art/quinn_scenes_r1/raw/s2_2-1.png` (215's pick), into `art/first_fall_swarm_r1/refs/s2_2.jpg`.
2. `node scripts/art/gen.mjs --recipe=experiments/results/356_first_fall_swarm_art_r1/slides --round=first_fall_swarm_r1 --pool=4`:
   originals into `art/first_fall_swarm_r1/raw/s2_2-<key>.png` (1536x1024).
3. `python scripts/art/picker.py --round first_fall_swarm_r1 --captions experiments/results/356_first_fall_swarm_art_r1/slides/captions.json --width 1200`.

4 draws, 62-75 s each, none failed or refused (`art/first_fall_swarm_r1/raw/log.jsonl`).

Every draw repaints the shipped slide (its only ref), so the shattered solar field, the burning
base, the dome, the dish and Earth stay nearly as painted; only the sky changes. Style parts
`painterly`, `shape` and `slide` are 313's word for word, the preamble 218's; `no_text` is
313's without its display clause. The part `formation` replaces 218's `swarm` ("countless small
dark angular machines ... in vast glittering clouds"; 212's own prompt for the shipped draw is
not in the repo, so that it drew the blanket is likely, not checked); `bleak` keeps the fires
and smoke.

## The candidates

| Key | Sky |
|---|---|
| `wedge` | one wedge of about 30 drones from the upper left toward the base, a row of descent streaks under it, a few toward Earth |
| `columns` | three small chevrons of about 10 each in a descending line, a streak behind each, a faint file crossing Earth |
| `ribbon` | one long curved string of about 40 small drones past Earth, ships peeling off into streaks that hit the base and the solar field |
| `split` | a thin arm of tiny drones streaking into Earth's night side, and a closer arm of a dozen large drones diving onto the base |

Notes for picking: `columns` has the emptiest sky (its ships are small, so it reads least
menacing); `split` is the only one where the descent on Earth is as clear as the one on the
Moon, its near drones larger than the rest of the set. No digits or text in any draw. In the
16:9 crop, `wedge`'s and `split`'s top drones and `columns`' top chevron are cut by the top
edge (against the recipe's keep-out of the top twelfth); the current slide's swarm is too.

## Shipping the pick (the follow-up item)

- Source: `art/first_fall_swarm_r1/raw/s2_2-<key>.png` (1536x1024; the picker JPEG is a
  preview, not a source).
- Cut its center 16:9 crop, save 1920x1080 WebP quality 82 over `web/src/assets/scenes/s2_2.webp`
  (215's and 314's `process.py` recipe; 314's is the latest to copy).
- `content/scenes.json` already names image `s2_2`: no content or engine change, no golden or
  `RULES_REVISION` move. Record the pick in that item's `picks.json`
  (`"s2_2": "first_fall_swarm_r1:<key>"`). Picking `current` ships nothing.
