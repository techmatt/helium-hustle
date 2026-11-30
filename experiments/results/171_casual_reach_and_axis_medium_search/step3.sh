#!/bin/sh
# 171 step 3: nationalist and humanist two-case searches again on 8 seeds (100-107), as
# rationalist's, after the first final read (3186-3189) missed a new-game case on nationalist
# and two medium-start cases on humanist; each through --write's fresh check (1100-1107).
O=out/171_casual_reach_and_axis_medium_search
X="nice -n 10 $O/hh-x.exe"
for a in nationalist humanist; do
  $X search --tier axis_${a}_medium --seeds 8 --start axis_${a}_medium,axis_${a}_medium_start,medium,hand --budget 800 --threads 6 --write > $O/axis_${a}8.txt 2> $O/axis_${a}8.log
  echo "$a 8 done"
done
echo STEP3_DONE
