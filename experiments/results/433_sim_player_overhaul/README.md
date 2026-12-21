# 433: the sim player overhaul

Player code and its docs only: no rule, content or config number moved, and `RULES_REVISION`
is unchanged. The tiers, their knobs and the rulings are in
[docs/rulings/sim-players.md](../../../docs/rulings/sim-players.md) and
[docs/rulings/sim-knobs.md](../../../docs/rulings/sim-knobs.md); this page is the evidence.

## The measure

Fleet battle strength held at the arrival, Act 2 timelines 2-4, one number a seed (the mean
of `falls[].end.fleet_strength` over `end.number` 2..4), paired by seed, on the Nationalist and
Humanist axes:

```
farm-seeds --at <sha> <first> <n> <out>.jsonl timelines --timelines 4 --player <tier> \
    --ideology <axis> --json --lean [--knobs k=v,...]
python experiments/results/433_sim_player_overhaul/tiers.py <reference>.jsonl <other>.jsonl ...
```

`tiers.py` prints each file's mean and its paired difference from the first file with the
standard error of that difference. `arms.sh` and `farm.sh` are the queues that farmed the
arms below. A 24-seed job is about 45-60 s on the farm (main box plus one browser worker)
once the commit is built, 3-5 min for a commit's first job.

## Development read (seeds 6597-6620, 24 seeds)

Old players are main at `9056125117`. Differences are against old skilled unless a row says
otherwise, `(SE)` after each.

| player | Nationalist | Humanist |
|---|---|---|
| old skilled | 182.4 | 109.6 |
| old medium (15-day looks, else skilled) | 187.1, +4.7 (6.5) | 124.5, +14.9 (4.9) |
| old casual (110-day looks) | 45.6 | 45.6 |
| **new skilled** (faded prices, a look every 15 days) | 191.5, +9.0 (5.8) | 135.5, +25.9 (3.2) |
| **new medium** (skilled with the simple ship rule) | 147.6 | 119.1 |
| **new casual** (casual's knobs, a look every 45 days) | 96.7 | 88.3 |

Old medium was not below old skilled: on Humanist it was clearly above. 45.6 is the floor of
the measure, a career that launches nothing of its own.

Steps on the new players: medium against skilled -43.8 (4.5) and -16.4 (3.5); casual against
medium -50.9 (5.8) and -30.8 (4.9).

### Casual's looks

Casual's knowledge alone (plain lines, no Arbitrage Engines, no Promote, ATLAS left alone,
simple ships) costs little at medium's pace, so its place also rests on how often it looks:

| casual's knobs, a look every | Nationalist | Humanist | against medium |
|---|---|---|---|
| 15 days | 140.7 | 110.1 | -6.9 (3.3), -9.0 (4.4) |
| 30 days | 137.9 | 120.2 | -9.7 (3.4), +1.1 (3.5) |
| 45 days | 97.2 | 90.8 | -50.4 (5.7), -28.3 (5.0) |
| 60 days | 45.6 | 45.6 | the floor |

(These rows were read before the diff review's fixes: casual then still bought Trade
Promotion and Speculator Analysis and wrote `fund <axis> up to rank K`. With both fixed its
45-day row is 96.7 and 88.3.) 45 days is the sparsest look that still builds a fleet, and the first that clears medium by
one SE on both axes. Between 45 and 60 days the player falls off a cliff to the floor (it no
longer keeps its programs fed through a run), which is the old casual's 110-day failure.

### Arms on skilled

Each arm is new code with one knob moved, against old skilled, Nationalist then Humanist.
"base" below is new skilled (faded, 15-day looks).

