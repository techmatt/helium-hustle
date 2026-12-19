"""Paired hands-free readout (406): base file first, then arms.

Per career, from each record's text: the score (first fall's timeline, a career with no win
counting cap+1), waves won, the mean wave-1 ratio and mean credits a run (t2 on), the program
length. Prints each arm's means and its paired delta against the base, with the delta's SE.

    python experiments/results/406_players_catch_up_and_instruction_trial/hf_pair.py BASE.jsonl ARM.jsonl ...
"""

import json
import math
import re
import sys


def read(path):
    out = {}
    for line in open(path, encoding="utf-8"):
        d = json.loads(line)
        t = d["text"]
        m = re.search(r"waves won (\d+) of (\d+); .*?mean wave-1 ratio x([\d.]+);.*?mean credits a run \(t2 on\) (\d+)", t)
        if not m:
            continue
        out[d["seed"]] = {
            "score": float(d["score"]),
            "won": int(m.group(1)),
            "w1": float(m.group(3)),
            "cr": float(m.group(4)),
            "len": d.get("length"),
        }
    return out


def stats(xs):
    n = len(xs)
    if n == 0:
        return 0.0, 0.0
    mu = sum(xs) / n
    var = sum((x - mu) ** 2 for x in xs) / (n - 1) if n > 1 else 0.0
    return mu, math.sqrt(var / n)


def main(paths):
    base = read(paths[0])
    keys = ["score", "won", "w1", "cr"]
    print(f"{'file':40} {'n':>3} " + " ".join(f"{k:>16}" for k in keys) + "  len")
    for p in paths:
        arm = read(p)
        seeds = sorted(set(base) & set(arm))
        cells = []
        for k in keys:
            mu, _ = stats([arm[s][k] for s in seeds])
            if p == paths[0]:
                cells.append(f"{mu:16.3f}")
            else:
                d, se = stats([arm[s][k] - base[s][k] for s in seeds])
                cells.append(f"{mu:.3g} ({d:+.3g} se {se:.2g})".rjust(16))
        ln = next(iter(arm.values()))["len"] if arm else "-"
        ln = re.sub(r"length (\d+) lines.*", r"\1", str(ln))
        print(f"{p.replace(chr(92), '/').split('/')[-1]:40} {len(seeds):3d} " + " ".join(cells) + f"  {ln}")


if __name__ == "__main__":
    main(sys.argv[1:])
