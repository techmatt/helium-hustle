#!/bin/bash
# arms.sh SHA TAG FIRST COUNT ARMSFILE "axis ..."
# ARMSFILE: one arm a line, "name knobs" (knobs "-" for none); every arm plays --player skilled
# with those knobs. Output out/433_sim_player_overhaul/<TAG>/<name>_<axis>.jsonl
sha=$1; tag=$2; first=$3; count=$4; arms=$5; axes=$6
dir=out/433_sim_player_overhaul/$tag
mkdir -p "$dir"
while read -r name knobs; do
  [ -z "$name" ] && continue
  for axis in $axes; do
    out="$dir/${name}_${axis}.jsonl"
    if [ -s "$out" ]; then echo "have $out"; continue; fi
    echo "== $name $axis $(date +%H:%M:%S)"
    if [ "$knobs" = "-" ]; then
      farm-seeds --at "$sha" "$first" "$count" "$out" timelines --timelines 4 --player skilled --ideology "$axis" --json --lean < /dev/null 2>&1 | tail -1
    else
      farm-seeds --at "$sha" "$first" "$count" "$out" timelines --timelines 4 --player skilled --ideology "$axis" --json --lean --knobs "$knobs" < /dev/null 2>&1 | tail -1
    fi
  done
done < "$arms"
echo ARMS_DONE "$tag" "$(date +%H:%M:%S)"
