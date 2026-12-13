#!/bin/sh
# 342: farm the hands-free set on one seed range under each arm, one job at a time.
#   sh experiments/results/342_counter_refit_for_swarm_headroom/farm_arms.sh FIRST COUNT TAG ARM...
# ARM: a file under this folder's farm/ (without .json). Output out/342_.../TAG_ARM_hf.jsonl.
O=out/342_counter_refit_for_swarm_headroom
F=experiments/results/342_counter_refit_for_swarm_headroom/farm
FIRST=$1; N=$2; TAG=$3; shift 3
for A in "$@"; do
  farm-seeds --shard-seeds 3 $FIRST $N $O/${TAG}_${A}_hf.jsonl handsfree --timelines 8 --battle-config $F/$A.json \
    && echo "ARM_DONE $A" || echo "ARM_FAILED $A"
done
echo FARM_ARMS_DONE
