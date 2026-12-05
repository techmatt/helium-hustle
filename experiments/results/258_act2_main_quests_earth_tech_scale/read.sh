#!/bin/sh
# 258's one read: 255's investor (the skilled player, `--earth-tech 20,2,industry+space`:
# funnel 20%, two Proving Grounds, Industry and Space ticked), timelines 1 and 2, after the
# tracks' scale doubled to 100,000. Three at a time.
# usage: read.sh EXE OUTDIR "SEEDS"
EXE=$1; OUT=$2; SEEDS=$3
mkdir -p "$OUT"
n=0
for s in $SEEDS; do
  nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --earth-tech 20,2,industry+space > "$OUT/invest_s$s.txt" 2>&1 &
  n=$((n + 1))
  if [ $n -eq 3 ]; then wait; n=0; fi
done
wait
echo READ-DONE
