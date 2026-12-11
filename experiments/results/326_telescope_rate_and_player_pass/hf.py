"""Hands-free farm lines: first mothership fall (the `score`, `cap` = never) per seed, the
paired mean (never = 9) against the first file, and timelines past 1 whose done list holds
the Telescope.

usage: python hf.py BASE FILE [FILE...]
"""
import json
import math
import re
import statistics
import sys


def read(path):
    rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
    rows.sort(key=lambda r: r["seed"])
    first = [r["score"] if r["score"] < r["cap"] else None for r in rows]
    tel = sum(1 for r in rows for l in r["text"].split("\n")
              if re.match(r"t([2-9]|1\d) ", l) and "qdeep_space_telescope" not in l and "deep_space_telescope" in l)
    tl = sum(1 for r in rows for l in r["text"].split("\n") if re.match(r"t([2-9]|1\d) ", l))
    return first, tel, tl


base, _, _ = read(sys.argv[1])
for p in sys.argv[1:]:
    first, tel, tl = read(p)
    xs = [x if x is not None else 9 for x in first]
    b = [x if x is not None else 9 for x in base]
    d = [x - y for x, y in zip(xs, b)]
    m = sum(d) / len(d)
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(len(d) - 1, 1))
    fallers = [x for x in first if x is not None]
    print(f"{p:20s} fell {len(fallers):2d}/{len(first)} med(fallers) {statistics.median(fallers) if fallers else None}"
          f" mean {sum(xs)/len(xs):.2f} vs base {m:+.2f} (SE {sd/math.sqrt(len(d)):.2f}) telescope tl {tel}/{tl}  {first}")
