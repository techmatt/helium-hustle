"""Sweep Earth industry's X (industry_base) and Y (industry_growth): one read.sh per pair."""
import json
import subprocess
import sys

ROOT = "C:/Code/helium-hustle-worktrees/helium-hustle/255_track_scale_earth_industry"
OUT = ROOT + "/out/255_track_scale_earth_industry"
EXE = OUT + "/hh-sim-cal.exe"
SEEDS = sys.argv[1]
PAIRS = [p.split(":") for p in sys.argv[2].split(",")]
TAG = sys.argv[3] if len(sys.argv) > 3 else "sw"
base = json.load(open(ROOT + "/configs/baseline.json", encoding="utf-8"))
for x, y in PAIRS:
    c = json.loads(json.dumps(base))
    c["modules"]["scouts"]["params"]["industry_base"] = x
    c["modules"]["scouts"]["params"]["industry_growth"] = y
    cfg = f"{OUT}/cfg_{x}_{y}.json"
    json.dump(c, open(cfg, "w", encoding="utf-8"), indent=2)
    d = f"{OUT}/{TAG}_{x}_{y}"
    subprocess.run(["sh", ROOT + "/experiments/results/255_track_scale_earth_industry/read.sh", EXE, d, cfg, SEEDS], check=True)
    t = subprocess.run(["python", ROOT + "/experiments/results/255_track_scale_earth_industry/tally.py", d], capture_output=True, text=True).stdout
    open(d + ".md", "w", encoding="utf-8").write(t)
    print(f"== X {x} Y {y}")
    print(t.split("\n\n")[-1], flush=True)
print("SWEEP-DONE")
