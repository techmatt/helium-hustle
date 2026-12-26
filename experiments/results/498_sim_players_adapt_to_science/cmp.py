"""cmp.py BASE.jsonl ARM.jsonl ... : each arm against BASE on the seeds both have, timelines 2-4.
A seed's figure is its mean over the timelines; the SE is over seeds. Prints the fleet strength
held at the arrival (the tier measure), its paired difference by timeline, credits and run days.
--from N: only seeds N on. --to N: only seeds up to N."""
import json
import sys
from statistics import mean, stdev


def careers(p, lo, hi):
    out = {}
    for l in open(p, encoding="utf-8"):
        if not l.strip():
            continue
        r = json.loads(l)
        c = r.get("career", r)
        s = int(r.get("seed", c.get("seed")))
        if lo <= s <= hi:
            out[s] = [x for x in c["falls"]]
    # (A career that stalled before timeline 4 has no mean.)
    short = [s for s, f in out.items() if len(f) < 4]
    if short:
        print(f"  left out, not all of timelines 2-4 played: {short} in {p}")
    return {s: f for s, f in out.items() if s not in short}


def of(fs, key, ts=(2, 3, 4)):
    xs = [x for x in fs if x["end"]["number"] in ts]
    if key == "days":
        d = [r["days"] for x in xs for r in x["end"].get("chronicle", {}).get("runs", [])[:-1]]
        return mean(d) if d else 0.0
    return mean(float(x["end"][key]) for x in xs)


def diff(a, b, key, ts=(2, 3, 4)):
    ss = sorted(set(a) & set(b))
    d = [of(b[s], key, ts) - of(a[s], key, ts) for s in ss]
    return mean(d), (stdev(d) / len(d) ** 0.5 if len(d) > 1 else 0.0), sum(x > 0 for x in d), len(d)


def main():
    a, lo, hi = [], 0, 10**9
    it = iter(sys.argv[1:])
    for x in it:
        if x == "--from":
            lo = int(next(it))
        elif x == "--to":
            hi = int(next(it))
        else:
            a.append(x)
    base = careers(a[0], lo, hi)
    name = lambda p: p.replace("\\", "/").split("/")[-1].removesuffix(".jsonl")
    print(f"{name(a[0]):34} fleet {mean(of(f, 'fleet_strength') for f in base.values()):5.0f}  credits {mean(of(f, 'credits_earned') for f in base.values()) / 1000:5.0f}k  run days {mean(of(f, 'days') for f in base.values()):5.0f}  ({len(base)} seeds)")
    for p in a[1:]:
        c = careers(p, lo, hi)
        d, se, up, n = diff(base, c, "fleet_strength")
        t = " ".join(f"t{k} {diff(base, c, 'fleet_strength', (k,))[0]:+5.0f}" for k in (2, 3, 4))
        cr, cse, _, _ = diff(base, c, "credits_earned")
        dy, dse, _, _ = diff(base, c, "days")
        print(f"{name(p):34} fleet {d:+5.0f} (SE {se:3.0f}) {up:2}/{n} up | {t} | credits {cr / 1000:+5.0f}k (SE {cse / 1000:3.0f}) | run days {dy:+5.0f} (SE {dse:3.0f})")


main()
