#!/bin/sh
# 171's second final read on ledger seeds 3190-3197 (taken), after the 8-seed re-searches:
# this item's plans (the repo's file) and, paired on the same seeds, 170's plans (a sandbox
# holding 170's plan file; the medium agent is unchanged by this item).
O=out/171_casual_reach_and_axis_medium_search
X="nice -n 10 $O/hh-x.exe"
A="--first-seed 3190 --seeds 8 --threads 6"
$X search --eval casual $A > $O/final2_casual.txt 2>/dev/null
$X search --eval casual --knobs min_gap=120 $A > $O/final2_casual_gap120_plan110.txt 2>/dev/null
$X axes --fresh --skills medium $A > $O/final2_axes_fresh.txt
$X axes --skills medium $A > $O/final2_axes_medium_start.txt
cp $O/rules56_170.json $O/sb/configs/sim/plans/rules56.json
cd $O/sb
X="nice -n 10 ../hh-x.exe"
$X axes --fresh --skills medium $A > ../final2_axes_fresh_170.txt
$X axes --skills medium $A > ../final2_axes_medium_start_170.txt
echo FINAL2_DONE
