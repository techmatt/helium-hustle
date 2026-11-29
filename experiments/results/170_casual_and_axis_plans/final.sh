#!/bin/sh
# 170's final read on ledger seeds 3182-3185 (taken), after the diff review.
O=out/170_casual_and_axis_plans
X="nice -n 10 $O/hh-c.exe"
$X search --eval casual --first-seed 3182 --seeds 4 --threads 3 > $O/final_casual.txt 2>/dev/null
$X axes --fresh --skills medium --first-seed 3182 --seeds 4 --threads 3 > $O/final_axes_fresh.txt
$X axes --fresh --handoff --skills medium --first-seed 3182 --seeds 4 --threads 3 > $O/final_axes_handoff.txt
$X axes --skills medium --first-seed 3182 --seeds 4 --threads 3 > $O/final_axes_medium_start.txt
echo FINAL_DONE
