"""ships.py FILE ... [--t]: what a full farm read's fleets are made of, a line a file (or a timeline with --t), means over
timelines 2-4: ships built, credits paid by project, goods paid, Earth Tech rows reached, buildings bought a run,
launches, launch pay a unit, credits left unspent as each run ends."""
import json
import sys
from collections import Counter


def rows(p):
    for l in open(p, encoding="utf-8"):
        if l.strip():
            r = json.loads(l)
            yield r.get("career", r)


def show(name, fs):
    n = len(fs)
    if not n:
        return
    built, credit, goods, track, spent, src = (Counter() for _ in range(6))
    runs = sum(f["runs"] for f in fs)
    for f in fs:
        s = f.get("ship_funding", {})
        for k, v in s.get("built", {}).items():
            built[k.removeprefix("ship_")] += v / n
        for k, v in s.get("credits_to", {}).items():
            credit[k.removeprefix("ship_")] += float(v) / n / 1000
        for k, v in s.get("paid", {}).items():
            goods[k] += float(v) / n
        for t in f["earth_tech"]["tracks"]:
            track[t[0]] += t[1] / n
        for k, v in f.get("spent", {}).items():
            if isinstance(v, dict):
                spent[k] += v.get("copies", 0) / runs
        for k, v in f.get("market", {}).get("by_source", {}).items():
            src[k] += float(v) / n / 1000
    r = lambda c, d=1, m=14: ", ".join(f"{k} {round(v, d):g}" for k, v in c.most_common(m) if round(v, d))
    fleet = sum(float(f["end"]["fleet_strength"]) for f in fs) / n
    print(f"{name}: fleet {fleet:.0f}, launches {sum(float(f['end']['launches']) for f in fs) / n:.0f}")
    print(f"   built {r(built)} | credits k {r(credit, 0)}")
    print(f"   goods {r(goods, 0)} | rows {r(track)} | from {r(src, 0)}")
    print(f"   copies a run {r(spent, 1, 24)}")


def main():
    for p in [a for a in sys.argv[1:] if not a.startswith("--")]:
        name = p.replace("\\", "/").split("/")[-1].removesuffix(".jsonl")
        falls = [x for c in rows(p) for x in c["falls"]]
        for t in ((2,), (3,), (4,)) if "--t" in sys.argv else ((2, 3, 4),):
            show(name + (f" t{t[0]}" if len(t) == 1 else ""), [f for f in falls if f["end"].get("number") in t])


main()
