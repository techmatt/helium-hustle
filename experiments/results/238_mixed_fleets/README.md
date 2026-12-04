# 238: mixed fleets: counters and signature pairs

Rules revision 76 → 77. Matt's rulings (2026-12-04, design doc Storyline tab, Act 2 build
table row C): mixed fleets beat single types through counters and signature pairs; cost
still tracks usefulness, the starter pair noticeably worse; scout fights use the same rules.
Ruling text: [docs/rulings/battle.md](../../../docs/rulings/battle.md), *Mixed fleets*.

## The model

- **Counters** (`counters.table`, placeholder): ship × enemy damage multiplier, 1.6 on the
  groups a type counters and 0.6 on the rest; every attack takes the enemy types it counters
  most first, then its kind's own order (`battle::pick`). Without the target preference a
  mix gains nothing: each ship fires at whatever is nearest and its mean multiplier is a
  single type's.
- **Pairs** (`pairs`, placeholder): `carrier_escorts` (small ships within 250 of a Carrier
  fire × 1.6: the Carrier's craft, as a fire boost, not units), `ranger_spots_hornets`
  (Hornets within 400 of a Ranger × 2), `tender_mends_big` (a Tender's repair of big ships
  within 150 × 3). Each pair counts once however many partners are near.
- **Scout fights** (`battle::coarse_hit`, `scouts::site_hit`): the counter on the scout's
  type and the damage pairs of the types at the site. The start's pair is 0.6 on Scouts, so
  `fight_seconds_per_day` 0.0045 → 0.0075 (× 1/0.6) keeps 225's test (the first scout
  escapes, a later one falls in 3-7 years) green.

Roles, shipped (Matt's answer, message 7719: four roles, the fast one on light types):
Picket, Tender, Carrier, Ark: swarm (Drone); Cutter: line (Lancer); Hornet: line and fast
(Scout, Surveyor); Dreadnought: line and heavy (mothership); Ranger: heavy and fast. The
trials below up to `split` grouped Scout and Surveyor with the mothership as "heavy"
(Hornet and Dreadnought line and heavy, Ranger heavy).

## Trials (tuning seeds 1-16, rank 5; costs refit per trial by 233's rule)

| Trial | Table | Pairs | Drawn mix B50 | Best single | Margin |
|---|---|---|---|---|---|
| neutral | 1 / 1 | 1 | (236's figures reproduced) | | |
| t16 | 1.6 / 0.6 | 1.3, 1.4, 2 | 328k | Ranger 354k | 7% |
| t16P (first shipped) | 1.6 / 0.6 | 1.6, 2, 3 | 269k (262k at 2200's multipliers) | Ranger 354k | **24-26%** |
| t16b | 1.6 / 0.6, Hornet heavy only, Dreadnought line only | 1.6, 2, 3 | 325k (304k) | Ranger 354k | 8-14% |
| split | four roles; Cutter line+fast, Hornet fast+heavy | 1.6, 2, 3 | 324k (307k) | Ranger 359k | 10-14% |
| **split2 (shipped)** | four roles; Hornet line+fast, Ranger heavy+fast | 1.6, 2, 3 | 267k (264k) | Ranger 354k | **24-25%** |
| t20, t25p | 2 / 0.5, 2.5 / 0.4 | | Picket and Tender can't beat wave 3 with 400 ships; not fitted | | |
| r18 | 1.8 / 0.6, one group each | 1.6, 2, 3 | Picket short of wave 3 at 400 | | |

Pairs move nothing in a single-type fleet, so t16 and t16P share singles and costs.
A 900-ship grid for the strong tables cost about 6× the read (the battle is quadratic in
units) and was stopped.

**Leave-one-out** (shipped, tuning seeds, [mixes_ship_loo.txt](mixes_ship_loo.txt)): dropping
Hornet (+24%), Carrier (+20%) or Ranger (+14%) costs the drawn mix most; Picket, Cutter,
Tender, Ark +4-7%; Dreadnought −3%.

## Done-when 2: each type's bad matchup ([waves_tuning.txt](waves_tuning.txt))

`waves.py`: each type's points to beat wave 1, waves 1-2, all three over the mean type's.
Every type is 0.6 on at least one swarm type (the table); by wave, Picket and Cutter are
dear on all three, Ranger on wave 1 (1.13), Ark and Ranger cheap on wave 3.

Fresh seeds 3891-3906 ([waves_fresh.txt](waves_fresh.txt)): the same picture; Picket alone
doesn't beat wave 3 on half the seeds with 400 ships.

## Fresh read on the shipped four-role table (seeds 3907-3922, rank 5)

[fresh2_singles.txt](fresh2_singles.txt), [fresh2_mixes.txt](fresh2_mixes.txt),
[waves_fresh2.txt](waves_fresh2.txt), [fresh2_timeline1_wave1.txt](fresh2_timeline1_wave1.txt):

| | B50 |
|---|---|
| Drawn mix, every multiplier 1 | 270k |
| Drawn mix, track types at 2.5 | 264k |
| Best single type (Ranger) | 349k |
| Mean single type, Picket aside | 457k |
| The start's pair alone | 416k |

**Done-when 1:** 23-24% fewer points than the best single type. **Done-when 2:** every type
is 0.6 on at least one swarm row; Picket 26% and Cutter 20% over the unlocked types' mean.
Timeline 1's own fleet (21-29 ships) falls in wave 1 on all 16 seeds.

## Earlier fresh read on the three-group table (seeds 3891-3906, superseded)

[fresh_singles.txt](fresh_singles.txt), [fresh_mixes.txt](fresh_mixes.txt) (budgets
150k-1.2M, 18 steps, about 12% a step):

| | B50 |
|---|---|
| Drawn mix, every multiplier 1 | 270k |
| Drawn mix, track types at 2.5 (timeline 1's arrival) | 264k |
| Best single type (Ranger) | 372k |
| Mean single type, Picket aside | 456k |
| The start's pair alone | 410k |

**Done-when 1:** the drawn mix needs 27% (29%) fewer points than the best single type,
about 40% fewer than the mean one (236: 10-15% *more* than the best). Caveat: the Ranger
is the refit's outlier (233's fit averages n1, n2, n50; the Ranger is dear on wave 1 and
cheap on wave 3), so the margin is measured against an underpriced type.

**The start's pair:** Picket beyond the grid (over 680k), Cutter 546k: about 24% (Cutter)
and over 50% (Picket) worse per point than the unlocked types' mean. Penalty kept at × 1.15
on the fair cost; the counters made the gap.

**Timeline 1's own fleet** ([fresh_timeline1_wave1.txt](fresh_timeline1_wave1.txt)): every
seed's fleet (21-30 ships; was 26-37 in 237) is wiped out in wave 1. The placeholder rule
holds.

## Files

`calib.py` (236's, with `--config`), `trial.py` (a trial config from roles and factors),
`pipeline.py` (trial → singles → fit → mixes), `waves.py` (per-wave ratios). Raw rows:
`out/keep/238_mixed_fleets/`.
