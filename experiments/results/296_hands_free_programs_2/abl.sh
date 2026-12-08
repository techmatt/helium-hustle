#!/bin/sh
# abl.sh LIST SEEDS: each line of LIST is "NAME SET [extra args...]", run in turn on 3 threads,
# 8 timelines, into runs/abl_NAME.log; "ABL DONE" into runs/abl_done_<LIST's stem>.log last.
d="$(dirname "$0")"
list=$1; seeds=$2
while read -r name set extra; do
  [ -z "$name" ] && continue
  sh "$d/run.sh" "abl_$name" "$set" --seeds "$seeds" --threads 3 --timelines 8 $extra
done < "$d/$list"
echo "ABL DONE" > "$d/runs/abl_done_$(basename "$list" .txt).log"
