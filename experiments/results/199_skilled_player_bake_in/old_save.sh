#!/bin/bash
# 199: the least-paid objective on the save Matt played (run3_telescope as 193 made it,
# from the pre-197 player's career, which had bought Propellant Synthesis): evidence only,
# never stored. The search and reads run from a scratch root holding that save, with the
# strategy the search finds there in a scratch file.
# usage: old_save.sh B   (B: an absolute path to a copy of hh-sim.exe; run from the repo root)
set -u
B=$1
HERE=$(pwd)
R=$HERE/experiments/results/199_skilled_player_bake_in/reads
O=out/199_skilled_player_bake_in/oldroot
mkdir -p $O/web/public/checkpoints $O/configs/sim
git show 9179a15566:web/public/checkpoints/run3_telescope.json > $O/web/public/checkpoints/run3_telescope.json
cp configs/baseline.json $O/configs/
cp configs/sim/milestones.json configs/sim/humans.json configs/sim/reference_opening.json $O/configs/sim/
cd $O
$B strategy search run3_telescope --seeds 6 --first-seed 1 --threads 5 --file old_save_strategies.json --write > $R/old_save_search.txt 2>&1
# The found strategy, the reference opening, 197's sum-objective strategy, and one found
# by hand that earns Matt's 16,000.
$B strategy read run3_telescope --seeds 8 --first-seed 3527 --file old_save_strategies.json --reference > $R/old_save_read.txt 2>&1
$B strategy read run3_telescope --seeds 8 --first-seed 3527 --key zz --try '3={"shortcuts":false,"pay_from":40,"fit":85,"margin":50,"procs":0}' > $R/old_save_read_sum_objective.txt 2>&1
$B strategy read run3_telescope --seeds 8 --first-seed 3527 --key zz --try '3={"shortcuts":false,"pay_from":40,"fit":85,"margin":50,"procs":0,"goal_from":40}' > $R/old_save_read_by_hand.txt 2>&1
$B strategy read run3_telescope --seeds 1 --first-seed 3527 --threads 1 --file old_save_strategies.json --trace > $R/old_save_trace.txt 2>&1
echo OLD_SAVE_DONE
