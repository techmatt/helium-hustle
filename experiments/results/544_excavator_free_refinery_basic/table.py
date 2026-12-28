"""table.py DIR SIDE SIDE...: 544's before/after table, paired by seed, the first SIDE the before of every other.

DIR/<side>.<tier>.jsonl is `timelines --timelines 4 --ideology nationalist --json --player <tier>`; DIR/<side>.act1.jsonl is
`generalist --tiers skilled,medium,casual` (its `ticks`: Act 1's length in days). First launch: the run day of the first launch in
timeline 1's first Act 2 run and in timeline 2's first run (`market.first_launch[0]`), medians. The other cells are means; a
bracket is the change from the first side and its standard error over the pairs.
"""
import json
import sys
from pathlib import Path
from statistics import mean, median, stdev

TIERS = ("skilled", "medium", "casual")


def rows(p):
    return {r["seed"]: r for r in (json.loads(x) for x in p.read_text(encoding="utf-8").splitlines() if x.strip())}


def first(career, t):
    days = career["falls"][t]["market"]["first_launch"]
    return days[0] if days else None


def credits(career, t):
    return float(career["falls"][t]["end"]["credits_earned"])


def won(career):
    return sum(f["end"]["outcome"] != "fell" for f in career["falls"][1:4])


root, sides = Path(sys.argv[1]), sys.argv[2:]
act1 = {s: rows(root / f"{s}.act1.jsonl") for s in sides}
print("| Tier | Measure | " + " | ".join(sides) + " |\n|---|---|" + "---|" * len(sides))
for i, tier in enumerate(TIERS):
    got = {s: {k: r["career"] for k, r in rows(root / f"{s}.{tier}.jsonl").items()} for s in sides}
    seeds = sorted(got[sides[0]])
    assert all(sorted(got[s]) == seeds == sorted(act1[s]) for s in sides), "sides differ in seeds"

    def line(name, get, center=mean, digits=0):
        cells, base = [], [get(sides[0], x) for x in seeds]
        for s in sides:
            v = [get(s, x) for x in seeds]
            have = [x for x in v if x is not None]
            cell = f"{center(have):,.{digits}f}" if have else "-"
            if len(have) < len(v):
                cell += f" ({len(v) - len(have)} never)"
            if s != sides[0]:
                d = [q - p for p, q in zip(base, v) if p is not None and q is not None]
                cell += f" ({mean(d):+,.{digits}f}, SE {stdev(d) / len(d) ** 0.5:,.{digits}f})"
            cells.append(cell)
        print(f"| {tier} | {name} | " + " | ".join(cells) + " |")

    line("Act 1, days", lambda s, x: act1[s][x]["act1"][i]["ticks"])
    line("Credits, timeline 1", lambda s, x: credits(got[s][x], 0))
    line("Credits, timeline 2", lambda s, x: credits(got[s][x], 1))
    line("First launch, first Act 2 run, day", lambda s, x: first(got[s][x], 0), median)
    line("First launch, timeline 2's first run, day", lambda s, x: first(got[s][x], 1), median)
    print(f"| {tier} | Timelines 2 to 4 won | " + " | ".join(f"{sum(won(got[s][x]) for x in seeds)} of {3 * len(seeds)}" for s in sides) + " |")
print(f"\nSeeds {seeds[0]}-{seeds[-1]}, {len(seeds)} careers a cell.")
