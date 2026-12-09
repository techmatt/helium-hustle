#!/usr/bin/env bash
# 305's final before/after reads: base (main d2d9fe5) and new, interleaved, one thread unless
# named. Outputs in out/305_sim_speed/final/.
set -u
B=out/305_sim_speed/bin
O=out/305_sim_speed/final
mkdir -p "$O"
bench() { # name rounds args...
  local name="$1" rounds="$2"; shift 2
  echo "== $name $(date +%-I:%M%P)" | tee -a "$O/all.txt"
  python out/305_sim_speed/bench.py "$rounds" base=$B/base.exe,new=$B/new.exe -- "$@" 2>&1 | tee "$O/$name.txt" | tee -a "$O/all.txt"
  cp out/305_sim_speed/bench/base.txt "$O/${name}_base.out"
  cp out/305_sim_speed/bench/new.txt "$O/${name}_new.out"
}
bench program 3 handsfree --seed 1 --timelines 3 --threads 1
bench generalist 3 handsfree --seed 1 --timelines 3 --threads 1 --reference
bench arrival 3 battle arrival --fleets experiments/results/262_profiling_performance/fleets1000.json --rank 25 --seeds 16 --first-seed 4035 --threads 1 --per-wave
bench timelines 3 timelines --seed 4031 --timelines 3
bench batch_programs 2 handsfree --seeds 1,2,3,4,5,6 --timelines 8 --threads 3
bench batch_reference 2 handsfree --seeds 1,2,3,4,5,6 --timelines 8 --threads 3 --reference
for s in base new; do echo "== speed $s" >> "$O/all.txt"; $B/$s.exe speed >> "$O/all.txt" 2>&1; done
echo FINALDONE | tee -a "$O/all.txt"
