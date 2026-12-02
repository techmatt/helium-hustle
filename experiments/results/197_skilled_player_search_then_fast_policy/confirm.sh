#!/bin/bash
# 197: a second held-out read, on seeds 301 to 308, which no decision of the item rests on:
# the two run-3 bars (A, and B's variant, with today's player beside the variant) and the
# three-run career on each axis with today's player's own `axes` read beside it. One rule
# went in after the first fresh read (201 to 208): the spill rule (the variant's sum paid
# was 4% behind). Run from the repo root after regenerate.sh and axes.sh.
# usage: confirm.sh VAR BASE   (the old build with the variant content, and without:
# old_runs.sh's header)
set -u
VAR=$1
BASE=$2
R=experiments/results/197_skilled_player_search_then_fast_policy
B=./target/release/hh-sim
V=$R/variant
D=out/keep/197_dumps_confirm
O=out/keep/197_old_confirm
$B strategy read run3_telescope --seeds 8 --first-seed 301 --reference --dump $D/run3_telescope > $R/reads/confirm_run3_telescope.txt 2>&1
$B strategy read run3_telescope --content $V --seeds 8 --first-seed 301 --file $R/variant_strategies.json --key run3_telescope --reference > $R/reads/confirm_variant.txt 2>&1
for A in 1 2 3; do
  N=$([ $A = 1 ] && echo nationalist || ([ $A = 2 ] && echo humanist || echo rationalist))
  $B strategy read new --axis $A --runs 3 --seeds 8 --first-seed 301 --reference > $R/reads/confirm_career_$N.txt 2>&1
done
SEEDS="301 302 303 304 305 306 307 308" bash $R/old_runs.sh "$VAR" $D/run3_telescope run3_telescope 1800 $O/variant
python $R/old_table.py $O/variant run3_telescope > $R/reads/confirm_old_player_variant.txt
(cd "$BASE" && ./hh-sim.exe axes --skills skilled --axes nationalist,humanist,rationalist --seeds 8 --first-seed 301 --window 100000 --follow --last-run 3) > $R/reads/confirm_old_player_career_axes.txt 2>&1
python $R/pooled_variant.py > $R/reads/pooled_variant.txt
echo CONFIRM_DONE > $O/done.txt
