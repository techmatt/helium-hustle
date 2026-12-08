#!/bin/sh
# run.sh NAME PROGRAMS_DIR|ref [extra args...]: one read into runs/NAME.log, "DONE" last.
# Runs from the repo root (the binary reads configs/ relative); DIR is under out/296.../
cd "$(dirname "$0")/../.."
o=out/296_hands_free_programs_2
name=$1; dir=$2; shift 2
if [ "$dir" = ref ]; then a="--reference"; else a="--programs $o/$dir"; fi
nice -n 10 $o/bin/hs1.exe handsfree $a "$@" > $o/runs/$name.log 2>&1
echo "DONE $?" >> $o/runs/$name.log
