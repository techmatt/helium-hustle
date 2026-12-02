#!/bin/bash
# 197: every search and held-out read of the write-up, in order (run from the repo root after
# `cargo build --release -p hh-sim`; about 20 minutes on six threads). The searches use seeds
# 1 to 6; every read uses seeds 201 to 208, which no search saw and which were first played
# for this final read (the item's development reads used 101 to 108).
set -u
R=experiments/results/197_skilled_player_search_then_fast_policy
B=./target/release/hh-sim
mkdir -p $R/reads out/keep/197_dumps
# The game's strategies: a new game run by run, then the two checkpoint starts.
$B strategy search new --seeds 6 --first-seed 1 --write > $R/reads/search_career.txt 2>&1
$B strategy search run3_telescope --seeds 6 --first-seed 1 --write > $R/reads/search_run3_telescope.txt 2>&1
$B strategy search qa_voice --seeds 6 --first-seed 1 --write > $R/reads/search_qa_voice.txt 2>&1
# Bar A and bar B's reads: the skilled player, no strategy, and the reference opening.
# (--dump: the reseeded saves, for another build's player from the same starts: old_runs.sh.)
$B strategy read run3_telescope --seeds 8 --first-seed 201 --reference --plain --dump out/keep/197_dumps/run3_telescope > $R/reads/read_run3_telescope.txt 2>&1
$B strategy read new --runs 3 --seeds 8 --first-seed 201 --reference --plain > $R/reads/read_career.txt 2>&1
$B strategy read qa_voice --seeds 8 --first-seed 201 --reference --plain --dump out/keep/197_dumps/qa_voice > $R/reads/read_qa_voice.txt 2>&1
# Bar B(3), the content variant: its own strategies file, never the game's.
V=$R/variant
$B strategy search run3_telescope --content $V --seeds 6 --first-seed 1 --file $R/variant_strategies.json --key run3_telescope --write > $R/reads/search_variant.txt 2>&1
$B strategy read run3_telescope --content $V --seeds 8 --first-seed 201 --file $R/variant_strategies.json --key run3_telescope --reference --plain > $R/reads/read_variant.txt 2>&1
# The game's own run-3 strategy on the variant: what a strategy from other content does.
$B strategy read run3_telescope --content $V --seeds 8 --first-seed 201 > $R/reads/read_variant_games_strategy.txt 2>&1
# Bar C, native: eight three-run careers on one thread.
$B strategy read new --runs 3 --seeds 8 --first-seed 201 --threads 1 > $R/reads/time_career_one_thread.txt 2>&1
# The traces the play advice was written from (one seed each).
$B strategy read new --runs 3 --seeds 1 --first-seed 201 --threads 1 --trace > $R/reads/trace_career.txt 2>&1
$B strategy read run3_telescope --seeds 1 --first-seed 201 --threads 1 --trace > $R/reads/trace_run3_telescope.txt 2>&1
$B strategy read run3_telescope --content $V --file $R/variant_strategies.json --seeds 1 --first-seed 201 --threads 1 --trace > $R/reads/trace_variant.txt 2>&1
$B strategy show > $R/reads/strategies.txt 2>&1
$B strategy show $R/variant_strategies.json > $R/reads/variant_strategies.txt 2>&1
echo REGENERATE_DONE > $R/reads/done.txt
