"""credits.py FILE ...: where the credits went in a full farm read, thousands a timeline, means over timelines 2-4:
every number `ship_funding` holds."""
import json
import sys
from collections import Counter


def flat(x, at=""):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from flat(v, f"{at}.{k}" if at else k)
    elif isinstance(x, (int, float, str)):
        try:
            yield at, float(x)
        except ValueError:
            pass


for f in sys.argv[1:]:
    total, n = Counter(), 0
    for line in open(f, encoding="utf-8"):
        if line.strip():
            r = json.loads(line)
            for x in r.get("career", r)["falls"]:
                if 2 <= x["end"]["number"] <= 4:
                    n += 1
                    for k, v in flat(x["ship_funding"]):
                        total[k] += v
                    total["credits earned"] += float(x["end"]["credits_earned"])
    print(f.replace("\\", "/").split("/")[-1])
    print("  " + " | ".join(f"{k} {v / n / 1000:.0f}k" if v / n > 5000 else f"{k} {v / n:.1f}" for k, v in total.items()))
