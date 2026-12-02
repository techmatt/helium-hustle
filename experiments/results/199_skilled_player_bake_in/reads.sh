#!/bin/bash
# 199: the held-out reads of the write-up, on seeds no search and no earlier read played
# (the seed ledger, docs/seeds.md: 3527 to 3534; 3535 to 3542 with `confirm`). Run from the
# repo root after search.sh; B is a copy of target/release/hh-sim.exe. About 2 minutes.
# usage: reads.sh B [confirm]
set -u
B=$1
R=experiments/results/199_skilled_player_bake_in/reads
S=3527
P=read
if [ "${2:-}" = confirm ]; then S=3535; P=confirm; fi
# The run-3 bar: the stored strategy, no strategy, the reference opening.
$B strategy read run3_telescope --seeds 8 --first-seed $S --reference --plain > $R/${P}_run3_telescope.txt 2>&1
# The same start under the strategy 197's sum objective stored, and under one that earns
# Matt's 16,000 (found by hand): what the least-paid objective gives up and gains.
$B strategy read run3_telescope --seeds 8 --first-seed $S --try '3={"shortcuts":false,"pay_from":40,"fit":85,"margin":50,"procs":0}' > $R/${P}_run3_telescope_sum_objective.txt 2>&1
$B strategy read run3_telescope --seeds 8 --first-seed $S --try '3={"shortcuts":false,"pay_from":40,"fit":85,"margin":50,"procs":0,"goal_from":40}' > $R/${P}_run3_telescope_16000.txt 2>&1
# The three-run career from a new game on each axis, and the mid-run-1 checkpoint.
$B strategy read new --axis 1 --runs 3 --seeds 8 --first-seed $S --reference > $R/${P}_career_nationalist.txt 2>&1
$B strategy read new --axis 2 --runs 3 --seeds 8 --first-seed $S > $R/${P}_career_humanist.txt 2>&1
$B strategy read new --axis 3 --runs 3 --seeds 8 --first-seed $S > $R/${P}_career_rationalist.txt 2>&1
$B strategy read qa_voice --seeds 8 --first-seed $S --reference > $R/${P}_qa_voice.txt 2>&1
if [ $P = read ]; then
  $B strategy read run3_telescope --seeds 1 --first-seed $S --threads 1 --trace > $R/trace_run3_telescope.txt 2>&1
  $B strategy show > $R/strategies.txt 2>&1
fi
echo READS_DONE
