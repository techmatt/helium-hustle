"""ends.py FILE ...: how each timeline ends in a farm read, a line a file and timeline: the outcome's counts, runs, run days,
calendar days, launches, credits earned and the fleet, by whether the timeline before was won."""
import json
import sys
from collections import Counter, defaultdict


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return 0.0


for f in sys.argv[1:]:
    print(f.replace("\\", "/").split("/")[-1])
    by = defaultdict(list)
    for line in open(f, encoding="utf-8"):
        if not line.strip():
            continue
        r = json.loads(line)
        falls = r.get("career", r)["falls"]
        won = False
        for x in falls:
            e = x["end"]
            by[(e["number"], won)].append(x)
            won = won or e["outcome"] == "won"
    for (n, won), xs in sorted(by.items()):
        k = len(xs)
        mean = lambda key: sum(num(x["end"].get(key)) for x in xs) / k
        out = dict(Counter(x["end"]["outcome"] for x in xs))
        keys = [q for q in xs[0]["end"] if q not in ("outcome", "number") and not isinstance(xs[0]["end"][q], (dict, list, str))]
        show = " ".join(f"{q} {mean(q):.0f}" for q in keys)
        print(f"  t{n} {'after a win' if won else 'no win yet '} n={k} {out} {show} fleet {mean('fleet_strength'):.0f}")
