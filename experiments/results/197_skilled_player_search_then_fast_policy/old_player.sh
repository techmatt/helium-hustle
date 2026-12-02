#!/bin/bash
# 197: today's skilled player (`fab697b`'s build) from the same starts and seeds as the
# write-up's reads (run from the repo root, after regenerate.sh wrote the dumps; about 15
# minutes on six threads). BASE: `python scripts/baseline.py fab697b`'s root; VAR: a copy
# of that revision with variant/*.json laid over content/, rebuilt (old_runs.sh's header).
# usage: old_player.sh BASE VAR
set -u
BASE=$1
VAR=$2
R=experiments/results/197_skilled_player_search_then_fast_policy
D=out/keep/197_dumps
O=out/keep/197_old
bash $R/old_runs.sh "$BASE" $D/run3_telescope run3_telescope 1400 $O/run3
bash $R/old_runs.sh "$VAR" $D/run3_telescope run3_telescope 1800 $O/variant
bash $R/old_runs.sh "$BASE" $D/qa_voice qa_voice 900 $O/qa
bash $R/old_runs.sh "$BASE" $D/qa_voice qa_voice 900 $O/qa_projects blueprint_archive
bash $R/old_runs.sh "$BASE" $D/qa_voice qa_voice 900 $O/qa_projects lunar_cartography
python $R/old_table.py $O/run3 run3_telescope > $R/reads/old_player_run3_telescope.txt
python $R/old_table.py $O/variant run3_telescope > $R/reads/old_player_variant.txt
python $R/old_table.py $O/qa qa_voice > $R/reads/old_player_qa_voice.txt
for P in blueprint_archive lunar_cartography; do
  for S in 201 202 203 204 205 206 207 208; do
    echo "$P seed $S: first row done (run/day): $(grep -m1 ' done |' $O/qa_projects/qa_voice_${P}_$S.txt | awk -F'|' '{print $(NF-1)}')"
  done
done > $R/reads/old_player_qa_voice_projects.txt
# A new game's three-run career, the old build's own `axes` read on the same seeds.
(cd "$BASE" && ./hh-sim.exe axes --skills skilled --axes nationalist --seeds 8 --first-seed 201 --window 100000 --follow --last-run 3 --reference) > $R/reads/old_player_career_axes.txt 2>&1
echo OLD_PLAYER_DONE > $O/done.txt
