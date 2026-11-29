# 156: ideology art, round 2 (Nationalist and Rationalist)

Picker `ideology_art_r2` (`art/pickers/ideology_art_r2/manifest.json`, in the shared,
uncommitted `art/` folder): a Nationalist row (current + 9) and a Rationalist row (current +
8), each option captioned, nothing selected. Humanist keeps its garden dome (Matt, 2026-11-28)
and sits in every sheet as a reference, not as a row. Nothing goes into the game here; a later
item ships the picks into `web/src/assets/ideology/`. [overview.png](overview.png) shows every
option at the card's 160x200 slot size, one axis per line.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login), 118's
pipeline (`../118_ideology_emblems_r1/`) with this folder's prompts:

1. `node …/gen.mjs [<id> …] [--pool=N]`: square originals into `art/ideology_art_r2/raw/`, one
   log line each. `prompts.json` keeps 118's preamble (plus "no people"), style, framing and
   shape; the two axis lines and the subjects are new.
2. `captions.json` lists the kept draws, each with its one-line caption.
3. `python …/compose.py`, then `python …/picker.py` (also writes `overview.png`).

## Telling the pair apart

The round-1 pair looked alike because both were tall white monuments with orange trim, lit in
their color (an obelisk, a vault). The new axis lines split them by **material and mass**, not
just hue:

- **Nationalist**: force and protection. Heavy, squat, armored, angular; dark gunmetal and
  charcoal plate, battle-scarred, crimson bands and glow, white and orange only as small
  markings; its sign a shield. Stars, hammers and real-world symbols are banned (118 found the
  red star read Soviet).
- **Rationalist**: close to the archive. Clean white surfaces, exact geometry and symmetry,
  instruments and measurement, open light, cobalt glow; nothing military.

Every Nationalist draw came out dark-and-red and every Rationalist one white (all blue-lit but
the cut prism); side by side in the overview no kept option of one axis could pass for the
other. The axis line's shield sign showed up as a crest on four subjects that didn't name one
(bastion, rampart, battery, gauntlet).

## Draws

20 draws (10 per axis), 3 at once, about 5 minutes of wall time, no failure, no redraw, no
usage limit (`art/ideology_art_r2/raw/log.jsonl`). Three cut before the picker:

- `nat-wall` came out as a second walled bastion, not a ring of barriers: too close to
  `nat-bastion`.
- `rat-prism` split the light into a full rainbow, not cobalt.
- `rat-array` drew one big dish, not the line of dishes asked for: weaker than the others.

## Notes for the shipping item

- The Nationalist candidates are darker and more saturated than the Humanist dome and the
  Rationalist set; that is the point of the brief, but the card's 2 px edge rule and red name
  may want checking against the darker panel.
- `nat-sentinel` shows the Moon in the sky (we are on it), and the gauntlet, battery and
  interceptors lean toward military-strategy-game territory; both are Matt's taste call.
- The square originals are 1:1; the shipped emblems are 4:5 webp at 320x400, and the sheets
  preview the 4:5 center crop. The card's slot is 160 px wide and the card's height (at least
  190 px), so 160x200 is an approximation.
