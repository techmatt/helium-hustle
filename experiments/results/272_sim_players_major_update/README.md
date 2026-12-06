# 272: sim players, major update: reads

Every read is `hh-sim timelines --timelines 3 --seed S --player P [--ideology A] --json`,
main (b3fe2e0) against this item's build. The skilled player and Autoplay are one row:
Autoplay's default (`skilled`, ideology `none`) goes through the same `live::spec`, which
gives `generalist:commit=1,acts=9`, and the generalist ignores `acts`. Medium, skilled
Humanist and skilled Rationalist are readouts.

**Measures, in order** (the staging default): first timeline won within 3, then arrival waves
won (all three timelines summed), then ships left, then timeline 2's credits. Ties count as
not worse. No player wins a timeline either side: the third wave (the mothership) is never won.

Scripts: `read.py` runs a binary over seeds and players, `cmp.py BEFORE AFTER [--md]` builds
the tables, `buys.py` counts purchases in a `trace --economy` (all read from
`out/272_sim_players_major_update/reads/`; kept copies in `out/keep/272_sim_players_major_update/`).

## The bar: fresh seeds 4067-4074 (skilled = Autoplay)

| Seed | waves won before | after | t1 credits before | after | t2 credits before | after | AC year before | after |
|---|---|---|---|---|---|---|---|---|
| 4067 | 0 | 3 | 129,360 | 239,429 | 528,547 | 874,299 | 2175 | 2158 |
| 4068 | 1 | 4 | 131,451 | 198,518 | 509,413 | 841,256 | 2175 | 2158 |
| 4069 | 1 | 4 | 120,134 | 255,176 | 516,850 | 949,151 | 2184 | 2157 |
| 4070 | 1 | 2 | 122,626 | 248,277 | 525,704 | 860,751 | 2176 | 2157 |
| 4071 | 0 | 2 | 127,552 | 255,784 | 529,188 | 853,418 | 2176 | 2157 |
| 4072 | 1 | 3 | 122,936 | 244,915 | 483,881 | 882,190 | 2184 | 2157 |
| 4073 | 0 | 3 | 117,314 | 247,519 | 495,613 | 875,562 | 2184 | 2157 |
| 4074 | 1 | 4 | 118,598 | 251,296 | 538,039 | 819,412 | 2185 | 2157 |

Better on 8 of 8, worse on none: waves won 5 → 25, mean t2 credits 515,904 → 869,504 (+68%).
Timeline 2's fleet strength is 1639-1892 after, against 1039-1388 before.

| Player (fresh 4067-4074) | better / worse | waves won (t2, t3) before → after | mean t2 credits |
|---|---|---|---|
| skilled = Autoplay | 8 / 0 | 2, 3 → 13, 12 | 515,904 → 869,504 (+68%) |
| medium | 8 / 0 | 3, 1 → 13, 14 | 411,037 → 817,746 (+98%) |
| skilled Humanist | 8 / 0 | 3, 3 → 6, 6 | 530,526 → 1,533,081 (+188%) |
| skilled Rationalist | 7 / 1 | 2, 2 → 4, 3 | 418,286 → 812,627 (+94%) |

The Rationalist's worse seed is 4070: timeline 3's first wave, 17 ships against 17, won
before and lost after, with Fringe at row 4 after against row 2 before (less intel for the
swarm) and Earth production higher. A wave near a coin flip; no rule of the player's moved
it. All tables, every column: [fresh_tables.md](fresh_tables.md).

## What moved it (tuning seeds 1-8, skilled, against main's 440,107 mean t2 credits)

| Build | What changed | better / worse | t2 credits |
|---|---|---|---|
| a1 | content taught (driver, batteries, vault, buy-or-make, Earth Tech ticks) | worse | AC never |
| c6 | the quest building's research as the focus (a1's Mass Driver had crowded out the lab) | 6 / 2 | +28% |
| c7 | Act 2 with a free quest ranks `ACT2_RANK` on the committed axis | 8 / 0 | +71% |
| d1 | the Proving Grounds Charter first (`charter` on by default) | 8 / 0 | +78% |
| d4 | funnel all to Earth when no research waits, idle credits buy science for it | 8 / 0 | +96% |
| g1 | research only with its prerequisite done this run; its other costs bought | 8 / 0 | +106% |

a1 was catastrophic: the Mass Driver's ~14-day payback won every "bit of everything" pick,
no Research Lab was bought, the Charter never came, quest 2.1 stalled and Artificial
Cognition never opened. Rank 3 and rank 8 read about like 5; rank 12 worse. A funnel at 100%
from the start starved research (c3: t2 credits fell to 26k). g1's find: Grid Recalibration
shows once any run bought Overclock Protocols, but needs it in this run; the generalist
waited on it for good, and that wait held the Earth Tech funnel shut (the Humanist sent
14.8k a timeline; after, 123k). The Act 1 `hh-sim generalist` readout is unchanged.

## Purchases, one career (final build, `trace --economy`, seed 4067, skilled)

Per timeline (Act 1 + timeline 1, then 2, 3, 4): Lava-Tube Vault 1, 10, 15, 6; Mass Driver
2, 12, 11, 6; Battery 2, 0, 0, 0; Fusion Plant, Meditation Garden and Fuel Cell 0.
