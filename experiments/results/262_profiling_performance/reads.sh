#!/usr/bin/env bash
# 262's timing reads: one side (an hh-sim exe) and a tag. Run from the repo root:
#   bash experiments/results/262_profiling_performance/reads.sh out/262_profiling_performance/base/hh-sim.exe base
# Outputs go to out/262_profiling_performance/<read>_<tag>.txt, times to times_<tag>.txt.
# Single thread everywhere; seeds 4031-4050 (docs/seeds.md).
set -u
B="$1"; T="$2"
O=out/262_profiling_performance
R=experiments/results/262_profiling_performance
mkdir -p "$O"
now() { date +%s.%N; }
t() { # name, command...
  local name="$1"; shift
  local s; s=$(now)
  "$@" > "$O/${name}_$T.txt"
  local e; e=$(now)
  printf '%s %.2f\n' "$name" "$(echo "$e - $s" | bc -l 2>/dev/null || python -c "print($e-$s)")" | tee -a "$O/times_$T.txt"
}
echo "== $T $(date +%H:%M)" >> "$O/times_$T.txt"
"$B" speed | tee -a "$O/times_$T.txt"
t timelines "$B" timelines --seed 4031 --timelines 3
t career "$B" trace --agents skilled --first-seed 4033 --retirements 20
t generalist "$B" generalist --seeds 4 --first-seed 4036 --threads 1
t axes "$B" axes --skills skilled --first-seed 4034 --threads 1
t arr200 "$B" battle arrival --fleets $R/fleets200.json --rank 3 --seeds 16 --first-seed 4035 --threads 1 --per-wave
t arr1000 "$B" battle arrival --fleets $R/fleets1000.json --rank 25 --seeds 16 --first-seed 4035 --threads 1 --per-wave
t sweep "$B" battle sweep --industry 10.5 --days 10950 --seeds 16 --first-seed 4035 --threads 1
t play "$B" battle play --industry 10.5 --days 10950 --seed 4032 --json
