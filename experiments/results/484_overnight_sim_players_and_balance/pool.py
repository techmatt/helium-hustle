"""pool.py BASE1,BASE2 ARM1,ARM2 : one arm read on several seed ranges, pooled: fleet, wins and credits, paired by seed."""
import json
import math
import sys


def load(ps):
    d = {}
    for p in ps.split(","):
        for l in open(p, encoding="utf-8"):
            r = json.loads(l)
            ends = [x["end"] for x in r.get("career", r)["falls"] if x["end"]["number"] >= 2]
            f = lambda k: sum(float(e[k]) for e in ends) / len(ends)
            d[r["seed"]] = (f("fleet_strength"), f("credits_earned") / 1000, sum(e["outcome"] == "won" for e in ends))
    return d


b, a = load(sys.argv[1]), load(sys.argv[2])
k = sorted(set(a) & set(b))
for i, name in enumerate(("fleet", "credits k", "won")):
    v = [a[s][i] - b[s][i] for s in k]
    m = sum(v) / len(v)
    se = math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1) / len(v))
    print(f"{name:10} n{len(k)} base {sum(b[s][i] for s in k) / len(k):8.1f} arm {sum(a[s][i] for s in k) / len(k):8.1f} diff {m:+8.1f} se {se:.1f}")
