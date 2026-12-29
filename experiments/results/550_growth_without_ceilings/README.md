# 550: growth without ceilings

Revision 241. The rules: the credits record, the launches' share of shipyard output, dearer ships, the
Orbital Drydock, Earth Tech's row order ([rules-history](../../../docs/rules-history.md)).

`hh-sim timelines --timelines 4 --ideology nationalist --json`, seeds 7279-7290, 12 paired careers a tier from
a new game. Before is be819670, after is 4d2d24b3. Tables: [read.py](read.py). The page: [check.mjs](check.mjs).

## Before and after

Means at each timeline's first arrival; credits in thousands. A copy is an Orbital Drydock.

| Player | Timeline | Credits | From commands | Earth's ships | Player's ships | Strength | Copies | Credits in unfinished ships |
|---|---|---|---|---|---|---|---|---|
| Casual | 1 | 313 → 388 | 11 → 37 | 8.7 → 8.0 | 3.7 → 0 | 55 → 69 | 0 | 41 → 24 |
| | 2 | 944 → 892 | 20 → 104 | 14.9 → 13.3 | 12.5 → 0.7 | 129 → 128 | 0 | 41 → 255 |
| | 3 | 1,152 → 1,103 | 23 → 108 | 15.3 → 14.3 | 13.8 → 1.5 | 141 → 152 | 0.2 | 47 → 287 |
| | 4 | 1,211 → 1,137 | 23 → 116 | 15.4 → 14.3 | 15.0 → 1.1 | 150 → 152 | 0.8 | 49 → 226 |
| Medium | 1 | 598 → 632 | 10 → 49 | 10.0 → 9.9 | 8.8 → 0.2 | 88 → 90 | 0 | 33 → 247 |
| | 2 | 1,280 → 1,271 | 18 → 88 | 16.3 → 16.3 | 19.0 → 3.0 | 166 → 178 | 0 | 38 → 271 |
| | 3 | 1,505 → 1,360 | 19 → 88 | 16.0 → 16.8 | 23.6 → 3.1 | 193 → 198 | 1.0 | 41 → 162 |
| | 4 | 1,582 → 1,392 | 20 → 92 | 16.1 → 17.3 | 24.8 → 3.2 | 204 → 202 | 1.1 | 37 → 150 |
| Skilled | 1 | 604 → 641 | 10 → 51 | 9.9 → 9.9 | 10.1 → 0.2 | 99 → 90 | 0 | 15 → 217 |
| | 2 | 1,357 → 1,283 | 16 → 81 | 16.5 → 16.8 | 26.1 → 5.1 | 214 → 211 | 0.3 | 6 → 37 |
| | 3 | 1,679 → 1,417 | 19 → 86 | 16.8 → 17.9 | 35.0 → 4.8 | 274 → 231 | 1.1 | 27 → 18 |
| | 4 | 1,356 → 957 | 16 → 51 | 12.3 → 10.3 | 26.3 → 2.8 | 194 → 112 | 1.3 | 28 → 74 |

Skilled's timeline 4 is mixed on both sides: most careers have won by then.

| Player | First win, before | After |
|---|---|---|
| Casual | never in 4 (12 of 12) | never in 4 (12 of 12) |
| Medium | median 4 (3: 2, 4: 6, never: 4) | median 4 (3: 2, 4: 7, never: 3) |
| Skilled | median 2 (2: 7, 3: 5) | median 2 (2: 9, 3: 2, 4: 1) |

Timeline 1 falls in every career of every tier, and none wins its first wave.

Credits fall from timeline 3 on: medium −146 ± 16 and −190 ± 38 thousand (paired, standard error), skilled
−262 ± 48. The record after timeline 4 pays medium
×1.37, not ×1.44. On the same credits the new curve pays more than the old one (before the wave bonus, ×1.39
against ×1.35 at 1.6 million), but it counts them less the record's own bonus, about a quarter of them. The Vault at row
6 costs launch income too (below).

## The rule and the players apart

The new rules with main's players (`baseline.py HEAD --agents-from be819670`), then with this item's, which buy the
Drydock when it returns its price and check that a light can be finished before starting it:

| Player | Timeline | Credits, old players → new | Paired | Strength | Paired |
|---|---|---|---|---|---|
| Casual | 2 | 881 → 892 | +11 ± 34 | 133 → 128 | −5 ± 5 |
| | 4 | 1,123 → 1,137 | +14 ± 30 | 148 → 152 | +4 ± 3 |
| Medium | 2 | 1,243 → 1,271 | +28 ± 29 | 173 → 178 | +4 ± 4 |
| | 4 | 1,414 → 1,392 | −22 ± 36 | 204 → 202 | −2 ± 4 |
| Skilled | 2 | 1,273 → 1,283 | +9 ± 14 | 210 → 211 | +1 ± 1 |
| | 3 | 1,420 → 1,417 | −3 ± 27 | 233 → 231 | −1 ± 2 |

First wins: medium's median is 4 and skilled's 2 with either. The change above is the rules', not the players'.
One effect this read didn't look for: the players stopped Promoting ([551](../551_fleet_balance_two_ways/README.md),
*The players no longer Promote*).

## The swarm's scale

`swarm_scale` 14.2 → 7, `strength_scale` with it, so wave 1 at intel rank 0 still reads 100. A rough read on spent
seeds, re-read after the Aerospace order changed:

| Scale | Medium's first win (aim 4) | Skilled's (aim 2) |
|---|---|---|
| 7.8 | never in 9 of 12 | 3.5 |
| **7** | **4** (3: 7, 4: 3, 5: 4, never: 2 of 16) | **2** (11 of 12 in timeline 2) |

Casual had no win in 7 timelines (its aim is 8).

## Aerospace's order

- The Laser Uplink's 2,000 energy is paid in timeline 1 by nearly every career of every tier, so it stays.
- It adds 6 credits to a Run Simulations. Two processors on it earn back the 6,000 credits in 500 days, and the
  400 circuits as well (31.5 credits each at base value) in about 1,550: about one early run.
- **The Vault at row 6 costs medium about a tenth of its credits; the Uplink adds nothing after timeline 1.** Read
  again at revision 247 (562: seeds 6657-6680, 24 paired careers, standard error in brackets), one thing changed at a
  time:

| Change | Timeline | Credits, thousands | Launches | From commands, thousands | Strength |
|---|---|---|---|---|---|
| The Vault at row 6, not 1 (Uplink never paid for) | 1 | 647, −64 (4) | 706, −115 (8) | 11, +1 | 90, −5 (1) |
| | 2 | 1,280, −114 (13) | 1,111, −103 (16) | 20, +1 | 206, −11 (3) |
| | 3 | 1,416, −155 (17) | 1,084, −131 (14) | 21, +3 | 225, −21 (4) |
| The Uplink paid for, against never | 1 | 583, +36 (4) | 591, +57 (7) | 12, +36 | 84, +5 (2) |
| | 2 | 1,165, −3 (16) | 1,008, −25 (18) | 21, +79 | 195, −4 (3) |
| | 3 | 1,260, 0 (16) | 953, +3 (17) | 24, +78 | 203, +2 (2) |

550 blamed the Vault on weaker evidence: a before and after that moved both rows and the price, and a 12-career read of
never paying for the Uplink, of which it gave only timeline 2. (In timeline 3 those careers earned more without it,
1,475 against 1,371 thousand; the 24 above don't repeat that.)

## Achievements earned in the four timelines, of 12

| Entry | Casual | Medium | Skilled |
|---|---|---|---|
| Full Roster | 12 → 0 | 12 → 5 | 12 → 12 |
| Iron Wall | 0 → 1 | 11 → 12 | 12 → 12 |
| Overwhelming Force | 0 → 0 | 0 → 0 | 12 → 7 |

The hands-free ship sets (seeds 6657-6659, 4 timelines) earn none of the three. Funding three colors at once they
finished no ship; `handsfree` and `iron_wall` now fund Tenders alone, one a timeline (fleet strength about 94 from
timeline 2, not 80), and still lose wave 1 at 0.8 to 0.9 of its strength. `full_roster` can't pay three ships
(450,000 credits) from the 450,000 it earns in a timeline.
