# 542: three colors, light and heavy

Revision 236. The rules: [rules/arrival-fleets.md](../../../docs/rules/arrival-fleets.md); the
rulings: [rulings/battle-fleets.md](../../../docs/rulings/battle-fleets.md).

## Played fights against the mix rule

`hh-sim battle even`: the size at which a fleet wins half its fights against a wave, as its worth
per point of strength before the mix, an even three-color fleet of lights being 100. *Rule*: what the mix
rule says.

| Fleet | Wave 1 | Wave 2 | Wave 3 | Mean | Rule |
|---|---|---|---|---|---|
| Three colors, even | 100 | 100 | 100 | 100 | 100 |
| Industry + Aerospace | 72 | 78 | 72 | 74 | 83 |
| Industry + Society | 76 | 78 | 76 | 77 | 83 |
| Aerospace + Society | 86 | 93 | 82 | 87 | 83 |
| Industry alone | 56 | 58 | 55 | 56 | 67 |
| Aerospace alone | 64 | 73 | 82 | 73 | 67 |
| Society alone | 59 | 60 | 66 | 62 | 67 |
| Pickets alone | 62 | 65 | 60 | 62 | 67 |
| Half Pickets, half an even mix | 78 | 82 | 78 | 79 | 83 |
| Even mix of heavies | 98 | 103 | 100 | 100 | 100 |
| Even mix, lights and heavies | 100 | 99 | 96 | 98 | 100 |
| AEGIS alone | 67 | 72 | 67 | 69 | 67 |
| AEGIS and 12 lights | 75 | 72 | 73 | 73 | 78 |

Two colors average 79 (rule 83), one color 64 (rule 67). Averaged over the colors the rule holds within
4 points; single fleets are up to 15 off, by which color is missing and which wave is met. A
`mix_cost` of 0.55 (82 and 63) would sit a little closer on average; 0.5 is Matt's "every 2% costs 1%" and is kept.

An even mix needs 0.96, 1.00 and 1.04 times waves 1, 2 and 3's shown strength for an even fight,
and wins 90% at 1.03 to 1.08 times that.

Against wave 2's entry pattern with units of only one type (three colors = 100):

| Only | Tender | Hornet | Cutter | Picket |
|---|---|---|---|---|
| Monoliths | **142** | 51 | 83 | 71 |
| Lancers | 84 | **147** | 50 | |
| Drones | 51 | 85 | **150** | |

## Played careers, before and after

Before is 76296461 (main at 541), after is 3c9a8c4a. `timelines --timelines 4 --ideology nationalist
--json`, 12 careers a tier, paired by seed on the fresh seeds 7193-7204, by [table.py](table.py). The rule and the
sim players' ship pick changed together (the old pick read what the rule cut), so nothing here says which did what.
Medium's and skilled's timeline 4 is a shorter one on both sides (it ends about day 25,000).

