#!/bin/sh
# 171's final read on ledger seeds 3186-3189 (taken), after the diff review.
O=out/171_casual_reach_and_axis_medium_search
X="nice -n 10 $O/hh-x.exe"
$X search --eval casual --first-seed 3186 --seeds 4 --threads 6 > $O/final_casual.txt 2>/dev/null
$X axes --fresh --skills medium --first-seed 3186 --seeds 4 --threads 6 > $O/final_axes_fresh.txt
$X axes --skills medium --first-seed 3186 --seeds 4 --threads 6 > $O/final_axes_medium_start.txt
echo FINAL_DONE
