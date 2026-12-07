# 281: no hidden fortune; 278-280 fixes

Revision 98. The arrival battle draws no fortune any more (Matt, Dec 6: nothing wins by
hidden luck): `arrival::fortune`, `math::fortune`, `BattleStart.fortune` and
`battle_steepness` are gone, and the swarm fights at its intel strength. `ratio_for_90`
(`configs/baseline.json`, arrival) is now what the battle measures on its own: **1.21**
(was 1.25 with the fortune). The per-wave `threat` is unchanged, so the even point stays
at 1.0. The odds are display only: no rule reads `ratio_for_90`.

## Small strength numbers (amendment 9196, message 9200)

One scale on every strength estimate, `waves.strength_scale` 0.08415 (`configs/battle.json`,
applied in `battle::unit_strength`). At intel rank 0 the waves read **100, 169 and 256**
(were 1,188, 2,011 and 3,045; their relative strength unchanged). The estimates are now
unrounded in the engine (a whole at ~100 would move a ratio by up to 1%); the UI shows them
whole. Ratios, odds and outcomes don't move: the tuning read below, rerun on the rescaled
build, gives the same fit (r50 1.001, r90 1.198). The Timeline chart's fleet line now plots
this estimate, labeled "Fleet strength" (Matt's answer, message 9200; the chronicle samples
`scouts::fleet_strength` yearly), replacing the warship-cost sum and its "Fleet cost" relabel.

## Setting `ratio_for_90` (tuning starts: 278's seeds 1-12, kept)

278's kept `starts_a.json` (118 arrival-wave starts, its tuning seeds; `fortune` stripped
by `strip.py`), each scaled to 12 target ratios at all 3 waves, 8 battle seeds:
33,984 fights. Logistic fit r50 1.001, k 12.24, **r90 1.198**; the local rate at 1.2
(±0.025) 87.9%, at 1.22 90.9%, so 90% locally at ~1.215. Set between the two: **1.21**
(both estimators within 0.01). 278's no-fortune read on the same starts gave r90 1.196.

## The win-rate table (fresh seeds 4107-4118, the final read)

Skilled generalist with `ships=4`, 4 timelines, 12 seeds: 115 starts, x 12 ratios x 3
waves x 8 battle seeds = 33,120 fights (`hh-sim odds collect`, then `odds read --waves
all`; `odds_table.py`, `at_ratio.py`), on the final build (after the diff review's fixes
and the rescale). "Summary says" is `win_odds` at 1.21 at the bin's middle.

| ratio | fights | won | measured | summary says |
|---|---|---|---|---|
| 0.6-0.7 | 2,400 | 9 | 0.4% | 1% |
| 0.7-0.8 | 2,480 | 128 | 5% | 4% |
| 0.8-0.875 | 1,952 | 283 | 15% | 11% |
| 0.875-0.95 | 2,152 | 673 | 31% | 26% |
| 0.95-1.05 | 2,984 | 1,469 | **49%** (SE 0.9) | 50% |
| 1.05-1.125 | 2,176 | 1,589 | 73% | 72% |
| 1.125-1.2 | 2,128 | 1,787 | 84% | 85% |
| 1.2-1.3 | 3,952 | 3,679 | 93% | 93% |
| 1.3-1.4 | 2,848 | 2,763 | 97% | 97% |
| 1.4-1.6 | 3,312 | 3,294 | 99.5% | 99% |
| 1.6-2 | 2,944 | 2,942 | 99.9% | 100% |

(Below 0.6: 2,464 fights, none won; 2 and above: 1,328, all won.)

**At the set value (bar: 85-95%):** ratio 1.185-1.235, **89.0%** (1,723 of 1,936, SE 0.7);
by wave 87.0%, 92.1%, 87.5%. Wider, 1.16-1.26: 90.0%. At 1.0 (0.975-1.025): 49.6% (SE 1.2),
by wave 35.9%, 44.2%, 63.4%. Fit, all fights: r50 0.992, k 11.08, **r90 1.209**; by wave
(r50 / r90) 1.016 / 1.243, 1.002 / 1.187, 0.960 / 1.195.