| arm | Nationalist | Humanist | kept |
|---|---|---|---|
| `rank_line=0` (the refactor alone) | +0.0 | +0.0 | play-neutral |
| `rank_line` on: `fund <axis> up to rank K` | -3.9 (6.3) | +4.9 (3.7) | yes, a wash on the measure, one line fewer to keep fed |
| `faded=1`: commands priced on faded credits | +1.7 (5.6) | +22.6 (4.7) | yes |
| faded and `boredom_value=150` (277's price retuned) | -3.2 | +3.0 | no, 300 stays |
| faded and `min_gap=15` | +9.0 (5.8) | +25.9 (3.2) | yes: new skilled |
| faded and `min_gap=30` | -1.3 | +10.4 | no |
| `act2_rank=5` (the axis's rank-5 projects) | -2.1 | +20.9 (3.7) | no: with faded, -8.8 and +15.1 |
| `cells=1` (Fuel Cells) | -19.7 (6.7) | -0.2 | no |
| `overclock=2`, `=4` | -22.4, +0.7 | -0.3, -2.7 | no |
| `build_line=1` (`buy land up to N`, `build X up to n`) | -19.8 | +7.8 | no |
| `ifs=1` (Conditional Logic, a fuel guard) | -7.7 | +11.4 | no: with faded it equals faded alone |
| `arrive_rush=400`, `=800` | -1.3, -4.8 | +4.1, +4.0 | no |
| `ship_reach=30` | -2.6 | +9.0 | no: on base with `arrive_rush=400`, -11.4 and -8.1 |
| base, `near_pads=1` | -4.7 | +20.0 | no |
| base, `tight=1` | -2.7 | +12.0 | no |
| base, `ship_day=0` | -37.2 | +3.9 | no |
| base, `ship_day=1600`, `=2400` | +3.4, -21.6 | +16.8, +20.4 | no |
| base, `ship_day=900` | -1.0 (4.8) vs base | -2.7 (4.5) vs base | no |
| base, `share_day=600`, `=1000` | -26.3, -30.4 vs base | -30.1, -35.6 vs base | no |
| base, `ship_band=75` | -11.5 (5.5) vs base | -17.7 (4.3) vs base | no |

A knob that was not kept stays in the code, off, with its line in `sim-knobs.md`.

## The earlier findings, from source

- **Ship spending (339).** A trace of seed 6597 shows 10-22% of a run's ship credits stranded
  in part-paid classes at the arrival, and the economy's growth frozen after about run day
  1,200 on one refinery. Every ship-rule arm above (earlier or later ship days, a share floor,
  a narrower band, a reach rule, an arrival rush) read level or worse, so the ship rules stand.
  What moved the measure was the economy feeding them: faded prices and more looks.
- **Industry focus after its capstone (330).** Already fixed: `fallback` (331, 332).
- **Rank-5 projects (285), Overclock (350), Fuel Cells (386).** Each is now a knob
  (`act2_rank=5`, `overclock`, `cells`); none read better, so each is off.
- **Commands priced unfaded (317).** Confirmed and fixed: `faded` is on.
- **`funnel_day` before the Charter (332).** Already fixed: `charter_wait` (335).

## Programs

Before this item the generalist wrote only plain command lines, their counts sized to the
processors that repeat them (430). Skilled and medium now write `fund <axis> up to rank K` for
their rank aim; casual (`plain`) keeps the bare Fund line.
`buy land up to N` and `build X up to n` (`build_line`), an `if` fuel guard after buying
Conditional Logic (`ifs`) and Overclock lines read level or worse and are off; `until done:`
and `while` found no line to earn a place, since the player rewrites its programs at each
look and a count does the same work.

## Balance observations (not acted on)

- A skilled career's Act 2 economy is small against ship prices: about one launch every 170
  days over runs of 2,500-3,800 days.
- Fuel Cells, Overclock and the rank-5 projects each cost a skilled player fleet strength at
  the arrival when bought on the player's present rules.
- Casual's knowledge handicap is worth 7-10 points of 150; the ship rules are worth 16-44.

## The final read (fresh seeds 6657-6704, 48 seeds)

New players at `a88a77f1`, old at main `9056125117`; the full output is [final.txt](final.txt).

| player | Nationalist | Humanist |
|---|---|---|
| old skilled | 179.8 | 109.5 |
| old medium | 185.9, +6.1 (3.9) on old skilled | 113.4, +3.8 (3.4) |
| old casual | 46.9 | 46.9 |
| **new skilled** | 192.7, +12.9 (3.9) on old skilled | 130.7, +21.1 (3.1) |
| **new medium** | 143.6, -49.1 (3.1) on new skilled | 113.7, -17.0 (2.9) |
| **new casual** | 104.9, -38.7 (3.1) on new medium | 88.5, -25.2 (3.4) |

New skilled is ahead of old on both axes, and each tier step is 5 to 16 SE wide. New casual
launches 0.7-0.9 ships of its own a timeline and banks about 166,000-193,000 credits where
old casual launched none and banked about 32,000.
