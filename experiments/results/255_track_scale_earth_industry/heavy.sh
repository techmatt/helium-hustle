#!/bin/sh
# Heavier investment at a config: --earth-tech 50,4 and 80,6, timeline 1 only.
EXE=$1; OUT=$2; CONFIG=$3; SEEDS=$4
mkdir -p "$OUT"
for cfg in 50,4 80,6; do
  n=0
  for s in $SEEDS; do
    nice -n 10 "$EXE" timelines --seed $s --timelines 1 --player skilled --config "$CONFIG" --earth-tech $cfg > "$OUT/${cfg}_s$s.txt" 2>&1 &
    n=$((n + 1))
    if [ $n -eq 3 ]; then wait; n=0; fi
  done
  wait
done
echo HEAVY-DONE
