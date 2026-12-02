#!/bin/bash
# 199: every stored strategy searched once under the least-paid objective, in the order
# that needs no second pass: the Nationalist career, the saved checkpoints made by that
# player, the two checkpoint starts on the new saves, then the other two axes. Searches use
# seeds 1 to 6. Run from the repo root; B is a copy of target/release/hh-sim.exe (a running
# exe blocks its own rebuild). About 35 minutes on five threads (T=N for another count).
# usage: search.sh B [STEP...]   (steps: career checkpoints run3_telescope qa_voice
# humanist rationalist; none given: all, in that order)
# As run for the write-up: all six, then run3_telescope and humanist again after the
# diff review's fix to the goal-growth projection (the only two whose strategy uses it).
set -u
B=$1
shift
T=${T:-5}
R=experiments/results/199_skilled_player_bake_in/reads
mkdir -p $R
STEPS=${*:-career checkpoints run3_telescope qa_voice humanist rationalist}
for S in $STEPS; do
  case $S in
    career) $B strategy search new --seeds 6 --first-seed 1 --threads $T --write > $R/search_career.txt 2>&1 ;;
    checkpoints) $B checkpoints make > $R/checkpoints_make.txt 2>&1 ;;
    run3_telescope | qa_voice) $B strategy search $S --seeds 6 --first-seed 1 --threads $T --write > $R/search_$S.txt 2>&1 ;;
    humanist) $B strategy search new --axis 2 --seeds 6 --first-seed 1 --threads $T --write > $R/search_career_humanist.txt 2>&1 ;;
    rationalist) $B strategy search new --axis 3 --seeds 6 --first-seed 1 --threads $T --write > $R/search_career_rationalist.txt 2>&1 ;;
    *) echo "unknown step $S" ;;
  esac
done
echo SEARCHES_DONE
