"""667: days each project takes at full funding, before (revision 296) and after, and the cost that sets it.

    python experiments/results/667_funding_limits_and_ship_popup/days.py

The two rules written out here (296's: a good is a third of the credits' most, a `fund_days` row's goods and energy in
proportion to its credits; 297's: `projects::max_rate`), on content/projects.json's prices, without War Footing and with it.
A repeatable row that grows is shown at a few copies. Writes days.md beside it, and fails if any project got slower.
"""
import json
from fractions import Fraction as F
from math import ceil
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CREDITS, GOODS, ENERGY, STEP = F(40), F(15), F(50), 5


def up(x):
    return F(ceil(x / STEP) * STEP)


def before(costs, days, mult):
    credits = costs["credits"] / days if days else CREDITS
    rate = {}
    for r in costs:
        if r == "credits":
            rate[r] = credits * mult
        elif r == "energy":
            rate[r] = ENERGY * (credits / CREDITS if days else 1) * mult
        else:
            rate[r] = credits * mult / 3
    return rate


def after(costs, days, mult):
    credits = up((costs["credits"] / days if days else CREDITS) * mult)
    rate = {}
    for r, c in costs.items():
        own = credits if r == "credits" else up((ENERGY if r == "energy" else GOODS) * mult)
        rate[r] = max(own, up(c * credits / costs["credits"])) if days else own
    return rate


def longest(costs, rate):
    return max((ceil(c / rate[r]), r) for r, c in costs.items())


def main():
    rows = ["| Project | Days before | Set by | Days after | Set by | With War Footing, before | After |", "|---|---|---|---|---|---|---|"]
    slower = []
    for p in json.loads((ROOT / "content/projects.json").read_text(encoding="utf-8")):
        growth = F((p.get("repeat") or {}).get("cost_growth", "1"))
        for copy in ([1] if growth == 1 else [1, 5, 9, 12]):
            costs = {r: F(c) * growth ** (copy - 1) for r, c in p["costs"].items()}
            cells = []
            for mult in (F(1), F(3, 2)):
                b, a = longest(costs, before(costs, p.get("fund_days"), mult)), longest(costs, after(costs, p.get("fund_days"), mult))
                if a[0] > b[0]:
                    slower.append((p["id"], copy, float(mult), b, a))
                cells.append((b, a))
            (b, a), (wb, wa) = cells
            name = p["name"] + ("" if growth == 1 else f", copy {copy}")
            rows.append(f"| {name} | {b[0]:,} | {b[1]} | {a[0]:,} | {a[1]} | {wb[0]:,} | {wa[0]:,} |")
    text = "# Days at full funding, before and after 667\n\nWritten by [days.py](days.py), which says what it works out.\n\n" + "\n".join(rows) + "\n"
    (HERE / "days.md").write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("slower:", slower or "none")
    raise SystemExit(1 if slower else 0)


if __name__ == "__main__":
    main()
