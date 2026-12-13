#!/bin/sh
# 342: one side of a fresh paired read: the hands-free set and skilled, 24 careers x 8 timelines.
#   sh experiments/results/342_counter_refit_for_swarm_headroom/fresh.sh FIRST TAG [--at COMMIT]
# Output out/342_.../TAG_hf.jsonl and TAG_sk.jsonl.
O=out/342_counter_refit_for_swarm_headroom
FIRST=$1; TAG=$2; shift 2
farm-seeds "$@" --shard-seeds 3 $FIRST 24 $O/${TAG}_hf.jsonl handsfree --timelines 8 && echo "SIDE_DONE ${TAG}_hf" || echo "SIDE_FAILED ${TAG}_hf"
farm-seeds "$@" --shard-seeds 3 $FIRST 24 $O/${TAG}_sk.jsonl timelines --timelines 8 --json --player skilled && echo "SIDE_DONE ${TAG}_sk" || echo "SIDE_FAILED ${TAG}_sk"
echo FRESH_DONE
