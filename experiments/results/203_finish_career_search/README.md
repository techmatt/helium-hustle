# 203: the career-scored search finished (the `learn` branch inside it), all three axes re-searched

Rules revision 63 (unchanged). Search seeds 1-6 (the stored starts' own). Held-out reads:
careers on seeds 3559-3574 (16), `run3_telescope` on 3575-3582 (8). Next free seed: 3583.

## What changed

- **One search** (`strategize.rs`, `search`, `search_runs`): a new career's search runs
  the run-alone stage and the career stage for run 1, searches runs 2-3 on run 1 as kept,
  and, when run 1 was kept without `learn`, plays run 1 with it and searches runs 2-3
  again; both careers are scored whole by the career score on the search's seeds and the
  better kept. Progress lines go to stderr as each stage and run finishes
  (`reads/search_career.txt` is the Nationalist's). `--other F` writes the career not kept.
  `strategy regenerate` runs it, so it re-runs the branch.
- **The diff review found a bug, fixed after the searches ran:** with the branch on, run
  1's career stage scored run 1 alone (its tail stopped at run 1) instead of the whole
  career. All three stored searches below ran on that build; the held-out guard still
  decided what was stored. A one-seed check of the fixed build (`search_check`, not
  committed) scored run 1 on the whole career (day 3,356) and kept `learn` in run 1 itself,
  so no branch ran.
- **Hands-off** starts from `experiments/handsoff.json`: the golden start, `if` open.
- **The debug autopilot**: four drivers, all with `acts=9` (the later-act hand): the
  uncommitted author, then the skilled player committed to each axis.

## Per axis, held-out (16 seeds; `arc_table.py reads`)

| Axis | Read | run 1 learn | Run 1 goals | Run 2 rank 5 | Run 3 Telescope | Median Telescope day |
|---|---|---|---|---|---|---|
| Nationalist | stored before | on | 16/16 | 16/16 | 16/16 | 1078 |
| Nationalist | search kept (**stored**) | on | 16/16 | 16/16 | 16/16 | 1077 |
| Nationalist | branch not kept | off | 16/16 | 16/16 | 16/16 | 1102 |
| Humanist | stored before (**kept**) | off | 16/16 | 16/16 | 16/16 | 1610 |
| Humanist | search kept (not stored) | on | 16/16 | 16/16 | 13/16 | 1330 |
| Humanist | branch not kept | off | 16/16 | 16/16 | 16/16 | 1610 |
| Rationalist | stored before | on | 16/16 | 16/16 | 16/16 | 1082 |
| Rationalist | search kept (**stored**) | on | 16/16 | 16/16 | 16/16 | 1077 |
| Rationalist | branch not kept | off | 16/16 | 0/16 | 0/16 | - |

`learn` is run 1's choice as stored. "Branch not kept" is the career the search dropped
(`--other`), each time the one without `learn`: the branch won on the search seeds on all
three axes. Run 3's Telescope counts only on a seed whose run 2 did rank 5. The median day
is the run-3 day the Telescope completed, over the seeds that did.

**The Humanist** with `learn` finishes the Telescope 280 days sooner where it finishes, but
on 3 of 16 held-out seeds (3560, 3565, 3566) run 3 ends forced with its credits cost 2%
paid (41 of 2,100) and the other three at least a third: steps reached first, so not
stored. All six search seeds finished; what the search lacks is a check that a career holds
past its own seeds (the arc's steps on held-out seeds, or more search seeds).

**The fixed build, Rationalist** (`reads/search_career_rationalist_fixed.txt`, 14 min on
6 threads): run 1's career stage kept `learn` itself, so no branch ran. Held-out: 16/16 on
every step, Telescope day 1,082 (`reads/rat_fixed.txt`), later than the stored 1,077, so
it was not stored.

## Checkpoints and `run3_telescope`

`checkpoints make` from the new Nationalist career: `qdeep_space_telescope` and
`run3_telescope` changed (run 2 now 200 actions to rank 5 on day 1,140, as before), the
earlier four byte-identical. `run3_telescope` on its stored strategy (not re-searched:
its play is unchanged): **20,076 credits** in run 3 (bar 16,000), 78.5% summed, 5.3%
least-paid, every seed alike (`reads/r3t_stored.txt`).

## The autopilot's every-step test

A fresh career now reaches every main quest through 5.2 (tick ~58,900; before, the
Telescope was never finished and the swarm's clock never started) and 1.a, but not M7,
M10, M12, 1.b or 1.d within 200,000 ticks: the one player plays its goal, and nothing
plays side content since the plain author's lists went (200). Still red; Matt's question
`helium-hustle__203_finish_career_search__1`.
