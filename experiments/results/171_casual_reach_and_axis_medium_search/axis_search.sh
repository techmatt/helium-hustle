#!/bin/sh
# 171: the axis medium plans searched on both cases (a new game first, then the medium
# start), from the current plan and 164's medium-start plan; one axis after another
# (they write the same plan file), each through --write's fresh-seed check.
O=out/171_casual_reach_and_axis_medium_search
for a in nationalist humanist rationalist; do
  nice -n 10 $O/hh-a.exe search --tier axis_${a}_medium --start axis_${a}_medium,axis_${a}_medium_start,medium,hand --budget 800 --threads 3 --write > $O/axis_$a.txt 2> $O/axis_$a.log
  echo "axis $a done"
done
echo AXIS_ALL_DONE
