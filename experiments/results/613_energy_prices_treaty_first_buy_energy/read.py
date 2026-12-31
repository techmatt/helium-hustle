"""613's paired read: python read.py DIR (holding before.TIER.jsonl and after.TIER.jsonl, `timelines --json` farmed).

Prints Markdown: when the Laser Uplink and the Foundation Grant are finished and what paid their energy, then
credits, strength and Earth Tech, then every measure of scripts/farm_pair.py past 3 SE.
"""
import sys
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from farm_pair import MEASURES, cell, load, moved, number, project_measure, value  # noqa: E402

TIERS = ("skilled", "medium", "casual")
PROJECTS = (("Laser Uplink", "lunar_laser_uplink"), ("Foundation Grant", "foundation_grant"))
SHOWN = ("credits k", "strength", "Earth Tech made", "Earth Tech rows", "rows: Industry", "rows: Aerospace", "rows: Society", "rows: Fringe")


def pairs(xs, ys, t, get):
    """Each seed's before and after, where both sides have the measure."""
    both = [(value(xs[s], [t], get), value(ys[s], [t], get)) for s in sorted(set(xs) & set(ys)) if t in xs[s] and t in ys[s]]
    return [p for p in both if None not in p]


def table(head, rows):
    print("| " + " | ".join(head) + " |\n|" + "---|" * len(head))
    for row in rows:
        print("| " + " | ".join(row) + " |")
    print()


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    folder = Path(sys.argv[1])
    data = {tier: [load(f"{side}={folder / f'{side}.{tier}.jsonl'}")[1] for side in ("before", "after")] for tier in TIERS}
    for name, pid in PROJECTS:
        day = project_measure(f"day:{pid}")
        paid, excess = project_measure(f"paid:{pid}:energy"), project_measure(f"excess:{pid}:energy")
        rows = []
        for tier, (xs, ys) in data.items():
            for t in (1, 2, 3):
                row = [tier, str(t)]
                sides = [[c[t] for c in side.values() if t in c] for side in (xs, ys)]
                row.append(" / ".join(f"{sum(day(f) is not None for f in fs)} of {len(fs)}" for fs in sides))
                row.append(cell(pairs(xs, ys, t, day)))
                for fs in sides:
                    done = [f for f in fs if day(f) is not None]
                    got = [(float(excess(f)), float(paid(f))) for f in done]
                    row.append(f"{number(mean(e for e, _ in got))} / {number(mean(p - e for e, p in got))}" if got else "")
                rows.append(row)
        print(f"## {name}\n")
        table(["Tier", "Timeline", "finished it, before / after", "day finished (both did)", "energy before: overflow / rate", "energy after: overflow / rate"], rows)
    print("## Credits, fleet and Earth Tech\n")
    table(["Tier", "Timeline", *SHOWN], [
        [tier, str(t), *(("**" + c + "**" if moved(ps) else c) for m in SHOWN for ps in [pairs(xs, ys, t, MEASURES[m])] for c in [cell(ps)])]
        for tier, (xs, ys) in data.items() for t in (1, 2, 3)
    ])
    print("## Every measure past 3 SE\n")
    table(["Tier", "Timeline", "Measure", "before, difference (SE)"], [
        [tier, str(t), m, cell(ps)]
        for tier, (xs, ys) in data.items() for t in (1, 2, 3) for m, get in MEASURES.items()
        for ps in [pairs(xs, ys, t, get)] if moved(ps)
    ])


main()
