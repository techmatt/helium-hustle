"""Paired first-fall read: mean first fall (never = 9) of each file and its paired difference
against the first file, with SE, plus achievements of interest.

usage: python pair.py BASE FILE [FILE...]
"""
import math
import sys

from ana import read

ACH = ["deep_thought", "full_mind", "iron_wall", "overwhelming_force", "full_roster"]


def firsts(path):
    o = read(path)
    return [x if x is not None else 9 for x in o["first"]], o


base, bo = firsts(sys.argv[1])
for p in sys.argv[1:]:
    xs, o = firsts(p)
    n = min(len(xs), len(base))
    d = [xs[i] - base[i] for i in range(n)]
    m = sum(d) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(n - 1, 1))
    a = " ".join(f"{k}={o['ach'].get(k, 0)}" for k in ACH)
    print(f"{p:22s} fell {o['fallers']:2d}/{o['n']} mean {sum(xs)/len(xs):.2f}  vs base {m:+.2f} (SE {sd/math.sqrt(n):.2f})  {a}")