| Tier | Timeline | Measure | Before | After | Change (SE) |
|---|---|---|---|---|---|
| casual | 2 | Fleet strength at the arrival | 208 | 184 | -23 (8) |
| casual | 2 | Ships at the arrival | 12.2 | 12.9 | +0.7 (0.7) |
| casual | 2 | Waves won | 2.08 | 2.08 | +0.00 (0.12) |
| casual | 2 | Timelines won | 0.08 | 0.08 | +0.00 (0.12) |
| casual | 2 | Earth's share of the fleet, % | 48.2 | 74.7 | +26.4 (3.6) |
| casual | 2 | The player's own ships | 5.6 | 3.2 | -2.4 (0.5) |
| casual | 2 | Launches | 521 | 506 | -15 (16) |
| casual | 2 | Intel rank | 0.00 | 0.83 | +0.83 (0.17) |
| casual | 2 | Launch bonus on shipyard output | ×1.22* | ×1.67 | |
| casual | 2 | Fleet mix, % | | 88 | |
| casual | 3 | Fleet strength at the arrival | 241 | 212 | -30 (10) |
| casual | 3 | Ships at the arrival | 13.3 | 14.3 | +1.0 (0.8) |
| casual | 3 | Waves won | 2.50 | 2.75 | +0.25 (0.22) |
| casual | 3 | Timelines won | 0.58 | 0.75 | +0.17 (0.21) |
| casual | 3 | Earth's share of the fleet, % | 40.9 | 71.0 | +30.1 (2.1) |
| casual | 3 | The player's own ships | 6.5 | 4.1 | -2.4 (0.6) |
| casual | 3 | Launches | 599 | 582 | -17 (15) |
| casual | 3 | Intel rank | 0.08 | 0.58 | +0.50 (0.19) |
| casual | 3 | Launch bonus on shipyard output | ×1.23* | ×1.73 | |
| casual | 3 | Fleet mix, % | | 91 | |
| casual | 4 | Fleet strength at the arrival | 231 | 204 | -27 (25) |
| casual | 4 | Ships at the arrival | 12.7 | 13.9 | +1.2 (1.5) |
| casual | 4 | Waves won | 2.33 | 2.58 | +0.25 (0.43) |
| casual | 4 | Timelines won | 0.50 | 0.75 | +0.25 (0.25) |
| casual | 4 | Earth's share of the fleet, % | 38.1 | 65.7 | +27.7 (6.7) |
| casual | 4 | The player's own ships | 6.2 | 4.2 | -1.9 (0.7) |
| casual | 4 | Launches | 580 | 555 | -24 (37) |
| casual | 4 | Intel rank | 0.00 | 0.50 | +0.50 (0.15) |
| casual | 4 | Launch bonus on shipyard output | ×1.23* | ×1.71 | |
| casual | 4 | Fleet mix, % | | 89 | |
| medium | 2 | Fleet strength at the arrival | 335 | 338 | +3 (13) |
| medium | 2 | Ships at the arrival | 22.3 | 23.2 | +0.9 (0.6) |
| medium | 2 | Waves won | 3.00 | 3.00 | +0.00 (0.00) |
| medium | 2 | Timelines won | 1.00 | 1.00 | +0.00 (0.00) |
| medium | 2 | Earth's share of the fleet, % | 32.4 | 45.7 | +13.3 (2.0) |
| medium | 2 | The player's own ships | 14.4 | 12.3 | -2.1 (0.6) |
| medium | 2 | Launches | 1,021 | 984 | -37 (14) |
| medium | 2 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| medium | 2 | Launch bonus on shipyard output | ×1.24* | ×1.91 | |
| medium | 2 | Fleet mix, % | | 91 | |
| medium | 3 | Fleet strength at the arrival | 449 | 444 | -5 (28) |
| medium | 3 | Ships at the arrival | 27.9 | 30.0 | +2.1 (1.3) |
| medium | 3 | Waves won | 3.00 | 3.00 | +0.00 (0.00) |
| medium | 3 | Timelines won | 1.00 | 1.00 | +0.00 (0.00) |
| medium | 3 | Earth's share of the fleet, % | 25.7 | 37.4 | +11.7 (1.6) |
| medium | 3 | The player's own ships | 19.3 | 18.6 | -0.8 (1.1) |
| medium | 3 | Launches | 1,060 | 1,007 | -52 (20) |
| medium | 3 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| medium | 3 | Launch bonus on shipyard output | ×1.24* | ×1.92 | |
| medium | 3 | Fleet mix, % | | 90 | |
| medium | 4 | Fleet strength at the arrival | 172 | 164 | -8 (7) |
| medium | 4 | Ships at the arrival | 11.2 | 10.6 | -0.7 (0.9) |
| medium | 4 | Waves won | 2.00 | 1.83 | -0.17 (0.11) |
| medium | 4 | Timelines won | 0.00 | 0.00 | +0.00 (0.00) |
| medium | 4 | Earth's share of the fleet, % | 7.6 | 11.6 | +4.1 (3.1) |
| medium | 4 | The player's own ships | 10.1 | 9.1 | -1.0 (0.7) |
| medium | 4 | Launches | 650 | 594 | -56 (11) |
| medium | 4 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| medium | 4 | Launch bonus on shipyard output | ×1.23* | ×1.74 | |
| medium | 4 | Fleet mix, % | | 83 | |
| skilled | 2 | Fleet strength at the arrival | 516 | 464 | -52 (27) |
| skilled | 2 | Ships at the arrival | 24.0 | 30.2 | +6.2 (0.8) |
| skilled | 2 | Waves won | 3.00 | 3.00 | +0.00 (0.00) |
| skilled | 2 | Timelines won | 1.00 | 1.00 | +0.00 (0.00) |
| skilled | 2 | Earth's share of the fleet, % | 20.9 | 36.3 | +15.3 (0.9) |
| skilled | 2 | The player's own ships | 15.5 | 18.8 | +3.3 (0.6) |
| skilled | 2 | Launches | 1,175 | 1,081 | -94 (23) |
| skilled | 2 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| skilled | 2 | Launch bonus on shipyard output | ×1.24* | ×1.95 | |
| skilled | 2 | Fleet mix, % | | 98 | |
| skilled | 3 | Fleet strength at the arrival | 677 | 561 | -116 (37) |
| skilled | 3 | Ships at the arrival | 26.9 | 34.8 | +7.9 (1.3) |
| skilled | 3 | Waves won | 3.00 | 3.00 | +0.00 (0.00) |
| skilled | 3 | Timelines won | 1.00 | 1.00 | +0.00 (0.00) |
| skilled | 3 | Earth's share of the fleet, % | 15.8 | 33.8 | +18.0 (1.5) |
| skilled | 3 | The player's own ships | 18.7 | 22.8 | +4.2 (0.7) |
| skilled | 3 | Launches | 1,146 | 1,072 | -74 (25) |
| skilled | 3 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| skilled | 3 | Launch bonus on shipyard output | ×1.24* | ×1.94 | |
| skilled | 3 | Fleet mix, % | | 98 | |
| skilled | 4 | Fleet strength at the arrival | 265 | 221 | -43 (16) |
| skilled | 4 | Ships at the arrival | 10.6 | 15.2 | +4.6 (0.9) |
| skilled | 4 | Waves won | 2.92 | 2.92 | +0.00 (0.12) |
| skilled | 4 | Timelines won | 0.92 | 0.92 | +0.00 (0.12) |
| skilled | 4 | Earth's share of the fleet, % | 1.0 | 11.3 | +10.3 (0.9) |
| skilled | 4 | The player's own ships | 10.2 | 13.2 | +3.0 (0.7) |
| skilled | 4 | Launches | 648 | 613 | -34 (26) |
| skilled | 4 | Intel rank | 0.00 | 0.00 | +0.00 (0.00) |
| skilled | 4 | Launch bonus on shipyard output | ×1.23* | ×1.74 | |
| skilled | 4 | Fleet mix, % | | 94 | |

Seeds 7193-7204, 12 careers a cell. * From the launches, each counted full.

The first Resonator win: casual before, timelines 2 to 4 with 2 careers of 12 never; after, 2 to 4, all
12. Medium and skilled: timeline 2 in every career, both sides. The biggest fleet met a wave with 39 ships.

A side read, not a target: the same careers with last credits at 0.18 points instead of 0.21 (commit
b2b1d95a) differ from the table by at most 4 points of strength in every cell but one (skilled's timeline 3, 6).

## The odds

The 150 waves those careers fought before their first win (timeline 1's endless one aside), each at eight target ratios, 8 battles
each (9,600 fights): 90% won at 1.10 times the wave's strength (wave by wave 1.105, 1.104, 1.075), so
`ratio_for_90` is 1.1 (was 1.14). The even point sits at 1.04, 0.94 and 0.93 of waves 1, 2 and 3's shown strength:
waves 2 and 3 are won more often near even than the summary says, wave 1 less.
