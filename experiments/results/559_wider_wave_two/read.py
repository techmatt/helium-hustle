"""559's career tables from farms of `timelines --json --stop-won` (a line a seed, the career under `career`).

    python read.py wins NAME=FILE [...]        the first win over each wave: its timeline, and how often waves 1 and 2 first fall in one arrival
    python read.py fleets NAME=FILE [...]      by timeline, careers not yet won: fleet, intel, wave 1's shown strength, the fleet over it, waves won
    python read.py pair BASE=FILE ARM=FILE     the Resonator's first win, career by career: earlier, same, later
    python read.py earned NAME=FILE [...]      careers that earned each battle achievement (no farm is hands-free: Unmanned Defense can't show)

A career with no win counts as later than every timeline played ("never").
"""
import json
import sys
from collections import Counter
from pathlib import Path
from statistics import mean

NEVER = 99


def careers(path):
    rows = [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]
    return {r["seed"]: r.get("career") or r for r in rows}


def first(c, wave):
    """The first timeline whose wave `wave` was beaten."""
    return next((f["end"]["number"] for f in c["falls"] if any(b["wave"] == wave and b["outcome"] == "won" for b in f["battles"])), NEVER)


def name(t):
    return "never" if t == NEVER else str(t)


def med(xs):
    xs = sorted(xs)
    lo, hi = xs[(len(xs) - 1) // 2], xs[len(xs) // 2]
    return name(lo) if lo == hi else f"{name(lo)}/{name(hi)}"


def spread(xs):
    return ", ".join(f"{name(t)}: {n}" for t, n in sorted(Counter(xs).items()))


def wins(sides):
    print("| Read | Careers | First win over wave 1 | Wave 2 | Resonator, median | Resonator | Waves 1 and 2 first beaten together | All three together |")
    print("|---|---|---|---|---|---|---|---|")
    for n, cs in sides:
        w = {i: [first(c, i) for c in cs.values()] for i in (1, 2, 3)}
        one = sum(a != NEVER for a in w[1])
        both = sum(a == b != NEVER for a, b in zip(w[1], w[2]))
        three = sum(a == b == c != NEVER for a, b, c in zip(w[1], w[2], w[3]))
        print(f"| {n} | {len(cs)} | {spread(w[1])} | {spread(w[2])} | {med(w[3])} | {spread(w[3])} | {both} of the {one} that beat wave 1 | {three} |")


def fleets(sides):
    print("| Read | Timeline | Careers | Strength | Intel rank at its end | Wave 1 shown | Fleet over wave 1 | Beat wave 1 | Waves 1-2 | All |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for n, cs in sides:
        for t in range(1, 13):
            rows = [f for c in cs.values() for f in c["falls"] if f["end"]["number"] == t and f["battles"]]
            if not rows:
                break
            s = [float(f["battles"][0]["strength"]) for f in rows]
            r = [float(f["battles"][0]["ratio"]) for f in rows]
            won = [sum(b["outcome"] == "won" for b in f["battles"]) for f in rows]
            print(f"| {n} | {t} | {len(rows)} | {mean(s):.0f} | {mean(f['end']['intel_rank'] for f in rows):.1f} | {mean(a / b for a, b in zip(s, r)):.0f} | "
                  f"{mean(r):.2f} | {sum(x >= 1 for x in won)} | {sum(x >= 2 for x in won)} | {sum(x >= 3 for x in won)} |")


def pair(sides):
    base = sides[0][1]
    for n, cs in sides[1:]:
        d = [(first(base[s], 3), first(cs[s], 3)) for s in base if s in cs]
        print(f"{n}: {len(d)} pairs; earlier {sum(b < a for a, b in d)}, same {sum(a == b for a, b in d)}, later {sum(b > a for a, b in d)}")


def earned(sides):
    ids = ("iron_wall", "overwhelming_force", "full_roster")
    print("| Read | Careers | " + " | ".join(ids) + " | waves won a timeline |")
    print("|---|---|" + "---|" * (len(ids) + 1))
    for n, cs in sides:
        has = [{a["id"] for a in c["achievements"]} for c in cs.values()]
        w = mean(sum(b["outcome"] == "won" for b in f["battles"]) for c in cs.values() for f in c["falls"] if f["end"]["number"] > 1)
        print(f"| {n} | {len(cs)} | " + " | ".join(str(sum(i in h for h in has)) for i in ids) + f" | {w:.2f} |")


if __name__ == "__main__":
    todo = {"wins": wins, "fleets": fleets, "pair": pair, "earned": earned}
    if len(sys.argv) < 3 or sys.argv[1] not in todo:
        sys.exit(__doc__)
    todo[sys.argv[1]]([(a.partition("=")[0], careers(a.partition("=")[2])) for a in sys.argv[2:]])
