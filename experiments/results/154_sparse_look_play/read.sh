#!/bin/sh
# Run-1 tables (hh-sim search --agent) for the tiers on a seed set.
# Usage: read.sh BIN "SEEDS" "SPEC..."   (run from the tree BIN was built from)
# e.g. read.sh target/release/hh-sim.exe "0 3172 3173" "author author:plan=medium author:min_gap=120,plan=casual"
BIN=$1
SEEDS=$2
SPECS=$3
for spec in $SPECS; do
  echo "== $spec"
  for s in $SEEDS; do
    "$BIN" search --tier casual --agent "$spec" --seeds 1 --first-seed "$s" 2>&1 | grep "^| $s "
  done
done
