# 319: the arrival battle overhaul

Matt (Dec 9): clear progression. Timeline 1's wave 1 should be impossible, or nearly so. A
player's progress should match how well they play. The battle should look good, and fleet
strength should predict the outcome while fleets stay diverse. Rules revision 116.

## What changed

- **Movement.** Ships form a battle line. Each ship advancing on its nearest enemy heads for
  a station `field.hold` (0.85) of its reach short of the enemy, on the line from Earth. Its
  formation slot sets it `field.line` (0.6) across that line, so the fleet comes on abreast,
  short-reach ships in front. Within `field.break_off` (1.6) reaches a ship leaves the line
  and closes at its own speed. Drones circle their target (`orbit` 0.3 turns a second).
  - The fleet still advances at its slowest ship's pace. Pass 3 measured the median ship's
    pace instead: the fleet came in piecemeal, needed about 25% more strength to win, and
    its odds curve flattened (k 11.3 → 8.7). It was reverted.
- **Worth.** A ship type's strength estimate is √(hull × fire) × its `worth`. Worth was fitted
  by logistic regression on 25k fights of random mixes (`gen_mixes.py`, `fit.py`), averaging
  the all-fights and mixed-only fits. The values: Picket 0.52, Cutter 1.29, Hornet 1.55,
  Tender 0.77, Ranger 1.17, Carrier 0.77, Dreadnought 1.54, Ark 0.91. AEGIS is 1, not fitted.
- **Costs follow strength.** Every drawn type costs about 552 points per strength unit, but
  the start's pair (Picket, Cutter) costs × 1.15.
- **Waves.**
  - Wave 2 went from a Scout, 20 Lancers and 60 Drones to a Scout, 12 Lancers and 35 Drones.
  - Wave 3 went from 30 Lancers and 70 Drones to 20 and 50 (pass 2 cut it to 18 and 45;
    pass 4 added 9%).
  - Winning a wave leaves √(E² − W²) of the fleet's strength (the square law). With 317's
    waves, wave 2 halved the fleet and the mothership never fell.
  - Threats 0.70 / 0.62 / 0.65, `ratio_for_90` 1.17, `strength_scale` 0.0937 (wave 1 at 100).
- **The generalist's ships.** It ranks open classes by strength per whole price. Among the
  classes within 4/5 of the best, it builds the one it has completed least. Before, it built
  the cheapest class, which made its fleets 75% Pickets.
- **The look (web).** Engine trails, additive beams and hit flashes, eased headings, enemies
  warping in, a fireball, shockwave and debris on each death, a shake when a big ship dies,
  and nebulae (`web/src/ui/battleDraw.ts`). Matt's 213 ruling keeps the frame fixed.

## Passes (cost in wall time)

| Pass | Change | Cost | Read |
|---|---|---|---|
| 1 | movement, worth fit, costs, threats | ~9 min | Wave-2 odds matched, but the mothership never fell: wave 2's attrition halved the fleet. |
| 2 | waves 2-3 resized; worth, costs and threats refit; generalist ships by value | ~8 min | Tuning seeds 4499-4522: first wave-1 win in timeline 2 on 22 seeds and timeline 3 on 2; mothership mean 4.0. |
| 3 | median pace tried and reverted; odds refit, ratio_for_90 1.17; wave 2 at 8 entries tried (no steadier) | ~45 min | Same battles as pass 2 (the changes were display-only). |
| fresh 1 | seeds 4523-4594 | ~12 min | Mothership mean 3.77, 5 of 48 in timeline 2: voided by pass 4. |
| 4 | wave 3 +9%; threats refit on the tuning seeds' starts | ~25 min | Paired on 4499-4522: mothership mean 4.04 → 4.38. |
| final | seeds 4595-4738; the expert planner's overflow fixed | ~55 min | The bars below. |

## Final bars (fresh seeds)

Scored by `bars.py`, on pass 4.

- **Generalist**, 96 seeds. 4595-4642 ran on the pre-refit threats, which move no battle;
  4667-4714 ran on the shipped ones, which Earth's Armada reads.
- **Expert**, 4715-4738, on the shipped build. Its earlier run on these seeds panicked in
  the planner on 6 of 24 seeds; the overflow was fixed before the re-run.

