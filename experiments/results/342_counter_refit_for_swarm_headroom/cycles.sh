#!/bin/sh
# 342: several cycle.py candidates in a row (one cargo-free job at 6 threads), each line
# appended to out/342_.../cycles.txt.
#   sh experiments/results/342_counter_refit_for_swarm_headroom/cycles.sh SCALES BASE TABLE...
O=out/342_counter_refit_for_swarm_headroom
S=$1; B=$2; shift 2
for T in "$@"; do
  nice -n 10 python experiments/results/342_counter_refit_for_swarm_headroom/cycle.py $B $T $T --scales $S >> $O/cycles.txt 2>&1 || echo "$T failed" >> $O/cycles.txt
done
echo CYCLES_DONE >> $O/cycles.txt
