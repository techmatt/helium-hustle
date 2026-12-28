"""table.py DIR BEFORE AFTER: 541's before/after table, from DIR/<side>.<tier>.jsonl (`timelines --timelines 2 --json`), paired by seed.

First launch: the run day of the first launch in timeline 1's first Act 2 run and in timeline 2's first run
(`market.first_launch[0]`). A change's bracket is its standard error over the pairs.
"""
import json
import sys
from pathlib import Path
from statistics import mean, median, stdev


def careers(p):
    rows = [json.loads(x) for x in p.read_text(encoding="utf-8").splitlines() if x.strip()]
    return {r["seed"]: r["career"] for r in rows}


def reads(c, t):
    f = c["falls"][t]
    days = f["market"]["first_launch"]
    return float(f["end"]["credits_earned"]), float(f["end"]["launches"]), days[0] if days else None


def change(a, b, digits=0):
    d = [y - x for x, y in zip(a, b)]
    return f"{mean(a):,.{digits}f} | {mean(b):,.{digits}f} | {mean(d):+,.{digits}f} ({stdev(d) / len(d) ** 0.5:,.{digits}f}), {mean(d) / mean(a):+.0%}"


root, before, after = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
print("| Tier | Timeline | Measure | Before | After | Change (SE) |\n|---|---|---|---|---|---|")
for tier in ("casual", "medium", "skilled"):
    a, b = (careers(root / f"{s}.{tier}.jsonl") for s in (before, after))
    seeds = sorted(a)
    assert seeds == sorted(b), "sides differ in seeds"
    for t in (0, 1):
        x, y = [reads(a[s], t) for s in seeds], [reads(b[s], t) for s in seeds]
        print(f"| {tier} | {t + 1} | Credits | {change([v[0] for v in x], [v[0] for v in y])} |")
        print(f"| {tier} | {t + 1} | Launches | {change([v[1] for v in x], [v[1] for v in y], 1)} |")
        dx, dy = [v[2] for v in x], [v[2] for v in y]
        never = f" (no launch: {dx.count(None)} before, {dy.count(None)} after)" if None in dx + dy else ""
        pairs = [(p, q) for p, q in zip(dx, dy) if p is not None and q is not None]
        p, q = zip(*pairs)
        print(f"| {tier} | {t + 1} | First run's first launch, day | {change(p, q)}; medians {median(p):g}, {median(q):g}{never} |")
print(f"\nSeeds {seeds[0]}-{seeds[-1]}, {len(seeds)} careers a cell.")