| Bar | Measure | Result |
|---|---|---|
| Timeline 1 | Generalist careers that win wave 1 in timeline 1 | 0/96 |
| First wave-1 win | Generalist careers whose first wave-1 win comes in timeline 2 or 3 | 96/96 (93 in timeline 2, 3 in timeline 3) |
| Mothership | Generalist careers whose mothership first falls in timelines 3-6 | 75/96 = 78% (SE 4.2). By timeline: 2: 12, 3: 31, 4: 28, 5: 12, 6: 4, 7: 6, 8: 2, never: 1. Mean 3.91 (SE 0.15), median 4. |
| Skill shows | Expert against generalist | Expert: wave 1 won on 2/24 seeds in 8 timelines (in timelines 2 and 3), the mothership never; fleet strength flat at 113-117 from timeline 2, against the generalist's 217-264 in timelines 2-4. Shown odds rise with ships or ship tech: a test. |
| Predicts | Shown odds against the measured win rate, all waves | Worst gap 3.1 points (48k fights on fresh starts). By wave: 4.4 / 11.4 / 6.5. |
| Diverse | Mixes viable at equal strength | 4 mixes within 8% of the best B50; the best single type does not beat them. |

The two halves of the generalist read differ by noise. 4595-4642 had 4 first mothership
kills in timeline 2 and 5 after timeline 6; 4667-4714 had 8 and 4.

Baseline, 317's kept reads (seeds 4499-4522, generalist and expert): the generalist won
wave 1 in timeline 2 on 24 of 24 seeds and never killed the mothership. The expert won
wave 1 on 5 of 24 seeds (timelines 2-7) and never killed the mothership. Its fleet plateaued
near 28 ships, 75% Pickets.

**Generalist fleet by timeline** (the final read; ships at wave 1, as shares): in timeline 1,
Picket 65%, Cutter 27%, Tender 8%. From timeline 2, Picket 41-49%, Cutter 24-34%,
Tender 15-27%, Carrier 1-7%, Hornet 1-2%. The other three types need Earth Tech ship rows
that the generalist seldom reaches.

## Odds (the battle summary's shown odds against the measured win rate)

The read: 600 fresh starts (every wave each career fought up to its first win, generalist
and expert, seeds 4595-4666), each scaled to 10 ratios × 8 battle seeds, 48k fights. Threats
were refit on the starts of the spent tuning seeds 4499-4522, not on these.

| Measure | Worst gap (points) |
|---|---|
| All waves together | 3.1 |
| Wave 1 | 4.4 |
| Wave 2 | 11.4 (wins more than shown below ratio 1; its curve is shallower than the logistic) |
| Wave 3 | 6.5 |

The full tables are in [odds_final.md](odds_final.md).

A test checks that within a timeline more ships or more ship tech raise the shown odds:
`tests::arrival::more_ships_or_ship_tech_raise_the_shown_odds` adds one ship of each type, or
+10% combat strength, to an even fight.

## Diversity (`scripts/shipcal/calib.py`, rank 2, 16 seeds, waves 1-3, no production between)

B50 is the budget, in points, at which half the seeds beat all three waves. Costs follow
estimated strength, so an equal budget is roughly equal strength.

| Fleet | B50 |
|---|---|
| balanced (all eight, equal budgets) | ≤147k (its smallest buyable fleet) |
| production's mix (2:2:2:2:1:1:1:1 by count) | 153k |
| escort (Cutter, Tender, Carrier) | 158k |
| artillery (Ranger, Hornet, Tender) | 159k |
| the generalist's played mix (8:5:5:1 Picket, Cutter, Tender, Carrier) | 177k |
| capital (Carrier, Dreadnought, Ark) | 195k |
| brawler (Picket, Cutter, Hornet: the start's pair dear) | 231k |
| best single type: Tender | 157k (46 ships, over the 40-ship budget) |
| other singles | Dreadnought 186k, Ranger 199k, Ark 234k, Carrier 249k, Picket 257k, Hornet 264k, Cutter 282k |

Four mixes are within 8% of the best. No single type beats the mixes.

## Scripts

All take the files named on their command lines.

- `bars.py` scores the progression bars from `hh-sim timelines --json` output.
- `prog.py` and `fleetmix.py` give per-timeline progress and fleet shares.
- `to_starts.py` turns the battles in a timelines output into `hh-sim odds read` starts.
- `odds_table.py` tables measured against shown odds; `--scale` previews new threats.
- `fit_played.py` fits per-wave threat corrections and k from an odds read.
- `gen_mixes.py` and `fit.py` make the random-mix starts and fit worth.
- `ratios.py` gives per-wave ratio bins for a timelines output.
- `shots.mjs` takes screenshots against `vite preview`: the cheat mock, and an in-game
  arrival.
