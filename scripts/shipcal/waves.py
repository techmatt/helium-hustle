"""Per-wave table from a singles run's saved rows (238's waves.py): for each single type, the
points it needs to beat wave 1, waves 1-2 and all three (B1, B2, B50) over the mean type's,
so a type's worst wave shows as its highest ratio; and the swarm types its counters are low on.

    python scripts/shipcal/waves.py ROWS.json [--config F]

ROWS.json: calib.py singles' `rows_singles_*.json` (in its `--out`).
"""

import argparse
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import calib  # noqa: E402


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("rows")
    p.add_argument("--config")
    a = p.parse_args()
    with open(a.config or os.path.join(ROOT, "configs", "battle.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    costs = {s["id"]: float(s["cost"]) for s in cfg["ships"]}
    with open(a.rows, encoding="utf-8") as f:
        rows = json.load(f)
    table = {}
    for t in calib.TYPES:
        mine = [r for r in rows if r["name"].split(":")[0] == t]
        ns = calib.thresholds([r["ships"] for r in mine], mine)
        table[t] = [n and n * costs[t] for n in ns]
    # A type beyond the grid (None) is left out of the mean and reads as worst there.
    means = []
    for k in range(3):
        known = [v[k] for v in table.values() if v[k]]
        means.append(sum(known) / len(known))
    print(f"{'type':<12}{'B1/mean':>9}{'B2/mean':>9}{'B50/mean':>9}  worst      low counters on")
    for t, v in table.items():
        rel = [v[k] / means[k] if v[k] else float("inf") for k in range(3)]
        worst = ["wave 1", "waves 1-2", "all three"][max(range(3), key=lambda k: rel[k])]
        low = [e for e, f in cfg["counters"]["table"][t].items() if float(f) < 1]
        print(f"{t:<12}{rel[0]:>9.2f}{rel[1]:>9.2f}{rel[2]:>9.2f}  {worst:<10} {', '.join(low)}")


if __name__ == "__main__":
    main()
