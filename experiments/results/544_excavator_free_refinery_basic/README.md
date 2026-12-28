# 544: the Excavator without research, the Refinery with Basic Blueprints, a Solar Panel at 7 energy

Revision 237. The Excavator opens with First Light (1.1) and needs no research. The Refinery needs Basic Blueprints and First
Shipment (1.3), not Advanced Blueprints. A Solar Panel makes 7 energy a day (was 6). The rulings:
[act1.md](../../../docs/rulings/act1.md), [buildings.md](../../../docs/rulings/buildings.md).

## Before and after

`timelines --timelines 4 --ideology nationalist --json --player <tier>` and `generalist --tiers skilled,medium,casual`, 12 careers a
cell, paired by seed on the fresh seeds 7205-7216, by [table.py](table.py). **main** is afa464a3; **Blueprints** is the Excavator and
Refinery change alone (d5a89834); **both** adds the panel (434264d4). Cells are means, but first launches are
medians. A bracket is the change from main and its standard error.

| Tier | Measure | main | Blueprints | both |
|---|---|---|---|---|
| skilled | Act 1, days | 3,550 | 3,406 (-145, SE 118) | 3,192 (-358, SE 110) |
| skilled | Credits, timeline 1 | 430,286 | 454,167 (+23,881, SE 19,821) | 567,924 (+137,637, SE 18,807) |
| skilled | Credits, timeline 2 | 1,167,038 | 1,154,778 (-12,259, SE 23,304) | 1,389,924 (+222,886, SE 25,673) |
| skilled | First launch, first Act 2 run, day | 270 | 293 (+23, SE 0) | 260 (-10, SE 0) |
| skilled | First launch, timeline 2's first run, day | 220 | 234 (+6, SE 6) | 207 (-12, SE 6) |
| skilled | Timelines 2 to 4 won | 36 of 36 | 36 of 36 | 36 of 36 |
| medium | Act 1, days | 3,550 | 3,406 (-145, SE 118) | 3,192 (-358, SE 110) |
| medium | Credits, timeline 1 | 424,169 | 456,449 (+32,280, SE 24,042) | 560,219 (+136,050, SE 19,719) |
| medium | Credits, timeline 2 | 1,134,825 | 1,138,125 (+3,301, SE 12,286) | 1,292,704 (+157,879, SE 16,958) |
| medium | First launch, first Act 2 run, day | 270 | 293 (+23, SE 0) | 260 (-10, SE 0) |
| medium | First launch, timeline 2's first run, day | 40 | 40 (+0, SE 0) | 40 (+0, SE 0) |
| medium | Timelines 2 to 4 won | 24 of 36 | 24 of 36 | 28 of 36 |
| casual | Act 1, days | 3,878 | 3,524 (-354, SE 56) | 3,479 (-400, SE 68) |
| casual | Credits, timeline 1 | 136,352 | 138,229 (+1,877, SE 3,137) | 162,990 (+26,638, SE 3,853) |
| casual | Credits, timeline 2 | 566,788 | 562,242 (-4,546, SE 14,698) | 608,714 (+41,926, SE 13,643) |
| casual | First launch, first Act 2 run, day | 453 | 423 (-30, SE 0) | 434 (-19, SE 0) |
| casual | First launch, timeline 2's first run, day | 187 | 54 (-133, SE 0) | 54 (-133, SE 0) |
| casual | Timelines 2 to 4 won | 20 of 36 | 15 of 36 | 22 of 36 |

A first run starts from the same base on every seed and little in it is random, so its first launch falls on one day for a tier (SE 0):
those rows are one opening each, not twelve. Skilled and medium play Act 1 alike.

## The sim player's change, apart from the rules

The player waited for the Smelter's and Refinery's research before it dug. `ahead_of_research` (`agents/generalist/pick.rs`) buys the
Excavator while that research is short, if its price and energy are there. The same rules with the old player, then the new one:

