#!/bin/bash
# 197: another build's skilled player from a start's reseeded saves (strategy read --dump),
# six at a time. The other build: `python scripts/baseline.py <rev>` (docs/experiments.md);
# for the content variant, a copy of it with variant/*.json laid over its content/ and
# rebuilt with its own CARGO_TARGET_DIR.
# usage: old_runs.sh BASELINE_ROOT DUMP_DIR ID DAYS OUT_DIR [PROJECT]
# (seeds 201..208, or the space-separated list in $SEEDS)
set -u
ROOT=$1
DUMP=$(cd "$2" && (pwd -W 2>/dev/null || pwd))
ID=$3
DAYS=$4
OUT=$(mkdir -p "$5" && cd "$5" && (pwd -W 2>/dev/null || pwd))
P=${6:-}
SEEDS=${SEEDS:-201 202 203 204 205 206 207 208}
ARG=""
NAME=$ID
if [ -n "$P" ]; then
  ARG="--project $P"
  NAME=${ID}_$P
fi
cd "$ROOT" || exit 1
printf '%s\n' $SEEDS | xargs -P 6 -I{} sh -c "./hh-sim.exe checkpoints vs ${ID}_{} --dir '$DUMP' --days $DAYS --every 10 $ARG > '$OUT/${NAME}_{}.txt' 2>&1"
echo OLD_RUNS_DONE > "$OUT/${NAME}.done"
