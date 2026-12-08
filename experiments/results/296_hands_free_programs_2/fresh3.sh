#!/bin/sh
# fresh2.sh: 296's final read on fresh seeds 4183-4188, 20 timelines: the shipped set (X1) by
# default and the generalist, paired; 3 threads in all (the box is short of threads).
cd "$(dirname "$0")/../.."
o=out/296_hands_free_programs_2
k=out/keep/296_hands_free_programs_2
S=4183,4184,4185,4186,4187,4188
nice -n 10 $o/bin/hs1.exe handsfree --seeds $S --threads 1 > $k/fresh3_set.log 2>&1 &
nice -n 10 $o/bin/hs1.exe handsfree --reference --seeds $S --threads 2 > $k/fresh3_ref.log 2>&1
wait
echo FRESH3-DONE > $o/runs/fresh3_done.log
