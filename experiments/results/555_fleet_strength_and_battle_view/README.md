# 555: fleet strength by color, strength left, and the battle ahead

Revision 243. The rules: [rules/arrival-fleets.md](../../../docs/rules/arrival-fleets.md); the
rulings: [rulings/battle-fleets.md](../../../docs/rulings/battle-fleets.md) and
[rulings/battle.md](../../../docs/rulings/battle.md). No fight changed: the golden game's fingerprint is 242's.

## The strength shown against what the fights did

**542's fleets.** `hh-sim battle even`, 12 lights' worth each: played worth per point of ship strength, an even
fleet being 100 on each wave. *Shown* is the new strength of 100 points of that fleet.

| Fleet | Wave 1 | Wave 2 | Wave 3 | Mean | Shown | On main |
|---|---|---|---|---|---|---|
| Three colors, even | 100 | 100 | 100 | 100 | 100 | 100 |
| Industry + Aerospace | 73 | 79 | 74 | 75 | 82 | 83 |
| Industry + Society | 76 | 80 | 76 | 77 | 82 | 83 |
| Aerospace + Society | 85 | 94 | 83 | 87 | 82 | 83 |
| Industry alone | 57 | 58 | 54 | 56 | 58 | 67 |
| Aerospace alone | 65 | 73 | 83 | 74 | 58 | 67 |
| Society alone | 59 | 61 | 66 | 62 | 58 | 67 |
| Pickets alone | 62 | 64 | 59 | 62 | 62 | 67 |
| Half Pickets, half even | 81 | 84 | 79 | 81 | 82 | 83 |
| AEGIS alone | 68 | 72 | 68 | 69 | 62 | 67 |

**552's one-color cases**, against wave 1 (strength 100) with no intel, 40 battles each:

| Fleet | Shown | On main | Word | On main | Won |
|---|---|---|---|---|---|
| 17 Tenders | 92 | 106 | Likely lost | 79% | 0% |
| 20 Tenders | 108 | 125 | Too close to call | over 95% | 5% |
| 5 Dreadnoughts | 97 | 112 | Too close to call | 93% | 0% |
| 30 Pickets | 108 | 116 | Too close to call | 97% | 48% |
| 20 Cutters | 108 | 125 | Too close to call | 99% | 70% |
| 20 Hornets | 108 | 125 | Too close to call | 99% | 100% |

Industry is the weakest color for its strength and Aerospace the strongest; no color is special-cased, so 5
Dreadnoughts read "too close" and lose, 20 Hornets read the same and win.

## Strength left, estimated against played

`hh-sim battle left`, 40 battles a cell, each wave alone, rank 0. *Even fleet:* 12 lights. A lost fight leaves 0.

| Wave | Ratio | Won | Left, played | Estimate (exponent 2.4) | Square law | Word |
|---|---|---|---|---|---|---|
| 1 (100) | 1.0 | 18% | 4 | 0 | 0 | Too close to call |
| 1 | 1.2 | 100% | 69 | 78 | 66 | Too close to call |
| 1 | 1.5 | 100% | 137 | 123 | 112 | Clear win |
| 2 (112) | 1.0 | 38% | 9 | 0 | 0 | Too close to call |
| 2 | 1.2 | 100% | 78 | 87 | 74 | Too close to call |
| 2 | 1.5 | 100% | 140 | 138 | 125 | Clear win |
| 3 (216) | 1.0 | 75% | 48 | 0 | 0 | Too close to call |
| 3 | 1.2 | 100% | 173 | 168 | 143 | Too close to call |
| 3 | 1.5 | 100% | 287 | 266 | 242 | Clear win |

- The square law is up to about 15% of the fleet too low at 1.5 times a wave, so one exponent was fitted in place of the 2: 2.4 (over
  seven ratios its mean error is nil, the square law's 6% low).
- At 1.0 a wave can leave up to a fifth of the fleet where the estimate says none (wave 3). At 1.1 times wave 1 it reads high: about 52%
  against 20% played. Both read "too close to call".
- Fleets of 24 lights, 6 heavies and a mix of sizes come within 15% of the fleet at 1.2 and 1.5, worst at 1.2 times wave 2 (68 left of 134, estimated 87).
- Moderately uneven fleets (6-4-2 lights, each order) lose more in a narrow win: at 1.2, 46, 66 and 37 left of 120
  against wave 1, where the estimate says 78. At 1.5 they agree within 10%.

**Whole arrivals** ([chain.py](chain.py): 296 fleets of 14 mixes, 16 battles each, every wave in turn): with no intel a wave worded
"clear win" was beaten in all of its battles, by even and uneven fleets alike. Mean share of battles that beat waves 1, 2 and 3 (the range over fleets):

| Word | Even fleets | Uneven fleets |
|---|---|---|
| Clear win | 100%, 100%, 100% | 100%, 100%, 100% |
| Too close to call | 69% (38-100), 81%, 100% | 61% (0-100), 64% (0-100), 90% (6-100) |
| Likely lost | -, 0%, 6% (0-25) | 1% (0-6), 5% (0-100), 14% (0-100) |

So "likely lost" is sometimes wrong for an uneven fleet, never the other way round: some that read it on wave 2 or 3 win every time,
mostly Aerospace or Society alone, whose colors are worth more than the formula gives.

With the swarm's intel at rank 2 and at rank 5 (`chain.py <hh-sim> <scratch> 2`) "clear win" still holds: even fleets won all of them, and
the least sure uneven one won 13 of 16 (Industry and Aerospace at 1.27 times wave 1, rank 2).

## Careers, before and after

`timelines --timelines 4 --ideology nationalist --json`, 12 careers a tier, paired on fresh seeds 7387-7398, dce9c3b9
against 4184890f; tabled by `scripts/farm_pair.py`. The shown number and the sim players' ship pick (which
reads it) changed together.

| Tier | First Resonator win, before | After | Fleet strength at the arrival, timelines 1 to 4 (change) |
|---|---|---|---|
| casual | none in 4 timelines | the same | 65 (-1.5), 131 (+3.3), 143 (+0.8), 150 (+0.7) |
| medium | median 3; timeline 2: 2, 3: 5, 4: 3, never 2 | the same | 87 (+0.7), 187 (+3.2), 208 (+0.4), 181 (+0.6) |
| skilled | median 2.5; timeline 2: 6, 3: 6 | median 2.5; 2: 6, 3: 5, never 1 | 85 (-0.1), 210 (+0.3), 228 (-0.1), 149 (-3.5, SE 22) |

Casual's and medium's careers are the same games (credits, launches, ships and waves won all equal), only the shown strength
moved. Skilled's ship pick changed in some, and one career lost its timeline 3 win.

**What moved for an uneven fleet:** played fleets, a few points off even, read 1 to 3 points higher than on main; two even colors
read 82% (was 83%), one color 58% (67%), Pickets or AEGIS alone 62% (67%). With them move Armada's goal (a one-color fleet needs
15% more ships), Overwhelming Force's ratio, the timeline's record and chart. An even fleet reads as before.

## The page

[check.mjs](check.mjs) (its header has the command) plays edited Mid-Act 2 saves in the browser: timeline 1 with no second view, one wave
met and two "?", all three met, uneven, one-color and Picket fleets, between two waves of the arrival, and the
summary after an even and an uneven fight; no odds percentage on any, nothing cut at 1280 or 1600.
