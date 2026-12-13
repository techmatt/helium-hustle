# 345: cleanup from the audit notes of 319-343

Behavior-keeping cleanup: sim tools, web, scripts, docs, hh-core structure and the generalist's
settled measuring knobs. The report lists what changed by note; this page holds the checks.

## Default play unchanged against main

`RULES_REVISION`, the golden fingerprint and `GENERALIST_PIN` did not move. That pin covers
Act 1 run 1 only, while the knob prune (28dced0) and the hh-core edits (9e99885) reach Act 2, so a
direct check ran too. `same.py` (kept below, run from `out/345_cleanup/`) runs main's release
hh-sim (d392452, built by `scripts/baseline.py`) and this branch's on the same careers and
compares:

- `timelines --seed S --timelines T --json` (skilled, the generalist through Act 2), with the
  fields this branch adds (`records`, wave `strength`) and `wall_s` dropped;
- `handsfree --reference` (the generalist plays on) and `handsfree` (the shipped set), text with
  wall times dropped.

| Seeds | Timelines | Result |
|---|---|---|
| 1, 2 | 3 | all three outputs identical (3 falls each on skilled) |
| 3 | 6 | all three outputs identical (6 falls on skilled) |

The full lane's checkpoint rebuild (the generalist's sources changed, so `player_code` moved)
replayed all nine checkpoints to states identical to main's: only `player_code` differs.

## Reader findings

- `scripts/falls.py` (new, one reader for both farm record shapes) reproduces 337's `falls.py`
  and 339's `summ.py` on 342's kept reads, e.g. hands-free 23/24 against 22/24, paired -0.04
  (SE 0.54).
- 340's `summ.py` counts a fall as the first outcome that is not `fell`, so `super` and `victory`
  endings count too. 337, 339 and `scripts/falls.py` count `won` only. 340's write-up numbers are
  left as written; a re-read uses `scripts/falls.py`.

## Moved scripts

The battle-fit scripts of 319/321/337/339 are copied to `scripts/shipcal/` (the originals stay
with their write-ups). `cycle.py` and `bar238.py` were not run here: they need a release build
and a full fit read, a heavy read this item had no call for.

## Files

- `same.py`: the identity check above.
