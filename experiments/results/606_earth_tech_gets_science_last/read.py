"""606's tables: the README's short form of `scripts/farm_pair.py`, two arms in one cell.

    python experiments/results/606_earth_tech_gets_science_last/read.py DIR [PREFIX]

DIR holds the farmed reads, `[PREFIX]SIDE.TIER.jsonl`: sides base, rule and new, tiers skilled, medium and casual. A
cell is the base's mean; the rule's paired difference (its SE); the rule and new players' together. Bold is past 3 SE.
"""

import sys
from pathlib import Path
from statistics import mean, stdev

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from farm_pair import MEASURES, load, moved, number  # noqa: E402

COLUMNS = {
    "Earth Tech made": "Earth Tech made",
    "Rows": "Earth Tech rows",
    "Science made, k": "science made k",
    "Research lines": "research done",
    "Projects": "projects completed",
    "Credits, k": "credits k",
    "Fleet strength": "strength",
    "Waves won": "waves won",
}


def signed(x):
    return ("" if x < 0 else "+") + number(x)


def change(pairs):
    d = [y - x for x, y in pairs]
    if not any(d):
        return "0"
    text = f"{signed(mean(d))} ({number(stdev(d) / len(d) ** 0.5)})"
    return f"**{text}**" if moved(pairs) else text


folder, prefix = Path(sys.argv[1]), (sys.argv[2:] or [""])[0]
print("| Tier | T. | " + " | ".join(COLUMNS) + " |\n|" + "---|" * (len(COLUMNS) + 2))
for tier in ("skilled", "medium", "casual"):
    base, rule, new = (load(f"{s}={folder / f'{prefix}{s}.{tier}.jsonl'}")[1] for s in ("base", "rule", "new"))
    for t in (1, 2, 3):
        seeds = [s for s in base if all(t in side.get(s, {}) for side in (base, rule, new))]
        cells = []
        for key in COLUMNS.values():
            a, b, c = ([float(MEASURES[key](side[s][t])) for s in seeds] for side in (base, rule, new))
            cells.append(f"{number(mean(a))}; {change(list(zip(a, b)))}; {change(list(zip(a, c)))}")
        print(f"| {tier} | {t} | " + " | ".join(cells) + " |")
