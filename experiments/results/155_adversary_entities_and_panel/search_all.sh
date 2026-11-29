#!/bin/bash
# 155: every tier re-searched on rules 54 with the settings rules53 recorded; a rebuild
# between tiers, since `search --write` writes the compiled-in file plus its one tier.
# Run from the repo root: bash experiments/results/155_adversary_entities_and_panel/search_all.sh
set -e
B=target/release/hh-sim.exe
build() { nice -n 10 cargo build --release -p hh-sim -j 6 2>&1 | tail -1; }
run() {
  echo "==== $1 $(date +%r)"
  nice -n 10 $B search --tier "$1" --seeds 4 --first-seed 100 --budget "$2" --max-ticks "$3" --start "$4" --threads 6 ${5:+--knobs "$5"} --write 2>&1 | grep -v "^\s*$" | head -60
  build
}
build
run skilled 3000 4000 opening,skilled,matt146
run medium 2000 4000 medium,skilled,hand,matt146
run casual 4000 4000 casual,medium,hand,skilled min_gap=120
for ax in humanist nationalist rationalist; do
  run axis_${ax}_medium 500 4000 medium,hand
  run axis_${ax}_skilled 600 8000 skilled,hand
done
echo "SEARCH_ALL_DONE $(date +%r)"
