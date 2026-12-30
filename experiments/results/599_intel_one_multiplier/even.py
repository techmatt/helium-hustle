"""599's fight read: where an even fleet wins half its fights, over the wave's shown strength, by wave and intel rank.

    python even.py HH-SIM GAME-CONFIG.json [HH-SIM GAME-CONFIG.json ...]

559's six even fleets (`hh-sim battle even`, sized by combat strength), SEEDS fights a try (default 60),
the same battle seeds for every binary and rank; WORKERS cells side by side (default 6), a thread each. Prints each
cell's mean over the fleets and its spread, and how far the even point is from that binary's own at rank 0.
"""
import json
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
L, H = ("tender", "hornet", "cutter"), ("dreadnought", "ranger", "carrier")
FLEETS = {"12 lights": dict.fromkeys(L, 4), "18 lights": dict.fromkeys(L, 6), "24 lights": dict.fromkeys(L, 8),
          "6 heavies": dict.fromkeys(H, 2), "9 lights, 3 heavies": {**dict.fromkeys(L, 3), **dict.fromkeys(H, 1)},
          "15 lights, 6 heavies": {**dict.fromkeys(L, 5), **dict.fromkeys(H, 2)}}
SEEDS = os.environ.get("SEEDS", "60")
WORKERS = int(os.environ.get("WORKERS", "6"))
RANKS = (0, 2, 4)

args = sys.argv[1:]
sides = list(zip(args[::2], args[1::2]))
with tempfile.TemporaryDirectory(dir=ROOT / "out") as tmp, ThreadPoolExecutor(WORKERS) as pool:
    def cell(job):
        (exe, config), wave, rank, (name, fleet) = job
        f = Path(tmp) / f"{abs(hash((exe, config, wave, rank, name)))}.json"
        f.write_text(json.dumps([{"name": name, "fleet": fleet}]), encoding="utf-8")
        run = subprocess.run([os.path.abspath(exe), "battle", "even", "--fleets", str(f), "--wave", str(wave), "--rank", str(rank),
                              "--game-config", os.path.abspath(config), "--seeds", SEEDS, "--threads", "1", "--json"],
                             capture_output=True, text=True, cwd=ROOT)
        if run.returncode:
            raise SystemExit(run.stderr)
        return json.loads(run.stdout)[0]

    jobs = [(s, w, r, f) for s in sides for w in (1, 2, 3) for r in RANKS for f in FLEETS.items()]
    got = list(pool.map(cell, jobs))

i = 0
for exe, config in sides:
    print(Path(exe).stem, config)
    for wave in (1, 2, 3):
        first = None
        for rank in RANKS:
            rows = got[i:i + len(FLEETS)]
            i += len(FLEETS)
            at = [r["even"] / r["wave"] for r in rows]
            mean = sum(at) / len(at)
            first = first or mean
            print(f"  wave {wave} rank {rank}: shows {rows[0]['wave']:6.1f}, even at {mean:.3f} of it "
                  f"({min(at):.2f} to {max(at):.2f}), {100 * (mean / first - 1):+.1f}% from rank 0")
