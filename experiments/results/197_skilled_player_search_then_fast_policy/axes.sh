#!/bin/bash
# 197: the other two axes (the Humanist, the Rationalist): each one's career strategies
# searched from a new game (seeds 1 to 6), read on seeds 201 to 208 beside the reference
# opening and beside the Nationalist's strategies played on that axis, then today's player
# (`fab697b`) on the same seeds through its own `axes` read. Run from the repo root; about
# 25 minutes on six threads. usage: axes.sh BASE   (BASE: `python scripts/baseline.py fab697b`'s root)
set -u
BASE=$1
R=experiments/results/197_skilled_player_search_then_fast_policy
B=./target/release/hh-sim
for A in 2 3; do
  N=$([ $A = 2 ] && echo humanist || echo rationalist)
  # Before its own search: the Nationalist's strategies on this axis (no entry stored yet).
  $B strategy read new --axis $A --key career --runs 3 --seeds 8 --first-seed 201 > $R/reads/read_career_${N}_on_nationalist_strategies.txt 2>&1
  $B strategy search new --axis $A --seeds 6 --first-seed 1 --write > $R/reads/search_career_$N.txt 2>&1
  $B strategy read new --axis $A --runs 3 --seeds 8 --first-seed 201 --reference > $R/reads/read_career_$N.txt 2>&1
done
(cd "$BASE" && ./hh-sim.exe axes --skills skilled --axes humanist,rationalist --seeds 8 --first-seed 201 --window 100000 --follow --last-run 3) > $R/reads/old_player_career_axes_other.txt 2>&1
$B strategy show > $R/reads/strategies.txt 2>&1
echo AXES_DONE > $R/reads/axes_done.txt
