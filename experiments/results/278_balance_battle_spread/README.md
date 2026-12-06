# 278: battle odds follow fleet strength

Revision 97. An arrival wave's win odds now follow the battle summary's strength ratio `r`:
`P = r^k / (1 + r^k)`, `k = ln 9 / ln(ratio_for_90)`, with `ratio_for_90` = 1.25 the one
parameter (`configs/baseline.json`, arrival). A hidden fortune per fight (its own seeded stream,
`arrival_fortune`) divides the swarm's strength, spread just enough on top of the battle's own
(`battle_steepness` 12) that the two together give `k`. Rules: [arrival.md](../../../docs/rules/arrival.md),
*Odds*; the summary's wording: [ui/battle.md](../../../docs/ui/battle.md).

## The win-rate table (fresh seeds 4083-4094)

Every arrival wave the skilled generalist fought in 4 timelines on 12 seeds (116 starts), each
replayed with its fleet scaled to 12 target ratios 0.6-2.0 (ships dropped or repeated in order,
mix and hulls kept), at each of the 3 waves, 8 battle seeds each: 33,408 fights.
`hh-sim odds collect`, then `odds read --waves all`; tables by `odds_table.py` and `narrow.py`.

| bar | ratio | fights | won | win rate | band |
|---|---|---|---|---|---|
| 1.0 | 0.95-1.05 | 3,096 | 1,592 | **51.4%** (SE 0.9) | 40-60% |
| 1.0 | 0.975-1.025 | 1,648 | 803 | 48.7% (SE 1.2) | |
| 1.25 | 1.20-1.30 | 3,848 | 3,393 | **88.2%** (SE 0.5) | 85-95% |
| 1.25 | 1.225-1.275 | 1,872 | 1,675 | 89.5% (SE 0.7) | |

Logistic fit, all fights: r50 **1.000**, k 10.28, r90 **1.239** (asked: 1.0, 9.85, 1.25).
By wave (fit r50 / r90): 1.017 / 1.235, 0.994 / 1.237, 0.991 / 1.242. At 1.225-1.275 wave 1
wins 84.7%, waves 2 and 3 91.3% and 91.4%.

| ratio | fights | won | rate |
|---|---|---|---|
| 0.6-0.7 | 2,184 | 12 | 1% |
| 0.7-0.8 | 2,424 | 128 | 5% |
| 0.8-0.875 | 1,920 | 284 | 15% |
| 0.875-0.95 | 2,256 | 657 | 29% |
| 0.95-1.05 | 3,096 | 1,592 | 51% |
| 1.05-1.125 | 2,256 | 1,557 | 69% |
| 1.125-1.2 | 2,192 | 1,855 | 85% |
| 1.2-1.3 | 3,848 | 3,393 | 88% |
| 1.3-1.4 | 2,912 | 2,789 | 96% |
| 1.4-1.6 | 3,256 | 3,219 | 99% |
| 1.6-2 | 3,112 | 3,105 | 100% |

(Below 0.6: 2,632 fights, none won.)

## Changes, old → new, with evidence

Tuning reads on seeds 1-12 (`starts_a.json`, 48 starts, kept in `out/keep/278_balance_battle_spread/`).

1. **The estimate counted a unit's fire divided among its targets → full fire.** On main the
   summary's ratio 1.0 won 100% of fights; the even point sat at ratio 0.42 (fit r50 0.424,
   r90 0.552; `base_all.csv`, 9,558 fights). Full fire per ability put the waves' even points
   at 0.81, 0.65, 0.59: the waves differ in what the estimate misses (reach, mix).
2. **Each wave a `threat`** (0.78, 0.66, 0.65; `configs/battle.json`): the wave's strength in
   the estimate is its units' times it, so each wave's even point is ratio 1.0. Without any
   fortune the battle then reads r50 0.998, k 12.13, r90 1.196 (`c2_nof.csv`, 15,930 fights):
   right center, too steep (1.25 would win ~95%).
3. **The fortune** (`ratio_for_90` 1.25, `battle_steepness` 12): with it, r50 0.999, k 10.20,
   r90 1.239; 0.95-1.05 → 45.3%, 1.2-1.3 → 91.3% (`c2_f.csv`, 16,992 fights). A first try
   without the deconvolution (the fortune alone at k 9.85) gave k 7.85, r90 1.33, 1.25 → 83%:
   too wide, since the battle's own spread adds to it.
   Other ways tried to steepen the estimate itself (reach, fleet size, intel, per-type worth)
   reached k ~15 at best; the battle's own error stays, so the fortune absorbs it instead.
