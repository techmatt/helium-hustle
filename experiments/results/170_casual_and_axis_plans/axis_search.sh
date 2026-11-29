#!/bin/sh
# The axis medium plans searched from a new game (170), each written through the
# fresh-seed check; one after another (they write the same plan file).
O=out/170_casual_and_axis_plans
for a in nationalist humanist rationalist; do
  nice -n 10 $O/hh-b.exe search --tier axis_${a}_medium --budget 800 --threads 3 --write > $O/axis_$a.txt 2> $O/axis_$a.log
  echo "axis $a done"
done
echo AXIS_ALL_DONE
