#!/bin/sh
# fresh.sh: 296's final read on fresh seeds 4171-4176, 20 timelines: the shipped set by
# default (no --programs: the default dir and start) and the generalist, paired, 3 threads each.
cd "$(dirname "$0")/../.."
o=out/296_hands_free_programs_2
mkdir -p out/keep/296_hands_free_programs_2
k=out/keep/296_hands_free_programs_2
nice -n 10 $o/bin/hs1.exe handsfree --seeds 4171,4172,4173,4174,4175,4176 --threads 3 > $k/fresh_set.log 2>&1 &
nice -n 10 $o/bin/hs1.exe handsfree --reference --seeds 4171,4172,4173,4174,4175,4176 --threads 3 > $k/fresh_ref.log 2>&1
wait
echo FRESH-DONE > $o/runs/fresh_done.log
