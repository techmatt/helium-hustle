#!/bin/bash
# farm.sh SHA TAG FIRST COUNT "tier ..." "axis ..." [extra timelines args]
# One farm-seeds job per tier x axis at commit SHA, into out/433_sim_player_overhaul/<TAG>/<tier>_<axis>.jsonl
sha=$1; tag=$2; first=$3; count=$4; tiers=$5; axes=$6; shift 6
dir=out/433_sim_player_overhaul/$tag
mkdir -p "$dir"
for tier in $tiers; do
  for axis in $axes; do
    out="$dir/${tier}_${axis}.jsonl"
    if [ -s "$out" ]; then echo "have $out"; continue; fi
    echo "== $tier $axis $(date +%H:%M:%S)"
    farm-seeds --at "$sha" "$first" "$count" "$out" timelines --timelines 4 --player "$tier" --ideology "$axis" --json --lean "$@" 2>&1 | tail -3
  done
done
echo FARM_DONE "$tag" "$(date +%H:%M:%S)"
