#!/bin/bash
# 200: every stored strategy searched once with the career stage, in the order that needs
# no second pass: the Nationalist career, the saved checkpoints made by that player, the
# two checkpoint starts on the new saves, then the other two axes. Searches use seeds 1 to
# 6 (the stored starts' own). Run from the repo root; B is a copy of
# target/release/hh-sim.exe (a running exe blocks its own rebuild). T threads (default 4).
# usage: search.sh B [STEP...]   (steps: career branch checkpoints run3_telescope qa_voice
# humanist rationalist; none given: all but branch, in that order). As run for 200: career,
# then branch (its winner copied over with take_key.py), then the rest with T=2 and 4.
set -u
B=$1
shift
T=${T:-4}
R=experiments/results/200_career_scored_search_one_player/reads
mkdir -p $R
STEPS=${*:-career checkpoints run3_telescope qa_voice humanist rationalist}
for S in $STEPS; do
  echo "step $S $(date +%H:%M:%S)"
  case $S in
    career) $B strategy search new --seeds 6 --first-seed 1 --threads $T --write > $R/search_career.txt 2>&1 ;;
    # The learn branch (docs/strategies.md): run 1 as searched plus `learn`, runs 2 and 3
    # searched again on it into branch_b.json; compare the two files' careers with
    # `strategy read new --seeds 6 --first-seed 1 --file F` and keep the better
    # (scripts beside this one: learn_try.py prints the JSON, take_key.py copies a start over).
    branch) cp configs/sim/strategies.json $R/branch_b.json
      R1=$(python $R/../learn_try.py configs/sim/strategies.json career 1)
      $B strategy search new --seeds 6 --first-seed 1 --threads $T --file $R/branch_b.json --key career --try "1=$R1" --write > $R/search_career_branch.txt 2>&1 ;;
    checkpoints) $B checkpoints make > $R/checkpoints_make.txt 2>&1 ;;
    run3_telescope | qa_voice) $B strategy search $S --seeds 6 --first-seed 1 --threads $T --write > $R/search_$S.txt 2>&1 ;;
    humanist) $B strategy search new --axis 2 --seeds 6 --first-seed 1 --threads $T --write > $R/search_career_humanist.txt 2>&1 ;;
    rationalist) $B strategy search new --axis 3 --seeds 6 --first-seed 1 --threads $T --write > $R/search_career_rationalist.txt 2>&1 ;;
    *) echo "unknown step $S" ;;
  esac
done
echo SEARCHES_DONE $(date +%H:%M:%S)
