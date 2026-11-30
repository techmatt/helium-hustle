#!/bin/sh
# 171: casual searches, one after another on 3 threads: each argument is TAG:GAP:GOAL:KEEP:CIRC.
O=out/171_casual_reach_and_axis_medium_search
for spec in "$@"; do
  IFS=: read tag gap g k c <<EOF
$spec
EOF
  HH171_GOAL=$g HH171_KEEP=$k HH171_CIRC=$c nice -n 10 $O/hh-x.exe search --tier casual --knobs min_gap=$gap --budget 800 --threads 3 > $O/c_${tag}_g$gap.txt 2> $O/c_${tag}_g$gap.log
  echo "$tag $gap $(grep '^best' $O/c_${tag}_g$gap.txt)"
done
echo CSEARCH_DONE
