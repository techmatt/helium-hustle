# 378: a stronger, better-parameterized generalist (rules 144, no rules change)

The generalist's play changed (agent code only; `RULES_REVISION` unmoved). Measure: timelines
won (mothership beaten) per career, `timelines --timelines 8 --json --player strong --ideology
nationalist`, timelines 2-8 (timeline 1 is a certain loss), read by `tab.py` (370's) and
`left.py` (credits left in unfinished ships at a timeline's end).

## Fresh read (seeds 5903-5950, 48 careers, paired)

| arm | timelines won | careers felling | first fall (median of fellers) | waves/tl | ET/tl (k) | runs/tl | run days | won vs main (SE) |
|---|---|---|---|---|---|---|---|---|
| main dedc330c (skilled) | 41 of 336 | 36 | t4.5 | 1.69 | 119 | 7.1 | 2748 | - |
| **378 375202bc (skilled)** | **56 of 336** | **42** | **t3** | 1.47 | 125 | 5.9 | 3366 | **+0.31 (0.13)** |
| 378 375202bc (medium) | 51 of 336 | 39 | t4 | 1.56 | 120 | 6.2 | 3328 | vs skilled: −0.10 (0.13) |

Full columns: [fresh_table.md](fresh_table.md). On the tuning seeds at main, medium won 22 to
skilled's 44: the tiers separated there and barely do now (the Dream-and-processors play needs
fewer looks). Tier evidence on the tuning seeds: below, *Tiers*.

Unfinished ships at the timeline's end: main 54k of 193k ship credits a timeline (28%, 32k of
it in Dreadnoughts: 1 Dreadnought built in 336 timelines); 378: 28k of 163k (17%).

## Tuning read (seeds 5711-5758, spent; 48 careers each)

[tuning_table.md](tuning_table.md). One axis at a time on the shipped base:

- **Ship reach** (`ship_reach`): base 44 of 336. A first form read the pace off the credits
  already paid into ships (`a_reach100`, that formula no longer in the code): a slow start
  held every class shut, 2 of 336. Read off the timeline's credits earned instead: 30 / 50 /
  80% → 51 / **57** / 40. Kept 50.
- **Ship share** (`ship_share`, on the 50 above): 30 / 50 / 70% → 46 / **57** / 52. Kept 50.
  (`ship_band` 95 was cancelled for time.)
- **Boredom** (on the 50s above): `dream_procs` 6 or 8 alone changed nothing (byte-identical:
  the Nationalist's Dream never "paid", so the tool never ran). `boredom_value` 300 →
  55 (runs +636 days, Earth Tech +10k, first fall t3); with `dream_procs=8` → **64** of 336
  (+0.42 SE 0.13 on base). Kept both.
- Medium at base: 22 of 336 (skilled 44).

## Tiers

[tiers_table.md](tiers_table.md), tuning seeds at 375202bc: skilled 64, medium (15-day looks)
48 (−0.33, SE 0.11), skilled at 30-day looks 47 (−0.35, SE 0.14); medium at main 22. On the
fresh seeds medium trails by −0.10 (SE 0.13). Doubling medium's gap moves it no further from
skilled, so `MEDIUM_GAP` stays at 15 (it also sets the hands-off player's pre-`if` looks).

## What changed in play

1. **Ships it can finish** (`ship_reach=50`): a class is funded, or a part-paid one finished
   first, only while what it owes in credits is within half of what the timeline's earning
   pace brings by the arrival, plus credits on hand. Before, after two Cutters the pick moved
   to the class built least, a 150k Dreadnought, and sat part paid at the arrival.
2. **Dream broken for the Nationalist** (`boredom_value=300`, `dream_procs=8`): a point of
   boredom is priced at three times the run's average credits a day over the day's boredom,
   so Dream pays more often than the earner, and while the tool runs the player buys
   processors (cheap: a Data Center's 150 credits ×1.5 a copy) up to 8 so its Dream seats come
   on top of main's and Fund's. Runs last ~620 days longer (5.9 runs a timeline, was 7.1), so
   less of the timeline is retirement gap; Earth Tech a timeline +6k.

The new player wins more timelines but averages fewer waves a timeline (1.47 vs 1.69): its
won timelines come earlier and its lost ones lose wave 1 more often (it earns ~13% fewer
credits a timeline, Dreaming instead of earning).

## The new knobs (one line each: docs/rulings/sim-knobs.md)

`ship_reach`, `ship_share`, `ship_band`, `roster_band`, `boredom_value`, `dream_procs`,
`theorem_max`, `rank_procs`, `idle_reserve` (the last five were constants; `roster_band`'s
default is 33%, a hair under the old 1/3).

## Imbalances noticed (noted, not fixed)

- Launch income falls through a timeline: launches a run 19 → ~9 from run 1 to run 7, credits
  a day ~30 in run 1 against ~18 after (demand and the speculators).
- The Meditation Garden is never bought by a Nationalist (0 in every arm): its Earth Tech row
  is on Society, which an Industry-first player never reaches.
- The Dreadnought (150k credits) is out of reach of this economy: 1 built in 336 timelines.
- About half of a timeline's calendar is retirement gaps (7 runs × 8 years at base).
- Hornets (7,200 circuits) and AEGIS still sit part paid at the arrival (~9k and ~7k credits a
  timeline).
