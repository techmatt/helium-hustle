# 206: the held-out guard, the careers regenerated, the autopilot's side driver

Rules revision 63 throughout (no rules change). Built from `conductor/206_guard_regenerate_side_driver`.

## The guard's bar: 203's Humanist `learn` career refused

`hum_learn_203.json` (203's `learn`-branch career, not stored then: rebuilt from the run labels
in 203's `reads/hum_new.txt`) given to `strategy search new --axis 2 --try 1=.. --try 2=.. --try 3=..
--write --file <a copy>`: `reads/guard_bar_hum_learn_203.txt`.

```
held out (seeds 3559..3574), found:  run 1 16/16, run 2 16/16, run 3 13/16; median day of the last run's goal 1330
held out (seeds 3559..3574), stored: run 1 16/16, run 2 16/16, run 3 16/16; median day of the last run's goal 1610
refused (run 3's goal reached on 13 of 16 held-out seeds, the stored entry's on 16)
```

## Regenerate, and the Humanist line

All on the guard's seeds 3559-3574 (fixed; every decision here was made on them, so the final
table below reads fresh seeds). Each search ran alone, six threads.

| Axis | Search | Found | Stored then | Decision | Read |
|---|---|---|---|---|---|
| Nationalist | `regenerate career` (6 seeds) | 16/16 all runs, day 1,078 | 16/16, 1,077 | refused | `reads/regen_nat.txt`; `nat_found_206.json` |
| Humanist | `regenerate career_humanist` (6 seeds) | 16/16, 1,355 | 16/16, 1,610 | stored | `reads/regen_hum.txt` |
| Rationalist | `regenerate career_rationalist` (6 seeds) | 16/16, 1,082 | 16/16, 1,077 | refused | `reads/regen_rat.txt`; `rat_found_206.json` |
| Humanist | 10 seeds, shortlist 6 | 16/16, 1,407 | 16/16, 1,355 | refused: line stopped | `reads/search_hum_10seeds.txt`; `hum_10seeds_206.json` |
| Humanist | 6 seeds, `--shortlist 10` | 16/16, 1,313 | 16/16, 1,355 | stored | `reads/search_hum_shortlist10.txt`; `hum_shortlist10_206.json` |
| Humanist | 10 seeds, shortlist 10 | 16/16, 1,306 | 16/16, 1,313 | stored | `reads/search_hum_shortlist10_seeds10.txt`; `hum_shortlist10_seeds10_206.json` |
| Humanist | 16 seeds, shortlist 10 | 16/16, 1,306 | 16/16, 1,306 | a tie: stored (no improvement: line stopped) | `reads/search_hum_shortlist10_seeds16.txt`; `hum_shortlist10_seeds16_206.json` |

The last round changed only run 1's pay-in day (0% to 75%); the tie stores by the rule, so
the entry now records the 16-seed search. Two lines stopped on a round with no improvement:
more seeds at shortlist 6 (one round, worse), and the shortlist-10 line (three rounds, 1,313,
1,306, 1,306).

Costs (stderr seconds): a 6-seed regenerate about 17 minutes; shortlist 10 on 6 seeds 17
minutes, on 10 seeds 27, on 16 seeds 42.

## Per axis on fresh seeds (203's table)

Seeds 3583-3598 (fresh, taken from the ledger), `strategy read new --axis K --seeds 16`.
Steps: the seeds that did each run's goal (run 1's goals, run 2's rank 5, run 3's Telescope),
chained; day: the median career day of run 3's.

| Axis | Read | Run 1 `learn` | Steps (runs 1/2/3) | Median day | Stored? |
|---|---|---|---|---|---|
| Nationalist | stored before 206 | on | 16/16/16 | 1,077 | kept (now) |
| Nationalist | 206's regenerate find | on | 16/16/16 | 1,077 | refused (1,078 vs 1,077 on the guard's seeds) |
| Nationalist | stored, `learn` flipped | off | 16/16/16 | 1,112 | |
| Humanist | stored before 206 | off | 16/16/16 | 1,629 | replaced |
| Humanist | stored now (16-seed shortlist-10 search) | on | 16/16/16 | 1,306 | stored |
| Humanist | stored now, `learn` flipped | off | 16/16/0 | none | |
| Rationalist | stored before 206 | on | 16/16/16 | 1,077 | kept (now) |
| Rationalist | 206's regenerate find | on | 16/16/16 | 1,083 | refused (1,082 vs 1,077 on the guard's seeds) |
| Rationalist | stored, `learn` flipped | off | 16/0/0 | none | |

The bar holds per axis: steps as often as the entry stored before 206, and the median day no
later (Nationalist and Rationalist the same entries, the Humanist 323 days sooner). "Flipped"
changes run 1's `learn` alone; runs 2 and 3 were searched on what `learn` buys, so its
collapse without it says that the later runs depend on it, not that `learn` alone is worth
that much. The Nationalist's refused find ties the stored entry here (1,077): on the guard's
seeds it was a day later.

`final_reads.py` makes it (`python final_reads.py HH_SIM OUT_DIR 3583 16`); each read's full
text went to `out/`.

## The side driver

`reads/accelerate_seed2.txt` (`hh-sim accelerate --seed 2`, the default driver list): every
step reached by tick 62,118 in 38 s; the side driver (`d1`) reached M12, M10, 1.b and 1.d in
run 1, M4 in run 2 and M7 in run 3. Before 206 (`reads/accelerate_seed2_before.txt`): not
reached by 200,000 ticks, left M7, M10, M12, 1.b, 1.d.

The slow test `a_fresh_career_on_the_autopilot_reaches_every_step` passes on seeds 2, 3 and 5
with every step (no side step left) and both re-funded projects complete in the last
timeline (timelines 2 and 4 on its seed).

## Checkpoints and run3_telescope

`checkpoints make` (`reads/checkpoints_make.txt`) remade every checkpoint byte-identical: the
Nationalist career they are made by was kept. `run3_telescope` on seeds 3599-3606
(`reads/r3t.txt`): run 3 earns a median 20,076 credits (bar 16,000).
