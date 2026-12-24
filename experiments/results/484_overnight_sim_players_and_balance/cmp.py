"""cmp.py BASE FILE... : paired by seed: fleet, won, credits a timeline (TL2-4), difference and SE against BASE."""
import json
import math
import sys


def f(x):
    return float(str(x).replace(",", ""))


def load(p):
    d = {}
    for l in open(p, encoding="utf-8"):
        r = json.loads(l)
        c = r.get("career", r)
        ends = [x["end"] for x in c["falls"]]
        t = [e for e in ends if e["number"] >= 2]
        t1 = [e for e in ends if e["number"] == 1]
        n = max(1, len(t))
        won = sum(1 for e in t if e["outcome"] == "won")
        d[r["seed"]] = (sum(f(e["fleet_strength"]) for e in t) / n, won, sum(f(e["credits_earned"]) for e in t) / n,
                        f(t1[0]["fleet_strength"]) if t1 else 0.0)
    return d


def stat(v):
    m = sum(v) / len(v)
    return m, math.sqrt(sum((x - m) ** 2 for x in v) / max(1, len(v) - 1) / len(v))


b = load(sys.argv[1])
for p in sys.argv[1:]:
    d = load(p)
    k = sorted(set(d) & set(b))
    m, _ = stat([d[i][0] for i in k])
    dm, ds = stat([d[i][0] - b[i][0] for i in k])
    c, _ = stat([d[i][2] for i in k])
    cm, cs = stat([d[i][2] - b[i][2] for i in k])
    w, _ = stat([d[i][1] for i in k])
    t1, _ = stat([d[i][3] for i in k])
    print(f"{p.replace(chr(92), '/').split('/')[-1]:30} n{len(k)} fleet {m:6.1f} ({dm:+6.1f} se {ds:4.1f}) won {w:.2f} cr {c/1000:6.0f}k ({cm/1000:+6.0f} se {cs/1000:4.0f}) t1 {t1:.0f}")
