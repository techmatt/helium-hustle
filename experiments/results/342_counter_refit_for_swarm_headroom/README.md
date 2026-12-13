# 342: counter re-fit for `swarm_scale` headroom

Goal: 238's mix bar (the best mix beats all three waves on half the seeds for at least 10% fewer
points than the best single type, rank 5) with headroom, then the hands-free set's median first
mothership fall at about t4, none in t2. Revision 128 → 129.

## What shipped

- **Ranger counters** Drone 1.1 → 1.05, Lancer 0.7 → **0.5**, mothership 1.4 kept, fast 1.5 → 1.6.
  No other row moved.
- **Worths and costs refit** (319's random-mix fit, 2800 starts, seed 342; costs ∝ worth, 337's
  `refit.py`): Picket 0.56, Cutter 1.28, Hornet 0.92, Tender 0.86, **Ranger 0.73 (0.88; cost
  18,400 → 15,250)**, Carrier 1.42, Dreadnought 1.43, Ark 1.21; each cost is main's × the stored
  worth's ratio, rounded to 50 (the diff review: `refit.py` scaled by the unrounded fit, up to
  0.85% off between types; fixed there too, before the fresh reads).
- **Threats** 0.71 / 0.70 / 0.71 → 0.75 / 0.71 / 0.73, `ratio_for_90` 1.13 → 1.14 (278's played
  re-fit). `strength_scale` 0.0937 → 0.0875, display only, so wave 1 still shows about 100
  before `swarm_scale` (281).
- **`swarm_scale` 3.3 → 3.25.**

## Counter passes (238's bar, battle seeds 5027-5042, `cycle.py`)

Each pass: table → worth fit → costs → calib singles and mixes at two scales. ~1.5 min on 6
threads, ~3 min on 3 with the box busy. All tables: [tables.json](tables.json).

| table | Ranger row (D / L / M / fast); other changes | margin at 3.4 | at 3.6 |
|---|---|---|---|
| main (refit only) | 1.1 / 0.7 / 1.4 / 1.5 | +9.2% | +7.7% |
| A | 1.0 / 0.55 / 1.4 / 1.5 | +11.0% | +14.5% |
| B | A, capitals' Lancer +0.1-0.15, small ships' Drone +0.1 | +10.2% | +14.3% |
| C | 1.15 / 0.6 / 1.25 / 1.6 | +12.8% | +13.1% |
| D | C, Carrier Drone 1.0 | +12.7% | +13.0% |
| E | 1.0 / 0.55 / 1.1 / 1.6 | +12.2% | +16.7% |
| F | D, Ranger Lancer 0.5 | +13.5% | +12.6% |
| G / H (at 3.5 / 3.7) | 1.1 / 0.5 / 1.2 / 1.6; 1.05 / 0.5 / 1.15 / 1.6 | G +13.9 / +15.9, H +15.9 / +16.6 | |
| H2 | H, Carrier Drone back to 0.85 | +14.7% | +14.4% |
| **I (shipped)** | **1.05 / 0.5 / 1.4 / 1.6** | **+12.7%** | **+12.1%** |
| J | 1.05 / 0.5 / 1.3 / 1.6 | +12.8% | +11.8% |

The bar is the lone Ranger against Ranger + Carrier (the escort pair, × 2) at every scale; the
next single (Tender) is 15-25% dearer. The Lancer weakness is what moves it: the lone Ranger
fleet meets a role it is bad on, while the Carrier in the mix covers Lancers. The Drone counter
moves almost nothing at rank 5 (a Ranger two-shots a rank-5 Drone anywhere from 0.55 to 1.09 at
3.4), and capitals' and small ships' rows moved worths, not the margin. The bar moves 2-3 points
between near-identical tables on 16 seeds (C vs D).

