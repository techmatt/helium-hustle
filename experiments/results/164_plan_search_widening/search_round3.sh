#!/bin/bash
# 164 round 3: the run-1 tiers searched again with restarts (iterated local search) on
# top of round 1's plans (search_all.sh), with a bigger skilled budget; the axis tiers
# get a round with restarts at their recorded budgets.
# Run from the repo root: bash experiments/results/164_plan_search_widening/search_round3.sh
set -e
B=target/release/hh-sim.exe
run() {
  echo "==== $1 $(date +%r)"
  nice -n 10 $B search --tier "$1" --seeds 4 --first-seed 100 --budget "$2" --max-ticks "$3" --start "$4" --threads 6 ${5:+--knobs "$5"} --write 2>&1 | grep --line-buffered -v "^\s*$"
}
run skilled 8000 4000 skilled,propellant_first,opening,science_first,matt146,hand
run medium 3000 4000 medium,skilled,propellant_first,hand,matt146
run casual 2000 4000 casual,medium,hand,skilled min_gap=120
for ax in humanist nationalist rationalist; do
  run axis_${ax}_medium 600 4000 axis_${ax}_medium,medium,hand
  run axis_${ax}_skilled 800 8000 axis_${ax}_skilled,skilled,propellant_first,hand
done
echo "ROUND3_DONE $(date +%r)"
