#!/bin/sh
# 171 step 4: the three axis medium two-case searches on 16 seeds (100-115; fresh check
# 1100-1115), from the committed 8-seed plans, to see whether more seeds close the gap
# between the search seeds' medium-start count and the ledger read's.
O=out/171_casual_reach_and_axis_medium_search
X="nice -n 10 $O/hh-x.exe"
for a in humanist rationalist nationalist; do
  $X search --tier axis_${a}_medium --seeds 16 --start axis_${a}_medium,axis_${a}_medium_start,medium --budget 800 --threads 6 --write > $O/axis_${a}16.txt 2> $O/axis_${a}16.log
  echo "$a 16 done"
done
echo STEP4_DONE
