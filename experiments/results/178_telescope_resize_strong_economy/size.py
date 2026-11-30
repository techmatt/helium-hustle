"""Reads `hh-sim axes --window` outputs: per resource, the median window output and daily
output over the cases, 70% of the median, and the Telescope's sanity floor (178).

usage: python size.py AXES_OUTPUT.txt [AXES_OUTPUT.txt ...]
Each file is one read (e.g. 177's player and 178's on the same seeds); prints one block each.
"""
import re
import statistics
import sys

GOODS = ["credits", "titanium", "circuits", "science", "he3"]
# The floor (Matt, 178): twice the largest cost of each resource among Act 1's other projects
# (content/projects.json: Foundation Grant 4,000 credits and 1,000 titanium; Research
# Archive 1,500 science; AI Consciousness Act 1,000 circuits).
FLOOR = {"credits": 8000, "titanium": 2000, "circuits": 2000, "science": 3000}


def rows(path):
    out = []
    in_table = False
    for line in open(path, encoding="utf-8"):
        if line.startswith("## After rank 5"):
            in_table = True
            continue
        if in_table and line.startswith("## "):
            break
        if not in_table or not line.startswith("| skilled"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells[5] == "not reached":
            continue
        made = [int(x) for x in cells[7:7 + len(GOODS)]]
        daily = [float(x) for x in cells[7 + len(GOODS):7 + 2 * len(GOODS)]]
        out.append({"axis": cells[1], "seed": int(cells[2]), "days": int(cells[4]), "end": cells[5],
                    "capstone": cells[6], "made": dict(zip(GOODS, made)), "daily": dict(zip(GOODS, daily))})
    return out


for path in sys.argv[1:]:
    rs = rows(path)
    print(f"== {path}: {len(rs)} cases")
    days = [r["days"] for r in rs]
    print(f"window days: median {statistics.median(days)}, range {min(days)}-{max(days)}")
    print("| Resource | Median a day | Mean a day | Median window output | 70% of it | Floor | Cost (larger) |")
    print("|---|---|---|---|---|---|---|")
    for g in GOODS:
        d = [r["daily"][g] for r in rs]
        m = [r["made"][g] for r in rs]
        med = statistics.median(m)
        floor = FLOOR.get(g)
        cost = max(round(0.7 * med), floor) if floor else "-"
        print(f"| {g} | {statistics.median(d):.2f} | {statistics.mean(d):.2f} | {med:.0f} | {0.7 * med:.0f} | {floor or '-'} | {cost} |")
    for ax in ["nationalist", "humanist", "rationalist"]:
        a = [r for r in rs if r["axis"] == ax]
        if a:
            per = ", ".join(f"{g} {statistics.median([r['daily'][g] for r in a]):.2f}" for g in GOODS)
            print(f"{ax}: median a day {per}; window days {[r['days'] for r in a]}; capstone {[r['capstone'] for r in a]}")
    print()
