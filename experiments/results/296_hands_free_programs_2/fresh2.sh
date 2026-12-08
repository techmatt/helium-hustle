#!/bin/sh
# fresh2.sh: 296's final read on fresh seeds 4177-4182, 20 timelines: the shipped set (W) by
# default and the generalist, paired; 3 threads in all (the box is short of threads).
cd "$(dirname "$0")/../.."
o=out/296_hands_free_programs_2
k=out/keep/296_hands_free_programs_2
S=4177,4178,4179,4180,4181,4182
nice -n 10 $o/bin/hs1.exe handsfree --seeds $S --threads 1 > $k/fresh2_set.log 2>&1 &
nice -n 10 $o/bin/hs1.exe handsfree --reference --seeds $S --threads 2 > $k/fresh2_ref.log 2>&1
wait
echo FRESH2-DONE > $o/runs/fresh2_done.log
