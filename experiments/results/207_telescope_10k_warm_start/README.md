# 207: the Telescope at 10,000 credits, and a warm-started regenerate

Rules revision 64. Matt's ruling (Dec 2) put the Telescope at 10,000 credits and 1,000 each
of titanium, circuits and science. His amendment #6566 added one branch: if the skilled
player can't finish it reasonably easily in run 3 at 1,000, the cost is 10,000 / 500 / 500 / 500.
"Reasonably easily" means every axis finishes in run 3 on 16 of 16 held-out seeds, with a
median day at most about a quarter later than before. The game ships 500.

## At 1,000 (`at_1000/`)

The stored (rules-63) careers, played on 1,000, on the guard's seeds 3559-3574, 4 runs:

| Axis | Telescope in run 3 | Run 3 credits paid (median) | Run 4 |
|---|---|---|---|
| Nationalist | 0/16 | 4,929 of 10,000 | 0/16 (82% of credits) |
| Humanist | 16/16, run day ~2014 (rules 63: 1306) | 10,000 | |
| Rationalist | 0/16 | 5,047 | 0/16 (94%) |

The Nationalist's warm search (lines kept) on 1,000 finished it in run 4 on 11/16 and in run 3
on none. The guard refused it, since run 1's goals were reached on 13 of 16 seeds. That settled
1,000: switched to 500 before any further search.

Checked after, with the shipped warm search (lines then timing), from the 500 career on a
1,000 content variant (`at_1000/nationalist_warm_v2_search.txt`; 2.8 minutes, 1,008
rollouts): run 3 on 11 of 16 held-out seeds, median career day 3948. 1,000 still misses.

## Warm against cold, the Nationalist on 500 (6 search seeds, 4 runs, 6 threads)

| Search | Minutes | Run-rollouts | Telescope, held-out (guard seeds) | Guard |
|---|---|---|---|---|
| cold (full search, `learn` branch) | 17.7 | 16,698 | run 3 on 13/16, median run day 1202; run 4 on 3 | stored over rules 63 |
| warm, lines kept, timing only | 1.9 | 924 | run 4 on 16/16 (run 3 on none) | stored over rules 63; worse than cold |
| warm, lines then timing stepped one at a time (shipped) | 3.3 | 1,248 | run 3 on 16/16, median run day 1532 | stored over cold (run 3's level on 16 seeds, cold's on 13) |

Logs: `nationalist_*_search.txt`, `nationalist_guard_warm_lines_vs_cold.txt`; finds:
`found/`; reads: `reads/nationalist_*.txt`. The shipped warm search is about 5.4 times
faster. It reaches the Telescope in run 3 on every seed where cold's misses on three, but
about 330 run days later on the median.

## The regenerate (`regenerate_*.txt`)

- Humanist (16 seeds): warm, 5.4 minutes. Stored over rules 63 (same levels, career day 3578 against 4234).
- Rationalist: the first regenerate stored a 4-run career (warm). The rerun with `--extend`
  had its warm result refused (run 1's level on 0/16), then its cold one too (12.5 minutes;
  career day 3695 against 3455), so the stored entry was kept. Its run 4, searched past a
  finished Telescope, was dropped through the guard (a tie: `rationalist_run4_dropped_guard.txt`).
- Nationalist: stored again with three runs (a tie).
- Checkpoint starts `qa_voice` and `run3_telescope`: warm, after `checkpoints make`, both ties.

## The per-axis read (fresh seeds 3607-3622; `reads/final_axis*.txt`; `axis_table.py`)

| Axis | Run and day the Telescope finishes (median) | Steps reached | Last cost to fill | Credits paid into it by run (earned by run) |
|---|---|---|---|---|
| Nationalist | run 3 on 16/16, day 1532 (rules 63: 1077, +42%) | run 1 16/16 (6 goals), run 2 16/16 (7), run 3 16/16 (9) | titanium (16 seeds; credits filled day 1479) | 0, 0, 10,000 (9,116; 6,140; 15,383) |
| Humanist | run 3 on 16/16, day 1401 (1306, +7%) | the same | credits (16) | 0, 0, 10,000 (9,097; 7,220; 14,508) |
| Rationalist | run 3 on 16/16, day 1206 (1077, +12%) | the same | credits (16) | 0, 0, 10,000 (9,097; 9,064; 18,944) |

The guard's seeds give the same days (`reads/guard_seeds_axis*.txt`). The rules-63 days come
from 206's write-up. Against #6566's bar, the Nationalist misses at 500 too (+42%), so 500
stays and nothing else changes.

## The guard, tightened after review (`reguard/`)

The guard first compared each run only at the median seed's goal count, so a find could
lose a goal on up to half the seeds unseen. It now refuses when, in any run, any count of
goals is reached on fewer seeds. Replayed alone (`--try` every run) against main's
rules-63 entries on the guard's seeds, all three stored careers still store: the Nationalist
and Rationalist on more seeds (the old entries reach run 3's Telescope on 0/16 at 500), the
Humanist as often and sooner (career day 3578 against 4234).

## The autopilot's every-step test

`autopilot::tests::a_fresh_career_on_the_autopilot_reaches_every_step` went red on the new
careers. M7 (Dream used) and side quest 1.a (1,000 credits from one launch) were never met in
200,000 ticks (`autopilot_seed2_new.txt`; on main, `autopilot_seed2_main.txt`: M7 in run 3,
1.a at tick 117,010, run 147). The side driver seated Dream every look, but He-3 was 0 at
every look (the new careers ship all of it), and Dream costs 0.5. 1.a had no pursuit in the
side layer (`quest_wants` had no `launch_credits`), so on main it came by luck.

The fix, autopilot-only (`agents/side.rs`; no tier's play, strategy or pin moves): a wanted
command short of an input that a pad carries pauses those pads until it has run; a launch
want sets the last pad to the good worth most per unit (config base values) among those the
base has, holds it full until its payout reaches the want, then launches. Seed 2 now reaches
every step in 29,332 ticks (`autopilot_seed2_fixed.txt`: 1.a at tick 453, M7 at 2,896).
