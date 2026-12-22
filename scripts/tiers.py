"""python scripts/tiers.py BASE.jsonl ARM.jsonl [ARM.jsonl ...]

A paired read of sim players. The measure (433): each seed's mean `end.fleet_strength` (the fleet held at the arrival) over
timelines 2-4, then each arm's paired difference from BASE over the seeds both hold, with its
SE. Also, as readouts: the player-made part, the player's own ships, the timelines won
(of 2-4) and the credits earned a timeline. The files are farm reads of
`timelines --timelines 4 --player P --ideology A --json --lean` (docs/experiments-costs.md,
*A tier's fleet*: the farm command and its cost).
"""
import json
import math
import sys


def num(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return 0.0


def load(path):
    rows = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            rec = json.loads(line)
            career = rec.get("career", rec)
            falls = career.get("falls", [])
            sel = [x for x in falls if 2 <= x["end"].get("number", 0) <= 4]
            if not sel:
                continue
            n = len(sel)
            rows[rec["seed"]] = {
                "fleet": sum(num(x["end"]["fleet_strength"]) for x in sel) / n,
                "player": sum(num(x["fleet"]["player_made"]) for x in sel) / n,
                "own": sum(x["fleet"].get("own_ships", 0) for x in sel) / n,
                "won": sum(1 for x in sel if x["end"]["outcome"] == "won"),
                "credits": sum(num(x["end"]["credits_earned"]) for x in sel) / n,
                "n": n,
            }
    return rows


def stats(xs):
    n = len(xs)
    m = sum(xs) / n
    if n < 2:
        return m, 0.0
    var = sum((x - m) ** 2 for x in xs) / (n - 1)
    return m, math.sqrt(var / n)


def main():
    files = sys.argv[1:]
    if len(files) < 2 or files[0] in ("-h", "--help"):
        sys.exit(__doc__)
    base = load(files[0])
    keys = ["fleet", "player", "own", "won", "credits"]
    print(f"{'file':58} n  " + "  ".join(f"{k:>10}" for k in keys) + "   d_fleet (SE)   t    d_player (SE)")
    for path in files:
        arm = load(path)
        seeds = sorted(set(base) & set(arm))
        if not seeds:
            print(f"{path}: no paired seeds")
            continue
        means = [sum(arm[s][k] for s in seeds) / len(seeds) for k in keys]
        d, se = stats([arm[s]["fleet"] - base[s]["fleet"] for s in seeds])
        dp, sep = stats([arm[s]["player"] - base[s]["player"] for s in seeds])
        t = d / se if se > 0 else 0.0
        print(
            f"{path:58} {len(seeds):2} "
            + "  ".join(f"{m:10.1f}" for m in means)
            + f"   {d:+8.1f} ({se:6.1f}) {t:+5.1f}   {dp:+8.1f} ({sep:6.1f})"
        )


if __name__ == "__main__":
    main()
