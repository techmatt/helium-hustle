#!/bin/sh
# 248's fresh-seed pacing read: passive alone and the skilled 20,2 player, timelines 1-2.
# usage: fresh.sh EXE OUTDIR "SEEDS"   (six seeds, run three at a time)
EXE=$1; OUT=$2; SEEDS=$3
mkdir -p "$OUT"
for cfg in none 20,2; do
  n=0
  for s in $SEEDS; do
    if [ "$cfg" = none ]; then
      nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled > "$OUT/${cfg}_s$s.txt" 2>&1 &
    else
      nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --earth-tech $cfg > "$OUT/${cfg}_s$s.txt" 2>&1 &
    fi
    n=$((n + 1))
    if [ $n -eq 3 ]; then wait; n=0; fi
  done
  wait
done
echo FRESH-DONE
