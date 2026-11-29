# 159: Speculators portrait, round 2, and an adversary palette

Two things for Matt to rule on; nothing in the game changes here.

1. Picker `adversary_art_r2` (`art/pickers/adversary_art_r2/manifest.json`, in the shared,
   uncommitted `art/` folder): one row, the Speculators' card portrait (kind `many`), what the
   slot shows today first as `current`, then 9 draws keyed 1 to 9, each captioned, nothing
   selected. [overview.png](overview.png) shows every option at the 128 px slot size.
2. The adversary palette proposal, below, with [palette.png](palette.png).

## Round 2's direction

Round 1 (`adversary_art_r1`, 155) drew funds as black glass and red light: Matt found none
fit, the red read as Nationalist and every option was far too sinister. Round 2 draws them as
day traders, after his reference (a busy stock-exchange trading floor, traders in bright team
jackets at curved desks under ticker walls): crowded, energetic, a bit chaotic and a bit
comic. Amendment #4658 put them on Earth (or nowhere in particular), working the lunar markets
from Earth floors and screens; the Moon appears only on their screens or in the sky.

The prompts (`prompts.json`) ask for yellow and gold to dominate (yellow team jackets, gold
and amber screen light) and keep red, green and blue out: no red or green chart lines, no blue
screens. Every chart and ticker is abstract (bars, dashes, blocks: no text, digits, logos or
real exchanges). People are allowed this round, since Matt's reference is people, but seen from
behind, in silhouette or too small for faces to matter; one option (`bots`) is trading robots
instead.

## Draws

11 draws, 4 at once, 33 to 68 seconds each, no failure, no usage limit
(`art/adversary_art_r2/raw/log.jsonl`). Two cut before the picker as near-duplicates:
`slips` (a trader from behind, arms up, under the Moon screen: the same picture as `trader`)
and `ticker-moon` (the Moon screen inside a ticker wall over a crowd: close to `floor`).

- Every draw came out warm gold on dark brown, as asked: none reads as red, green or blue.
- At 128 px, `trader`, `bots`, `huddle`, `ring` and `dome` read best (one focal shape);
  `floor`, `pit` and `board` read as "a busy floor" rather than as one thing.
- `huddle` and `desk` show the player's cargo capsule launching from the Moon on a screen:
  the only draws that tie the traders to the player's launches.
- `huddle` shows its traders in near-profile with simple painted faces; the rest are from
  behind or tiny.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login), 155's
pipeline with this folder's prompts and paths:

1. `node experiments/results/159_adversary_art_r2_and_palette/gen.mjs [<id> …] [--pool=N]`:
   square originals into `art/adversary_art_r2/raw/`.
2. `captions.json` lists the kept draws, each with its one-line caption.
3. `python …/compose.py` (each option in a mock dark card at 128 and 160 px, the title in the
   proposed speculators' gold, plus the draw at 360 px; `current` is today's stand-in, the
   Adversaries nav painting at 96 px and 80% opacity), then `python …/picker.py` (also writes
   `overview.png`).
4. `python …/palette.py` prints the palette table below (`PYTHONIOENCODING=utf-8` on this
   box) and draws `palette.png`, reading the current colors from `web/src/style.css` and
   `web/src/ui/icons.tsx`.

## Palette proposal

**Today the adversary color is the Nationalist color.** The Adversaries card draws an
adversary's name and its Active status in `--neg`, which is `#f28b82` (dark) and `#b4352c`
(light): exactly `--axis-nationalist` in both themes. Its pressure bar is the red fill.

The ideology values, as the theme has them (chip in `icons.tsx` `AXIS_COLORS`, the same in
both themes; text tokens in `style.css`):

| axis | chip | light text | dark text |
|---|---|---|---|
| Nationalist (red) | `#c62828` | `#b4352c` | `#f28b82` |
| Humanist (green) | `#2e7d32` | `#1f7a42` | `#62d98b` |
| Rationalist (cobalt blue) | `#1565c0` | `#1f5fa8` | `#8ab4f8` |

The proposal gives each adversary the same three values an axis has: a chip color for both
themes, and a text color per theme that clears 4.5:1 on its theme's card.

| adversary | hue | chip | light text | dark text |
|---|---|---|---|---|
| Speculators | yellow/gold | `#e3a91b` | `#8a6200` | `#f2c14e` |
| Rivals | violet | `#9a3fbf` | `#7b2d9e` | `#d29bf0` |
| Swarm | cyan/teal | `#00a3ad` | `#00727a` | `#4fd6dc` |

![Proposed adversary swatches beside the ideology, resource and rival chips, dark then light
theme](palette.png)

How far each value sits from its nearest neighbors against the ideology values, the resource, rival and
research-category chips and the theme's accent, gold and `--neg` tokens (CIEDE2000; about 2
is a just-visible difference, and the three ideologies are at least 38 apart from each other, value to value):

