#!/bin/sh
# cmp.sh TIMELINES SEEDS DIR... : each set's score lines, two sets at a time (3 threads each).
# Each DIR is a program set (variants.py makes them); its output goes to DIR.out.
# Example: sh experiments/results/294_hands_free_benchmark/cmp.sh 8 1,2,3 out/me/a out/me/b
T=$1; S=$2; shift 2
run() { nice -n 10 target/release/hh-sim.exe handsfree --programs "$1" --seeds "$S" --timelines "$T" --threads 3 --quiet > "$1.out" 2>&1; }
ALL="$*"
while [ $# -gt 0 ]; do
  run "$1" & p1=$!
  if [ $# -gt 1 ]; then run "$2" & p2=$!; wait $p2; fi
  wait $p1
  shift; [ $# -gt 0 ] && shift
done
for d in $ALL; do echo "== $d"; grep -E "waves won" "$d.out" | sed -E 's/fleet strength.*//'; done
echo CMP-DONE
