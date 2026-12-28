"""table.py DIR BEFORE AFTER: 542's before/after table, from DIR/<side>.<tier>.jsonl (`timelines
--timelines 4 --json`), paired by seed, timelines 2 to 4.

Strength is wave 1's own record of the fleet (the first arrival wave met); Earth's share is the
yards' ships' part of the ships' strength, ship tech and mix aside. A change's bracket is its standard error over the pairs.
"""
import json
import sys
from pathlib import Path
from statistics import mean, stdev


def careers(p):
    rows = [json.loads(x) for x in p.read_text(encoding="utf-8").splitlines() if x.strip()]
    return {r["seed"]: r.get("career") or r for r in rows}


def bonus(f):
    """The launch bonus at the arrival, as a multiplier (none in the older side's records)."""
    b = f["fleet"].get("launch_bonus")
    return float(b) if b is not None else None


def read(f):
    fl = f["fleet"]
    yard, own = float(fl["units_yard"]), float(fl["units_player"])
    return {
        "Fleet strength at the arrival": float(f["battles"][0]["strength"]) if f["battles"] else float(fl["strength"]),
        "Ships at the arrival": fl["ships"],
        "Waves won": sum(b["outcome"] == "won" for b in f["battles"]),
        "Timelines won": float(f["end"]["outcome"] == "won"),
        "Earth's share of the fleet, %": 100 * yard / (yard + own) if yard + own else 0.0,
        "The player's own ships": fl["own_ships"],
        "Launches": float(f["end"]["launches"]),
        "Intel rank": float(f["end"]["intel_rank"]),
    }


root, before, after = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
print("| Tier | Timeline | Measure | Before | After | Change (SE) |\n|---|---|---|---|---|---|")
for tier in ("casual", "medium", "skilled"):
    a, b = (careers(root / f"{s}.{tier}.jsonl") for s in (before, after))
    seeds = sorted(a)
    assert seeds == sorted(b), "sides differ in seeds"
    for t in (1, 2, 3):
        pairs = [(a[s]["falls"], b[s]["falls"]) for s in seeds]
        # A career that has won a timeline still plays the next ones; one that ended is left out.
        pairs = [(x[t], y[t]) for x, y in pairs if len(x) > t and len(y) > t]
        x, y = [read(p[0]) for p in pairs], [read(p[1]) for p in pairs]
        n = f" (n {len(pairs)})" if len(pairs) < len(seeds) else ""
        for k in x[0]:
            u, v = [r[k] for r in x], [r[k] for r in y]
            d = [q - p for p, q in zip(u, v)]
            g = 2 if k in ("Waves won", "Timelines won", "Intel rank") else 1 if max(map(abs, u + v)) < 100 else 0
            print(f"| {tier} | {t + 1}{n} | {k} | {mean(u):,.{g}f} | {mean(v):,.{g}f} | {mean(d):+,.{g}f} ({stdev(d) / len(d) ** 0.5:,.{g}f}) |")
        got = [bonus(p[1]) for p in pairs]
        mix = [float(p[1]["fleet"]["mix"]) for p in pairs]
        old = [1 + 0.25 * r["Launches"] / (r["Launches"] + 60) for r in x]
        print(f"| {tier} | {t + 1}{n} | Launch bonus on shipyard output | ×{mean(old):.2f}* | ×{mean(got):.2f} | |")
        print(f"| {tier} | {t + 1}{n} | Fleet mix, % | | {100 * mean(mix):.0f} | |")
print(f"\nSeeds {seeds[0]}-{seeds[-1]}, {len(seeds)} careers a cell. * From the launches, each counted full.")
