#!/bin/sh
# 255's arrival read: 248's fresh.sh recipe (the skilled player, timelines 1 and 2, passive
# Earth Tech alone `none` and an investing player), with a config file.
# usage: read.sh EXE OUTDIR CONFIG "SEEDS" [INVEST...]   (run three at a time)
# INVEST: `--earth-tech` settings, default `20,2` and `20,2,industry+space` (MESSAGE 8310:
# the player investing in Industry and Space ticks them).
EXE=$1; OUT=$2; CONFIG=$3; SEEDS=$4
shift 4
INVEST=${*:-"20,2 20,2,industry+space"}
mkdir -p "$OUT"
for cfg in none $INVEST; do
  n=0
  for s in $SEEDS; do
    if [ "$cfg" = none ]; then
      nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --config "$CONFIG" > "$OUT/${cfg}_s$s.txt" 2>&1 &
    else
      nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --config "$CONFIG" --earth-tech $cfg > "$OUT/${cfg}_s$s.txt" 2>&1 &
    fi
    n=$((n + 1))
    if [ $n -eq 3 ]; then wait; n=0; fi
  done
  wait
done
echo READ-DONE
