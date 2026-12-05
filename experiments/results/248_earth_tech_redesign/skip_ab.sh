#!/bin/sh
# 248: the generalist skipping Fuel Cells, 248's knob (charter, land at once) vs main's knob,
# seeds 3983-3988, 20,2, timelines 1-2. HH_AB_MAINKNOB and HH_AB_NOCHARTER existed only in
# 248's temporary A/B build and were removed before commit: rerun today, the second loop
# plays the same knob as the first.
EXE=$1; OUT=$2
mkdir -p "$OUT"
for s in 3983 3984 3985 3986 3987 3988; do
  nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --earth-tech 20,2 > "$OUT/knob248_s$s.txt" 2>&1 &
done
wait
for s in 3983 3984 3985 3986 3987 3988; do
  HH_AB_MAINKNOB=1 HH_AB_NOCHARTER=1 nice -n 10 "$EXE" timelines --seed $s --timelines 2 --player skilled --earth-tech 20,2 > "$OUT/knobmain_s$s.txt" 2>&1 &
done
wait
echo SKIP-DONE
