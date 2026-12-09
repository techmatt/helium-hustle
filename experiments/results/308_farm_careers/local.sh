#!/bin/sh
# 308's local side: 296's way (hh-sim handsfree --seeds ... --threads 3), timed, then each
# farmed table beside it, the wall-time token stripped from the local text only.
# Run from anywhere: sh experiments/results/308_farm_careers/local.sh, after farming
# out/308_farm_careers/{set,ref}12.jsonl with farm-seeds 1 12 ... (docs/farming.md).
cd "$(dirname "$0")/../../.."
O=out/308_farm_careers
S=target/release/hh-sim.exe
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12
for half in set ref; do
  extra=""
  [ "$half" = ref ] && extra="--reference"
  t0=$(date +%s.%N)
  nice -n 10 $S handsfree --seeds $SEEDS --timelines 8 --threads 3 $extra > $O/local_$half.txt
  t1=$(date +%s.%N)
  echo "$half local wall $(python -c "print(round($t1 - $t0, 1))") s"
  sed -E 's/^(seed [0-9]+: [0-9]+ ticks), [0-9]+\.[0-9]s;/\1;/' $O/local_$half.txt > $O/local_${half}_stripped.txt
  $S farm --table $O/${half}12.jsonl > $O/farm_${half}_table.txt
  if cmp -s $O/local_${half}_stripped.txt $O/farm_${half}_table.txt; then echo "$half TABLE IDENTICAL"; else echo "$half TABLE DIFFERS"; fi
done
# The farmed records against a native farm of the same range (seeds the laptop ran too).
$S farm --threads 3 handsfree --timelines 8 --reference --seed 1 --games 12 --out $O/native_ref12.jsonl
$S farm --threads 3 handsfree --timelines 8 --seed 1 --games 12 --out $O/native_set12.jsonl
for half in set ref; do
  if cmp -s $O/${half}12.jsonl $O/native_${half}12.jsonl; then echo "$half RECORDS BYTE-IDENTICAL"; else echo "$half RECORDS DIFFER"; fi
done
echo LOCAL-DONE
