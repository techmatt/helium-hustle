#!/bin/bash
# 164's final read on fresh seeds 3178-3181: each run-1 tier's new plan (rules56.json)
# against its rules-54 plan (main before 164, extracted to out/164_plan_search_widening/old/),
# both on rules 56. Run from the repo root after a release build.
B=target/release/hh-sim.exe
O=out/164_plan_search_widening/old
S="--seeds 4 --first-seed 3178"
for t in skilled medium; do
  echo "==== $t old"; nice -n 10 $B search --tier $t $S --agent "author:plan=$O/$t.json"
  echo "==== $t new"; nice -n 10 $B search --tier $t $S --agent "author:plan=$t"
done
echo "==== casual old"; nice -n 10 $B search --tier casual $S --agent "author:min_gap=120,plan=$O/casual.json"
echo "==== casual new"; nice -n 10 $B search --tier casual $S --agent "author:min_gap=120,plan=casual"
echo FRESH_DONE