4. **Wave 3, the mothership: 40 Lancers, 90 Drones → 30, 70.** On seeds 1-8 the ship-focused
   player (`ships=4`) beat it by timeline 4 on 5 of 8 before, 7 of 8 after; before timeline 3
   on 0 of 8 both times. Waves 1 and 2 were left as they are (see the imbalances).
5. **The summary:** the odds, worded "ahead 1.25× — about 90%" (nearest 5%, "under 5%" and
   "over 95%" at the ends), and after a loss the cause plus what to build: the production
   lever (alert level, shipyard output, ship tech) with the most room this timeline. Seen in
   the game by `check.mjs` against `vite preview`: a loss reads "behind 0.41× — under 5%",
   too few ships, "Raise the alert level: the shipyards stood idle"; a win reads
   "ahead 8.98× — over 95%".
6. **Generalist `ships=N`:** from timeline N on it ticks the Industry and Aerospace tracks
   (shipyards and ship tech) instead of its passive picks ([generalist.md](../../../docs/generalist.md)).

## The mothership read (fresh seeds 4083-4094)

Skilled generalist, 4 timelines; `ships=4` = record-pushing in timelines 1-3, ship-focused in 4
(so timelines 1-3 play the same as without it). W won, L lost, - not reached.

| seed | T1 | T2 | T3 | T4 | mothership |
|---|---|---|---|---|---|
| 4083 | L-- | WWL | WWL | WWW | T4 |
| 4084 | L-- | WWL | WWL | WWW | T4 |
| 4085 | L-- | WWL | WWL | WWW | T4 |
| 4086 | L-- | WL- | WWW | WWW | T3 |
| 4087 | L-- | WWL | WWL | WWW | T4 |
| 4088 | L-- | WWL | WWW | WWW | T3 |
| 4089 | L-- | WWL | WWW | WWW | T3 |
| 4090 | L-- | WWL | WL- | WWW | T4 |
| 4091 | WL- | WWW | WWW | WL- | T2 |
| 4092 | L-- | WWL | WWL | WWW | T4 |
| 4093 | L-- | WWW | WWL | WL- | T2 |
| 4094 | L-- | WWW | WWW | WL- | T2 |

Calibration (6 of 8 or more by timeline 4; 2 of 8 or fewer before timeline 3): on 4083-4090,
**8 of 8** by timeline 4 and **0 of 8** before timeline 3; on all 12, 12 of 12 and 3 of 12
(25%, the calibration's 2 of 8 exactly). Without ship focus the mothership falls by timeline 4
on 7 of 12: in timeline 4 alone, ship focus raises its median ratio from 0.69 to 1.18 and its
wins from 3 of 9 to 9 of 9.

The ratios waves are fought at, without ship focus (`played.py`, all 12 seeds):

| timeline | wave 1 | wave 2 | wave 3 |
|---|---|---|---|
| T1 | 0.67, won 1 of 12 | 0.17, 0 of 1 | - |
| T2 | 2.46, 12 of 12 | 1.46, 11 of 12 | 0.80, 3 of 11 |
| T3 | 2.37, 12 of 12 | 1.46, 11 of 12 | 0.86, 5 of 11 |
| T4 | 2.27, 12 of 12 | 1.37, 9 of 12 | 0.69, 3 of 9 |

(median ratio, then wins.)

## Imbalances still seen

- **Waves 1 and 2 are easy from timeline 2:** wave 1 fought at a median 2.3-2.5× (all won),
  wave 2 at ~1.4× (most won). The design intent (248, 255, 273) has the arrival waves contested
  for longer; leaving them was a choice to keep pacing out of this item. Raising their threat
  or units would move the mothership read too.
- **After a mothership win the next timeline's arrival comes early** (day 24,333, not 36,500)
  with about half the fleet, and wave 2 then falls (seeds 4091, 4093, 4094 in timeline 4). A
  later act's clock, not 278's odds.
- **The estimate's residual error by type:** Pickets and Tenders are valued above what they do
  in the fight, Rangers, Dreadnoughts and Arks below; small fleets do better than estimated.
  The fortune's spread covers this on average; a fleet of one type can sit off the curve.
- **Wave 1 is a little flatter at 1.25** (84.7% at 1.225-1.275, waves 2-3 ~91%).

## Files

`odds_table.py` (bins and the fit), `narrow.py` (the bars' narrow bins), `mothership.py`
(per seed and timeline), `played.py` (the ratios fought at), `check.mjs` (the browser check).
`hh-sim odds collect|read` (`crates/hh-sim/src/odds.rs`) makes their inputs; the recipe and
its cost: [experiments.md](../../../docs/experiments.md), *Battle odds*.
