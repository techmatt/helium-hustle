#!/bin/sh
# 308's timelines check: `hh-sim timelines --seed S --timelines 2` per seed 1-12, three at a
# time (258's read.sh way), timed; the texts in seed order, each first line's wall time
# removed, against `hh-sim farm --table` of the farmed out/308_farm_careers/tl12.jsonl; and
# the farmed records against a native `hh-sim farm` of the range.
cd "$(dirname "$0")/../../.."
O=out/308_farm_careers
S=target/release/hh-sim.exe
mkdir -p $O/tl
t0=$(date +%s.%N)
n=0
for s in 1 2 3 4 5 6 7 8 9 10 11 12; do
  nice -n 10 $S timelines --seed $s --timelines 2 > $O/tl/s$s.txt &
  n=$((n + 1))
  if [ $n -eq 3 ]; then wait; n=0; fi
done
wait
t1=$(date +%s.%N)
echo "timelines local wall $(python -c "print(round($t1 - $t0, 1))") s"
for s in 1 2 3 4 5 6 7 8 9 10 11 12; do
  sed -E '1s/ ticks, [0-9]+\.[0-9]s$/ ticks/' $O/tl/s$s.txt
done > $O/local_tl_stripped.txt
$S farm --table $O/tl12.jsonl > $O/farm_tl_table.txt
if cmp -s $O/local_tl_stripped.txt $O/farm_tl_table.txt; then echo "timelines TABLE IDENTICAL"; else echo "timelines TABLE DIFFERS"; fi
$S farm --threads 3 timelines --timelines 2 --seed 1 --games 12 --out $O/native_tl12.jsonl
if cmp -s $O/tl12.jsonl $O/native_tl12.jsonl; then echo "timelines RECORDS BYTE-IDENTICAL"; else echo "timelines RECORDS DIFFER"; fi
echo TL-DONE
