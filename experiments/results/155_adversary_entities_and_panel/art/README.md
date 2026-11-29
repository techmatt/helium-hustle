# 155: Speculators card portrait, round 1

Picker `adversary_art_r1` (`art/pickers/adversary_art_r1/manifest.json`, in the shared,
uncommitted `art/` folder): one row, the Speculators' card portrait (kind `many`), the
placeholder first as `current` and 7 drawn options keyed 1 to 7, each captioned, nothing
selected (`current` is a plain tile with a red-orange falling chart arrow, standing for no
portrait). Nothing goes into the game here: until Matt picks, the card's slot shows the
Adversaries nav painting (`web/src/ui/adversaries.tsx`, `Portrait`). [overview.png](overview.png) shows every
option at the 128x128 slot size.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login), 156's
pipeline (`../../156_ideology_art_r2/`, built on `../../118_ideology_emblems_r1/`) with one
subject list instead of axes:

1. `node …/art/gen.mjs [<id> …] [--pool=N]`: square originals into `art/adversary_art_r1/raw/`,
   one log line each. `prompts.json` holds the preamble (who the Speculators are: funds, a
   financial entity, no people), style, the small-portrait framing and the subjects.
2. `captions.json` lists the kept draws, each with its one-line caption.
3. `python …/art/compose.py` (each option in a mock dark card at 128 and 160 px beside a sheet-drawn
   "Speculators" / "2 funds", plus the draw at 360 px), then `python …/art/picker.py` (also
   writes `overview.png`).

## Subjects

The 079 quest pictures drew speculators as red-lit drones, picture shorthand only. A fund is a
financial entity, so this round tries what a fund looks like from the Moon: a black glass tower
on Earth with a red eye (whole, and close on its lens), a trading floor of red falling charts
around a window on the Moon, a pack of red-eyed watcher satellites, a sigil (a talon closing on
the Moon), the player's cargo capsule falling through a storm of red market lines, and Earth's
night side as a red web beamed at the Moon. Every draw came out near-black and red as asked.

## Draws

9 draws, 4 at once, 32 to 43 seconds each (about 1.5 minutes of wall time for the first 8),
no failure, no usage limit (`art/adversary_art_r1/raw/log.jsonl`). Two cut before the picker:

- `sigil` drew its falling chevron as a letter W inside the ring.
- `sigil-blade`, the redraw, drew a red downward arrowhead through a ring: close to a real car
  maker's badge, and still read as a V.

## Notes

- At 128 px the tower, lens, terminal and talon read best (one central mass); the satellites
  and pile-on are busier. `earth-web` shows real continents (Earth itself, no landmark).
- `satellites` is the closest to 079's drone shorthand.
