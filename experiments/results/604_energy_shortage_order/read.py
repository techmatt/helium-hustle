"""604's tables that scripts/farm_pair.py doesn't print, from the farmed files.

    python read.py career BASE.jsonl NEW.jsonl [NAME]   days short by building, science, materials into ships
    python read.py act1 BASE.jsonl NEW.jsonl            Act 1 by tier: days short, the Telescope, the quests before it

career reads `timelines --json`, act1 `generalist --tiers skilled,medium,casual`; both paired by seed.
Each cell: base's mean → new's (the paired difference, its SE), a star past 3 SE.
"""

import json
import sys
from pathlib import Path
from statistics import mean, median, stdev

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
TIERS = ["skilled", "medium", "casual"]


def lines(path):
    text = Path(path).read_text(encoding="utf-8")
    return {x["seed"]: x for x in map(json.loads, filter(None, text.splitlines()))}


def change(a, b):
    d = [y - x for x, y in zip(a, b)]
    se = stdev(d) / len(d) ** 0.5
    star = " *" if abs(mean(d)) > 3 * se and any(d) else ""
    n = 0 if max(mean(a), mean(b)) >= 100 else 1
    return f"{mean(a):,.{n}f} → {mean(b):,.{n}f} ({mean(d):+,.{n}f}, {se:.{n}f}){star}"


def shorts(name, base, new):
    """Days short in all, then each building's over half a day on either side."""
    print(f"| {name} | any building short | " + change([x["days"] for x in base], [x["days"] for x in new]) + " |")
    for b in sorted({k for x in base + new for k in x["by_building"]}):
        a, c = ([x["by_building"].get(b, 0) for x in side] for side in (base, new))
        if max(mean(a), mean(c)) >= 0.5:
            print(f"| {name} | {b} | " + change(a, c) + " |")


def career(base, new, name=""):
    falls = lambda side, i: [(side[s].get("career") or side[s])["falls"][i] for s in sorted(base)]
    print("| Timeline | Measure | base → new |\n|---|---|---|")
    count = min(len((x.get("career") or x)["falls"]) for x in [*base.values(), *new.values()])
    for i in range(count):
        a, b = falls(base, i), falls(new, i)
        label = f"{name} {i + 1}".strip()
        shorts(label, [x["short_days"] for x in a], [x["short_days"] for x in b])
        science = lambda side: [sum(float(x["science"][k]) for k in ("labs", "theorized", "bought", "other")) for x in side]
        print(f"| {label} | science made | {change(science(a), science(b))} |")
        for k in ("circuits", "titanium", "propellant", "credits"):
            paid = lambda side: [float(x["ship_funding"]["paid"].get(k, 0)) for x in side]
            if any(paid(a)):
                print(f"| {label} | {k} into ships | {change(paid(a), paid(b))} |")


def act1(base, new):
    seeds = sorted(base)
    print("| Tier | Measure | base → new |\n|---|---|---|")
    for i, t in enumerate(TIERS):
        at = lambda side: [side[s]["act1"][i]["short_days"] for s in seeds]
        shorts(t, at(base), at(new))
    quests = len(base[seeds[0]]["act1"][0]["done"])
    print("\n| Tier | Telescope finished | Career day | Median day | Careers later / same / earlier | Earlier quests moved past 3 SE |")
    print("|---|---|---|---|---|---|")
    for i, t in enumerate(TIERS):
        done = lambda side, q: {s: side[s]["act1"][i]["done"][q][2] for s in seeds if side[s]["act1"][i]["done"][q]}
        a, b = done(base, -1), done(new, -1)
        both = sorted(set(a) & set(b))
        later, same = sum(b[s] > a[s] for s in both), sum(b[s] == a[s] for s in both)
        moved = []
        for q in range(quests - 1):
            x, y = done(base, q), done(new, q)
            pair = sorted(set(x) & set(y))
            cell = change([x[s] for s in pair], [y[s] for s in pair])
            if cell.endswith("*"):
                moved.append(f"1.{q + 1}: {cell}")
        print(f"| {t} | {len(a)} → {len(b)} of {len(seeds)} | {change([a[s] for s in both], [b[s] for s in both])} | "
              f"{median(a[s] for s in both):,.0f} → {median(b[s] for s in both):,.0f} | "
              f"{later} / {same} / {len(both) - later - same} | {'; '.join(moved) or 'none'} |")


if __name__ == "__main__":
    kind, a, b, *rest = sys.argv[1:]
    {"career": career, "act1": act1}[kind](lines(a), lines(b), *rest)