| adversary | value | hex | nearest ideology (ΔE00) | nearest resource chip (ΔE00) | nearest rival chip (ΔE00) | nearest research category chip (ΔE00) | nearest theme token (ΔE00) | contrast on card |
|---|---|---|---|---|---|---|---|---|
| Speculators | chip | `#e3a91b` | nationalist dark text `#f28b82` (33) | dyson_material `#ff9f1c` (10) | fringe9 `#9e9d24` (17) | Extraction `#a8743c` (20) | --gold (dark) `#d4af37` (6) | - |
| Speculators | light | `#8a6200` | nationalist light text `#b4352c` (29) | regolith `#8b5a2b` (10) | fringe9 `#9e9d24` (23) | Extraction `#a8743c` (11) | --gold-text (light) `#7a5a00` (4) | 5.5:1 |
| Speculators | dark | `#f2c14e` | nationalist dark text `#f28b82` (34) | energy `#f5d000` (8) | fringe9 `#9e9d24` (18) | Extraction `#a8743c` (25) | --gold-text (dark) `#ecc95e` (4) | 9.3:1 |
| Rivals | chip | `#9a3fbf` | rationalist chip `#1565c0` (26) | processors `#d63ad6` (12) | aria7 `#ec407a` (25) | Programs `#6a58d0` (11) | --neg (light) `#b4352c` (35) | - |
| Rivals | light | `#7b2d9e` | rationalist light text `#1f5fa8` (26) | processors `#d63ad6` (19) | aria7 `#ec407a` (29) | Programs `#6a58d0` (14) | --neg (light) `#b4352c` (35) | 7.7:1 |
| Rivals | dark | `#d29bf0` | rationalist dark text `#8ab4f8` (22) | science `#b388ff` (9) | aria7 `#ec407a` (27) | Self-Maintenance `#c0569a` (21) | --neg (dark) `#f28b82` (29) | 7.2:1 |
| Swarm | chip | `#00a3ad` | rationalist dark text `#8ab4f8` (24) | tachyon `#00c2c7` (9) | nodal `#006064` (25) | Program Analysis `#2a96a6` (5) | --gold (light) `#c9a227` (41) | - |
| Swarm | light | `#00727a` | rationalist light text `#1f5fa8` (23) | neodymium `#5f7d8c` (14) | nodal `#006064` (6) | Program Analysis `#2a96a6` (14) | --gold-text (light) `#7a5a00` (37) | 5.7:1 |
| Swarm | dark | `#4fd6dc` | humanist dark text `#62d98b` (24) | tachyon `#00c2c7` (6) | fringe9 `#9e9d24` (39) | Program Analysis `#2a96a6` (18) | --gold-text (dark) `#ecc95e` (39) | 8.9:1 |

**Disjoint from the ideologies.** Every value is at least 22 from every ideology value (Rivals'
dark text against Rationalist's light blue is the closest pair), and each sits in a hue the
axes leave empty: gold between red and green, violet past blue, cyan between green and blue.
A first try at Rivals in a bluer violet (`#7e57c2`) came within 18 of Rationalist and was
moved toward purple.

**Overlaps, noted (acceptable per the brief, but real):**

- Speculators' gold is all but the **kept-research gold**: its text colors are ΔE 4 from
  `--gold-text` in both themes and its chip 6 from `--gold` (the ∞ chip and gold edge). It
  is also close to the **accent text** (5), **energy** (lemon yellow, 8), **Dyson material**
  (orange, 10) and **Extraction**'s research chip (11). Any gold sits there: if Matt wants
  them apart, kept research would have to move, or the speculators could simply reuse the
  `--gold` tokens and accept that gold means both.
- Rivals' violet is close to **science** (lavender, 9), the **Programs** research chip (11)
  and **processors** (magenta, 12).
- Swarm's cyan chip is nearly the **Program Analysis** research chip (ΔE 5) and close to
  **tachyon** (6 to 9); its light text is near the **Nodal** rival's teal (6).
- Rivals' class color is not any single rival's: the four rival AIs keep their own chips
  (pink, orange, teal, olive), and the class color would mark the Rivals card and tracker.

Rejected: a magenta swarm (near the Nationalist pink text `#f28b82` and Aria-7), an orange
swarm or rivals (near Nationalist red, the accent and Crucible).

What adopting it would change, if Matt rules for it (not done here): new `--adv-<id>` text
tokens in both theme blocks of `style.css` and an adversary map beside `AXIS_COLORS` in
`icons.tsx`; the Adversaries card's name and Active status take the adversary's token instead
of `--neg`; the pressure bar a matching fill; the new text tokens join `scripts/contrast.mjs`'s
pairs.
