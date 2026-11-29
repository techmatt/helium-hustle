#!/bin/sh
# Casual searches at several look gaps (170): one gap after another, 3 threads.
O=out/170_casual_and_axis_plans
for g in "$@"; do
  nice -n 10 $O/hh-a.exe search --tier casual --knobs min_gap=$g --budget 800 --threads 3 > $O/gap$g.txt 2> $O/gap$g.log
  echo "gap $g done"
done
echo ALL_DONE
