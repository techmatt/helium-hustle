#!/bin/sh
# 171 step 2: rationalist's two-case search again on 8 seeds (its 4-seed plan was refused by
# the fresh check), then `search --stale --write` (casual's re-search; every other tier replayed).
O=out/171_casual_reach_and_axis_medium_search
X="nice -n 10 $O/hh-x.exe"
$X search --tier axis_rationalist_medium --seeds 8 --start axis_rationalist_medium,axis_rationalist_medium_start,medium,hand --budget 800 --threads 6 --write > $O/axis_rationalist8.txt 2> $O/axis_rationalist8.log
echo "rationalist8 done"
$X search --stale --write --threads 6 > $O/stale.txt 2> $O/stale.log
echo STEP2_DONE
