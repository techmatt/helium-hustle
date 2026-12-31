"""602's tables that scripts/farm_pair.py doesn't print, from the farmed `timelines --json` files.

    python experiments/results/602_busy_skies_and_ships_from_timeline_2/read.py DIR

DIR/SIDE.TIER.jsonl, SIDE one of: base (main at 8385e6d1), nocredits (base, last credits worth nothing),
rule (602's rules, 601's players), new (602's).
"""

import json
import sys
from pathlib import Path
from statistics import mean, median, stdev

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
TIERS = ["skilled", "medium", "casual"]
QUESTS = {"qearths_armada": "Busy Skies", "qship_of_your_own": "A Ship of Your Own"}


def careers(folder, side, tier):
    text = (Path(folder) / f"{side}.{tier}.jsonl").read_text(encoding="utf-8")
    lines = [json.loads(x) for x in text.splitlines() if x.startswith("{")]
    return {x["seed"]: (x.get("career") or x)["falls"] for x in lines}


def wave1(f):
    """Wave 1's shown strength as it met the fleet: 100 at intel rank 0 (355), times intel's multiplier at the rank."""
    return 100 * 1.14 ** f["end"]["intel_rank"]


def ended_with(f):
    return float(f["end"]["battles"][0]["levers"]["day"]["credits"]) / 1000


def change(a, b, digits=1):
    """base's mean → the arm's, the paired difference and its SE; a star past 3 SE."""
    d = [y - x for x, y in zip(a, b)]
    se = stdev(d) / len(d) ** 0.5
    star = " *" if abs(mean(d)) > 3 * se and mean(d) else ""
    return f"{mean(a):,.{digits}f} → {mean(b):,.{digits}f} ({mean(d):+,.{digits}f}, SE {se:.{digits}f}){star}"


def quest(cs, q):
    """How many finished `q` in timelines 1 and 2, and the median year in each."""
    out = []
    for t in (0, 1):
        days = [p["at"]["day"] for c in cs.values() for p in c[t]["end"]["chronicle"]["pins"] if p["kind"] == "quest" and p["id"] == q]
        out.append(f"{len(days)}" + (f" ({2100 + median(days) / 365:.0f})" if days else ""))
    return " / ".join(out)


def main():
    d = {(s, t): careers(sys.argv[1], s, t) for s in ("base", "nocredits", "rule", "new") for t in TIERS}
    print("| Tier | Credits left at timeline 1's end, k | Timeline 1's fleet at or past wave 1's strength | Timeline 1's last credits: their share of the base's fleet |")
    print("|---|---|---|---|")
    for t in TIERS:
        base, new, none = (d[s, t] for s in ("base", "new", "nocredits"))
        seeds = sorted(set(base) & set(new) & set(none))
        first = lambda cs, get: [get(cs[s][0]) for s in seeds]
        beats = lambda cs: sum(first(cs, lambda f: float(f["end"]["fleet_strength"]) >= wave1(f)))
        fleet = lambda f: float(f["end"]["fleet_strength"])
        a, b = first(none, fleet), first(base, fleet)
        diff = [y - x for x, y in zip(a, b)]
        print(f"| {t} | {change(first(base, ended_with), first(new, ended_with))} | {beats(base)} → {beats(new)} of {len(seeds)} "
              f"| {mean(diff):+.1f} of {mean(b):.1f}, {100 * mean(diff) / mean(b):.1f}% (SE {stdev(diff) / len(diff) ** 0.5:.1f}) |")
    print("\nHow many of the careers finished it in timeline 1 / in timeline 2 (the median year):\n")
    print("| Tier | Quest | Base | 602 |")
    print("|---|---|---|---|")
    for t in TIERS:
        for q, name in QUESTS.items():
            print(f"| {t} | {name} | {quest(d['base', t], q)} | {quest(d['new', t], q)} |")


main()
