#!/bin/sh
# batch.sh SEEDS TIMELINES SET...: each set in turn on 3 threads, into runs/SET_TAG.log
# (TAG: the seeds with commas dropped); "BATCH DONE" last in runs/batch_<first set>.log.
d="$(dirname "$0")"
seeds=$1; tl=$2; shift 2
tag=$(echo "$seeds" | tr -d ',')
first=$1
for s in "$@"; do
  sh "$d/run.sh" "${s}_$tag" "$s" --seeds "$seeds" --threads 3 --timelines "$tl"
done
echo "BATCH DONE" > "$d/runs/batch_${first}_$tag.log"
