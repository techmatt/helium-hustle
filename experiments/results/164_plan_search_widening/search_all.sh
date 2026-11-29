#!/bin/bash
# 164: every tier re-searched on rules 56 with the widened search (compound moves, kicks,
# research landmarks) and the bought-goods term. Plans are read at run time and
# `--write` writes in place, so no rebuild between tiers.
# Run from the repo root: bash experiments/results/164_plan_search_widening/search_all.sh
set -e
B=target/release/hh-sim.exe
run() {
  echo "==== $1 $(date +%r)"
  nice -n 10 $B search --tier "$1" --seeds 4 --first-seed 100 --budget "$2" --max-ticks "$3" --start "$4" --threads 6 ${5:+--knobs "$5"} --write 2>&1 | grep -v "^\s*$"
}
run skilled 5000 4000 skilled,opening,matt146,hand,science_first
run medium 2000 4000 medium,skilled,hand,matt146
run casual 3000 4000 casual,medium,hand,skilled min_gap=120
for ax in humanist nationalist rationalist; do
  run axis_${ax}_medium 500 4000 axis_${ax}_medium,medium,hand
  run axis_${ax}_skilled 600 8000 axis_${ax}_skilled,skilled,hand
done
echo "SEARCH_ALL_DONE $(date +%r)"