The fit's Ranger worth is 0.75 on main's own table on two independent start sets (seeds 342 and
343), so 337's 0.88 is stale under today's rules (339's repair cut came after it), not moved by
the new row.

**Threats** (`thr_*` rows: 843 starts from 340's kept skilled reads × 8 ratios × 8 battles, 54k
fights): corrections 1.053 / 1.017 / 1.033 on H2, then 0.997 / 1.003 / 1.006 with the new threats
on I; shown odds against won within 2.6 points over all waves, each wave within 5.7 / 5.7 / 7.2
(337: within 1, wave 3 7.8).

## `swarm_scale` search (hands-free, spent seeds 5171-5194, paired against main's 3.3)

Main's side: 339's kept read of the same rules (`fr3_b_hf`); a threats-only arm on today's tree
reproduced its falls exactly.

| arm | first fall median (mean) | in t2 | never | paired (SE) | ships at the fall | yards |
|---|---|---|---|---|---|---|
| main, 3.3 | t3 (3.58) | 0 | 0 | | 22 | 86.4% |
| refit worths only, 3.3 | t4 (4.88) | 0 | 0 | +1.29 (0.46) | 16.5 | 81.8% |
| Ranger row only, 3.3 | t3 (3.58) | 0 | 0 | +0.00 | 22 | 86.4% |
| threats only, 3.3 | t3 (3.58) | 0 | 0 | +0.00 | 22 | 86.4% |
| H2, 3.3 / 3.5 | t5.5 (5.67) / t7.5 (6.62) | 0 / 0 | 3 / 10 | +2.08 / +3.04 | 21 / 15.5 | 85.7 / 79.3% |
| I, 3.0 | t3 (3.54) | 2 | 0 | −0.04 (0.34) | 22 | 86.4% |
| I, 3.1 | t4 (4.25) | 1 | 0 | +0.67 (0.39) | 21.5 | 86.0% |
| I, 3.2 | t4 (4.21) | 1 | 1 | +0.62 (0.37) | 21 | 85.7% |
| **I, 3.25 (shipped)** | **t4 (4.75)** | 1 | 2 | +1.17 (0.48) | **21** | **85.7%** |
| I, 3.3 | t5 (5.29) | 0 | 2 | +1.71 (0.46) | 21 | 85.4% |
| I, 3.4 | t6 (5.75) | 0 | 2 | +2.17 (0.48) | 21 | 85.0% |
| keep worths (row only), 3.4 / 3.5 | t4 (4.67) / t5 (5.71) | 0 / 0 | 1 / 7 | +1.08 / +2.12 | 18 / 16 | 83.3 / 81.2% |

The one career in t2 is seed 5177 (14 ships) at every scale from 3.0 to 3.25; it falls at t6 at
3.4. The refit costs, not the counters, move play: a cheaper Ranger is drawn more often (the draw
weights 1 / cost) and played fleets get weaker per point, so t4 comes at a lower scale.

238's bar on the arms (5027-5042): I +14.8% at 3.2, **+14.6% at 3.3**, +12.7% at 3.4 (so 3.25 and
3.35 both clear 10% with ~2-4 points to spare). Keeping the shipped worths fails it: +3.3% at
3.4, +7.2% at 3.5 (a lone Tender the best single, Ranger + Carrier dear at the old Ranger cost).

## Fresh reads (seeds 5243-5266 and 5267-5290; the branch at 2415e1b, main at 18db68f)

Matt (#12874): the pick confirmed on 48 fresh seeds, so both reads are pooled below. Ships at the
fall: Earth's fleet as the fall's wave 1 began; never-fell careers count as timeline 9 in the
paired difference (negative: sooner).

| read | player | fell | first fall median (mean) | in t2 | paired (SE) | ships at the fall | yards |
|---|---|---|---|---|---|---|---|
| 1 | hands-free, main | 23/24 | t4 (4.54) | 0 | | 23 | 87.0% |
| 1 | **hands-free, 342** | 22/24 | **t4 (4.50)** | **0** | −0.04 (0.54) | **14.5** | 79.3% |
| 2 | hands-free, main | 24/24 | t4 (4.29) | 0 | | 24 | 87.5% |
| 2 | **hands-free, 342** | 21/24 | t5 (4.88) | **0** | +0.58 (0.52) | 23 | 83.3% |
| 48 | hands-free, main | 47/48 | t4 (4.42) | 0 | | 24 | 87.5% |
| 48 | **hands-free, 342** | 43/48 | **t4 (4.69)** | **0** | **+0.27 (0.37)** | **16** | **81.2%** |
| 1 | skilled, main / 342 | 9 / 10 of 24 | t9 (7.71) / t9 (6.88) | 1 / 1 | −0.83 (0.70) | 13 / 10.5 | 88.9 / 90.2% |
| 2 | skilled, main / 342 | 6 / 5 of 24 | t9 (7.83) / t9 (7.92) | 1 / 2 | +0.08 (0.64) | 10.5 / 19 | 90.5 / 89.5% |
| 48 | skilled, main / 342 | 15 / 15 of 48 | t9 (7.77) / t9 (7.40) | 2 / 3 | −0.38 (0.48) | 11 / 11 | 90.0 / 90.0% |

Main itself sat at a t4 median on these seeds (its tuning-seed median was t3), so the branch's
+0.27 against it is inside one SE. The hands-free fall sits at t4 on both (the bar), and 342's
fleet is a third smaller at the fall (16 against 24). Skilled falls the mothership in t2 in a
few careers on both sides (2 of 48 on main, 3 on 342): the ruling's "none in t2" is for the
strongest player, met by the hands-free set; skilled's are reported, not chased.

238's bar on the shipped config (`final/` arms, calib at rank 5, 16 seeds):

| battle seeds | at 3.25 (shipped) | at 3.35 |
|---|---|---|
| 5027-5042 (tuning) | +14.9% | +14.9% |
| **5243-5258 (fresh)** | **+13.1%** | **+16.1%** |

The best single is the lone Ranger, the best mix Ranger + Carrier, everywhere.

## Files

- `cycle.py BASE TABLE TAG --scales S1,S2`: one counter table end to end (worth fit, costs, bar
  at each scale). `cycles.sh`: several in a row. `tables.json`: every table tried.
- `bar.py CONFIG...`: 238's bar on configs as they stand. `arms.py`: a candidate's
  `--battle-config` arms per scale with threat corrections.
- `farm_arms.sh FIRST N TAG ARM...`: hands-free farms per arm; `fresh.sh FIRST TAG [--at C]`: one
  side of a fresh read (hands-free and skilled).
- `farm/`: the arms farmed (`I/` the shipped table, `keep/` the shipped worths with the new row,
  `diag/` one change each at 3.3, `s*.json` H2).
- Summaries: 339's `summ.py`, 337's `falls.py`.
