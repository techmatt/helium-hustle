"""238: one trial end to end on the tuning seeds: trial.py's config, singles, the cost fit
(233's rule, calib.py --fit, the start's pair at STARTER_PENALTY), the config at the fitted
costs, then production's mixes; prints each single's B50 at the fitted costs, the mixes'
B50 and the margin of the drawn mix under the best single.

    python experiments/results/238_mixed_fleets/pipeline.py NAME [--seeds N] [--first-seed S]
        [--budgets LO,HI,STEPS] [trial.py's flags ...]
"""

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "out", "238_mixed_fleets")


def take(args, flag, default):
    if flag in args:
        i = args.index(flag)
        v = args[i + 1]
        del args[i:i + 2]
        return v
    return default


def calib(*args):
    res = subprocess.run([sys.executable, os.path.join(HERE, "calib.py"), *args], capture_output=True, text=True, check=True)
    return res.stdout


def main():
    args = sys.argv[1:]
    name = args.pop(0)
    seeds = take(args, "--seeds", "16")
    first = take(args, "--first-seed", "1")
    budgets = take(args, "--budgets", "150,1200,18")
    os.makedirs(OUT, exist_ok=True)
    raw = os.path.join(OUT, f"{name}.json")
    costed = os.path.join(OUT, f"{name}_c.json")
    subprocess.run([sys.executable, os.path.join(HERE, "trial.py"), raw, *args], check=True)
    common = ["--seeds", seeds, "--first-seed", first, "--tag", name]
    out = calib("singles", "--config", raw, *common, "--fit")
    fit = json.loads(next(l for l in out.splitlines() if l.startswith("FIT "))[4:])
    costs = os.path.join(OUT, f"{name}_costs.json")
    with open(costs, "w", encoding="utf-8") as f:
        json.dump(fit, f)
    subprocess.run([sys.executable, os.path.join(HERE, "trial.py"), costed, *args, "--costs", costs], check=True)
    singles = calib("singles", "--config", costed, *common, "--reuse")
    mixes = calib("mixes", "--config", costed, *common, "--only", "drawn_flat,drawn_2200,start", "--no-loo", "--budgets", budgets)
    st = json.loads(next(l for l in singles.splitlines() if l.startswith("JSON "))[5:])
    mx = json.loads(next(l for l in mixes.splitlines() if l.startswith("JSON "))[5:])
    best = min((r for r in st if r["B50"]), key=lambda r: r["B50"])
    print(f"== {name} {' '.join(args)}  costs {json.dumps(fit)}")
    print("\n".join(l for l in singles.splitlines() if not l.startswith("JSON")))
    print("\n".join(l for l in mixes.splitlines() if not l.startswith("JSON")))
    for r in mx:
        if r["B50"]:
            print(f"MARGIN {r['mix']}: {100 * (1 - r['B50'] / best['B50']):+.1f}% under best single {best['type']} ({best['B50'] / 1000:.0f}k)")


if __name__ == "__main__":
    main()
