#!/bin/sh
# Knob sweep around casual's spec: run 1 on seed 0 and 100-103 per variant.
# Usage: sweep.sh PLAN [extra-knob-sets...]
S=target/release/hh-sim.exe
PLAN=${1:-casual}
shift
for k in "" ",loads=20" ",loads=30" ",loads=35" ",loads=40" ",loads=45" ",loads=50" ",loads=55" ",loads=60" ",reserve=0" ",reserve=1" ",reserve=5" ",buys=4" ",buys=6" ",max_gap=150" ",max_gap=180" ",min_gap=100" ",min_gap=140" "$@"; do
  spec="author:min_gap=120,plan=$PLAN$k"
  echo "== $spec"
  $S search --tier casual --agent "$spec" --seeds 4 --first-seed 100 2>&1 | grep '^| 1'
  $S search --tier casual --agent "$spec" --seeds 1 --first-seed 0 2>&1 | grep '^| 0'
done
