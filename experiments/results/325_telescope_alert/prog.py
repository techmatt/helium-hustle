"""325's read of an `hh-sim timelines --json` farm: each career's first mothership fall (the
timeline whose arrival is won), its median, and when the Deep Space Telescope was rebuilt in
each timeline (the `project:deep_space_telescope` entry of a fall's `done`, by year; timeline 1's
stands from the reveal, 2120).

usage: python prog.py FILE [FILE...]
"""
import collections
import json
import statistics
import sys


def median(xs):
    return statistics.median(xs) if xs else None


for path in sys.argv[1:]:
    rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
    print(f"== {path}: {len(rows)} careers, agent {rows[0]['career']['agent'] if rows else '?'}")
    first_w1, first_boss = [], []
    per_tl = collections.defaultdict(list)
    tel = collections.defaultdict(list)  # timeline -> rebuild years (None: never)
    for r in rows:
        c = r["career"]
        fw1 = fb = None
        for f in c["falls"]:
            e = f["end"]
            n = e["number"]
            won = [b["wave"] for b in e["battles"] if b["outcome"] == "won"]
            best = max(won) if won else 0
            per_tl[n].append((best, len(e["fleet"]), float(e["fleet_strength"]), e["outcome"]))
            if best >= 1 and fw1 is None:
                fw1 = n
            if e["outcome"] == "won" and fb is None:
                fb = n
            y = next((yr for k, yr in f["done"] if k == "project:deep_space_telescope"), None)
            tel[n].append(y)
        first_w1.append(fw1)
        first_boss.append(fb)
    print("first wave-1 win timeline:", first_w1)
    print("first mothership fall timeline:", first_boss)
    known = [x for x in first_boss if x is not None]
    print(
        f"median first mothership fall: {median(known)} ({len(known)}/{len(first_boss)} careers fell it;"
        f" never counted as past the last timeline: {median([x if x is not None else 99 for x in first_boss])})"
    )
    print("tl  n  w1won w2won w3won  ships  strength  telescope: built/n, median year, median years from start")
    for n in sorted(per_tl):
        v = per_tl[n]
        k = len(v)
        w = [sum(1 for x in v if x[0] >= i) for i in (1, 2, 3)]
        ys = [y for y in tel[n] if y is not None]
        start = 2120 if n == 1 else 2100
        my = median(ys)
        print(
            f"{n:2d} {k:2d}  {w[0]:4d} {w[1]:5d} {w[2]:5d}  {sum(x[1] for x in v)/k:5.1f}  {sum(x[2] for x in v)/k:8.1f}"
            f"  {len(ys):2d}/{k}  {my}  {None if my is None else my - start}"
        )