The earlier fresh read (4095-4106, before the review's fixes and the rescale; neither moves
a fight) agreed: 88.2% at 1.185-1.235, 49.3% at 1.0, fit r90 1.199.

Without the fortune the curve is steeper than 278's (k ~11-12 against 278's ~10): between
0.8 and 0.95 the measured rates run a few points over the summary's (up to 5); from 1.05 up
they agree within 1. By wave the even point drifts (wave 1 hardest at the even estimate,
wave 3 easiest), as in 278; the summary shows one curve for all three.

## The mothership read (seeds 4083-4094, 278's 12)

Skilled generalist, `ships=4` (record-pushing in timelines 1-3, ship-focused in 4). W won,
L lost, - not reached.

| seed | T1 | T2 | T3 | T4 | mothership | 278 |
|---|---|---|---|---|---|---|
| 4083 | L-- | WWL | WWL | WWW | T4 | T4 |
| 4084 | L-- | WWL | WWL | WWW | T4 | T4 |
| 4085 | L-- | WWL | WWL | WWW | T4 | T4 |
| 4086 | L-- | WL- | WWW | WWW | T3 | T3 |
| 4087 | L-- | WWL | WWL | WWW | T4 | T4 |
| 4088 | L-- | WWW | WWW | WL- | T2 | T3 |
| 4089 | L-- | WWW | WWW | WL- | T2 | T3 |
| 4090 | L-- | WWL | WL- | WWW | T4 | T4 |
| 4091 | L-- | WWL | WWW | WWW | T3 | T2 |
| 4092 | L-- | WWL | WWL | WWW | T4 | T4 |
| 4093 | L-- | WWW | WWL | WL- | T2 | T2 |
| 4094 | L-- | WWW | WWL | WL- | T2 | T2 |

By timeline 4: **12 of 12** (278: 12 of 12). Before timeline 3: **4 of 12** (278: 3 of 12);
on 4083-4090 (the calibration's 8) 8 of 8 by timeline 4 and 2 of 8 before timeline 3, the
calibration's edge (2 of 8 or fewer). Waves were not retuned (Matt plays before pacing
changes). Rerun on the final build: the same table, seed for seed. On the fresh seeds
4107-4118: 10 of 12 by timeline 4 (4111 and 4112 not by then), 3 of 12 before timeline 3.

Ratios fought at (median, range, wins; `played.py` on `odds read --targets 0`):

| timeline | wave 1 | wave 2 | wave 3 |
|---|---|---|---|
| T1 | 0.67 (0.43-0.90), 0 of 12 | - | - |
| T2 | 2.41, 12 of 12 | 1.41, 11 of 12 | 0.74 (0.58-1.14), 4 of 11 |
| T3 | 2.42, 12 of 12 | 1.46, 11 of 12 | 0.80 (0.51-1.06), 4 of 11 |
| T4 | 3.05, 12 of 12 | 1.75, 8 of 12 | 1.22 (1.08-1.36), 8 of 8 |

The four timeline-2 motherships (4088, 4089, 4093, 4094) came at ratios 0.81-1.14, the top
of that timeline's spread, where the battle alone wins about 16-85% (the table above); the
seven losses were at 0.58-0.97. All 278's imbalances stand (waves 1-2 easy from timeline 2, the post-win timeline's
early arrival: timeline 4's wave-2 losses).

## Files

`at_ratio.py` (narrow bins at chosen ratios, by wave). 278's `odds_table.py`, `narrow.py`,
`mothership.py` and `played.py` read the same `hh-sim odds` output (its CSV has no
`fortune` column now). Recipe and cost: [experiments-costs.md](../../../docs/experiments-costs.md),
*Battle odds*.
