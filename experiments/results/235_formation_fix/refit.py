"""235: refit `warships.mix` (configs/battle.json) by 209's method, on the arrival's three waves.

    python experiments/results/235_formation_fix/refit.py [--budgets LO,HI,STEPS] [--rank R] [--seeds N]
        [--first-seed S] [--max W] [--tag T] [--reuse]

Every count mix of all eight types (each weight 1..W, default 2, in lowest terms) played by
`hh-sim battle arrival` (calib.py's exe: HH_SIM or target/release) as fleets on a geometric
grid of budgets (thousands, default 290..400 in 8 steps). Each mix's strength is B50, the
points (its fleets' actual cost, so ship rounding doesn't favor a mix) at which half the seeds
beat all three waves, as calib.py reads it.

209's rule, with B50 for "wins at equal points": rank by B50; among the mixes within NEAR
(5%, about one grid step) of the best, pick the one firing the most ability kinds at once
(at the grid fleet nearest its B50). Writes <tag>.json beside this file; prints the leaders,
the pick and the current mix's place.
"""

import argparse
import itertools
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import calib  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
NEAR = 1.05


def name_of(mix):
    return " ".join(f"{t[:3]}{w}" for t, w in mix.items())


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--budgets", default="290,400,8")
    p.add_argument("--rank", type=int, default=5)
    p.add_argument("--seeds", type=int, default=16)
    p.add_argument("--first-seed", type=int, default=1)
    p.add_argument("--max", type=int, default=2)
    p.add_argument("--tag", default="refit")
    p.add_argument("--reuse", action="store_true", help="recompute from the last run's saved rows")
    a = p.parse_args()
    costs = calib.costs_from_config()
    with open(os.path.join(calib.ROOT, "configs", "battle.json"), encoding="utf-8") as f:
        current = json.load(f)["warships"]["mix"]
    lo, hi, steps = (int(x) for x in a.budgets.split(","))
    budgets = [b * 1000 for b in calib.grid(lo, hi, steps)]
    mixes = []
    for ws in itertools.product(range(1, a.max + 1), repeat=len(calib.TYPES)):
        g = 0
        for w in ws:
            g = math.gcd(g, w)
        if g == 1:
            mixes.append(dict(zip(calib.TYPES, ws)))
    if current not in mixes:
        mixes.append({t: current.get(t, 0) for t in calib.TYPES})
    fleets = []
    for m in mixes:
        shares = calib.parse_mix("COUNT:" + ",".join(f"{t}={w}" for t, w in m.items()), costs)
        for b in budgets:
            fleets.append({"name": f"{name_of(m)}|{b}", "fleet": calib.fleet_at(shares, b, costs)})
    rows = calib.run(fleets, a, f"{a.tag}_s{a.first_seed}")
    table = []
    for m in mixes:
        mine = [r for r in rows if r["name"].split("|")[0] == name_of(m)]
        mine.sort(key=lambda r: calib.fleet_cost(r["fleet"], costs))
        xs = [calib.fleet_cost(r["fleet"], costs) for r in mine]
        b1, b2, b50 = calib.thresholds(xs, mine)
        near_row = min(mine, key=lambda r: abs(calib.fleet_cost(r["fleet"], costs) - (b50 or xs[-1])))
        table.append({"name": name_of(m), "mix": m, "B1": b1, "B2": b2, "B50": b50,
                      "kinds_at_once": near_row["kinds_at_once"], "current": m == current})
    ranked = sorted(table, key=lambda r: (r["B50"] is None, r["B50"] or 0, -r["kinds_at_once"]))
    best = ranked[0]
    near = [r for r in ranked if r["B50"] is not None and r["B50"] <= best["B50"] * NEAR]
    pick = max(near, key=lambda r: (r["kinds_at_once"], -r["B50"]))
    out = {"budgets": budgets, "rank": a.rank, "seeds": [a.first_seed, a.first_seed + a.seeds - 1],
           "rule": f"least B50; within {NEAR} x the best, the most ability kinds firing at once",
           "pick": pick, "near": len(near), "rows": ranked}
    with open(os.path.join(HERE, f"{a.tag}.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)
    print(f"{len(table)} mixes, budgets {budgets[0] // 1000}k-{budgets[-1] // 1000}k, rank {a.rank}, seeds {a.first_seed}-{a.first_seed + a.seeds - 1}")
    for i, r in enumerate(ranked):
        if i < 15 or r["current"] or r is pick:
            mark = " (current)" if r["current"] else " (pick)" if r is pick else ""
            print(f"  {i + 1:>3}. {r['name']:<40} B50 {calib.fmt(r['B50']):>6} kinds {r['kinds_at_once']:.2f}{mark}")
    print(f"  within {NEAR}x of the best: {len(near)}")
    print(f"pick: {pick['name']} (B50 {calib.fmt(pick['B50'])}, kinds {pick['kinds_at_once']:.2f})")


if __name__ == "__main__":
    sys.exit(main())