| Tier | Measure | Blueprints alone: old, new | Both rules: old, new |
|---|---|---|---|
| skilled | Act 1, days | 3,353, 3,406 (+53, SE 101) | 3,275, 3,192 (-83, SE 110) |
| skilled | Credits, timeline 1 | 467,923, 454,167 (-13,756, SE 18,026) | 528,796, 567,924 (+39,128, SE 18,438) |
| skilled | Credits, timeline 2 | 1,193,799, 1,154,778 (-39,021, SE 16,202) | 1,391,380, 1,389,924 (-1,456, SE 19,265) |
| skilled | First launch, first Act 2 run | 293, 293 | 290, 260 |
| medium | Act 1, days | 3,353, 3,406 (+53, SE 101) | 3,275, 3,192 (-83, SE 110) |
| medium | Credits, timeline 1 | 468,384, 456,449 (-11,935, SE 13,652) | 534,207, 560,219 (+26,012, SE 17,112) |
| medium | Credits, timeline 2 | 1,156,446, 1,138,125 (-18,321, SE 10,920) | 1,316,030, 1,292,704 (-23,326, SE 25,299) |
| medium | First launch, first Act 2 run | 293, 293 | 290, 260 |
| medium | Timelines 2 to 4 won | 24, 24 of 36 | 30, 28 of 36 |
| casual | Act 1, days | 3,609, 3,524 (-86, SE 78) | 3,868, 3,479 (-389, SE 385) |
| casual | Credits, timeline 1 | 133,992, 138,229 (+4,236, SE 2,371) | 161,094, 162,990 (+1,896, SE 3,093) |
| casual | Credits, timeline 2 | 571,881, 562,242 (-9,639, SE 7,756) | 613,769, 608,714 (-5,055, SE 14,176) |
| casual | First launch, first Act 2 run | 423, 423 | 389, 434 |
| casual | Timelines 2 to 4 won | 17, 15 of 36 | 22, 22 of 36 |

## The example programs

Each set played from a new game on seeds 1-6, 2 to 4 timelines (`handsfree`), the old order against the new, both at revision 237.
These are development seeds. "Own goal" is the entry the set plays for.

| Program | Change | Credits, old to new | Own goal, old to new |
|---|---|---|---|
| `quick_start` | Basic Blueprints on 10 science; Advanced from day 41 | 375k to 401k (SE 2k) | 24 buildings, 24 |
| `plain_opening`: `year_of_rails` | no Advanced Blueprints | 175k to 177k (SE 2k) | 2,005 credits by day 365, 1,993 (SE 70) |
| `plain_opening`: `autopilot_fortune` | no Advanced Blueprints | 290k to 291k (SE 1k) | 20,516 credits, 20,369 (SE 149) |
| `set_in_stone` | Advanced after the first pad (`plain_advanced`) | 100k to 105k (SE 0.5k) | 2,293 days, 2,269 (goal 1,825) |
| `standing_order` | the same | 213k to 215k (SE 1k) | 12 research, 12 |
| `full_manifest` | the same | 98k to 97k (SE 3k) | done, done |
| `handsfree` (also `full_roster`, `iron_wall`) | three mines before the two Blueprints | timelines 1 and 2: 746k to 751k (SE 8k) | score over 4 timelines 5.0, 4.5: one seed of six won, none before |
| `two_minds` | the same | 1,072k to 1,090k (SE 14k) | rank 5.7, 6.0 |
| `base`: `generous_neighbor` | the same | 827k to 839k (SE 6k) | 31,350 Insight, 31,283 (SE 154) |
| `base`: `railgun` | the same | 642k to 653k (SE 12k) | not reached, either way |
| `handsoff_loadout` | two mines first, no Advanced Blueprints | 15.7k to 15.3k a run, in runs 9% shorter | - |
| `reference_opening.json` | no Advanced Blueprints | not read: a fixed yardstick | - |

`full_roster` and `iron_wall` hold the same economy as `handsfree` and were not played apart.

**Kept in their old order:** the long-run sets (`long_start`, `long_open` and the 14 that include them). Basic alone, then Advanced after
the first launch, cost `big_earner` 9% of its credits (SE 1.5%), down on 6 seeds of 6, and the benchmark set 5% over two timelines. Mines before both
Blueprints read level there (`big_earner` -0.1%, SE 6%; `first_profit` -7%, SE 4%; `helium_flood` -7%, SE 7%).
