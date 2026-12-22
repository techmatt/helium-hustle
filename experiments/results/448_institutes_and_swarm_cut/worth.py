"""448: what a Science Institute Grant is worth, by completion and by the year it is funded.

    python experiments/results/448_institutes_and_swarm_cut/worth.py [FOCUS] [RATIONALIST_MULT]

Closed form from the configs and the content row: the n-th grant completes in year Y of a
100-year timeline (nothing else changing), with Focus's share at FOCUS before any grant
(default 0.17, skilled's in timelines 3 and 4) and one of the three growing tracks ticked. It
adds, each day to the arrival, 2 points of Earth's own research (kept on its track or moved by
Focus) and 1% of all of it moved to the ticked track, times the Rationalist multiplier
(default 1). A row is a twelfth of `track_total`. Science counts at what a Buy step asks.

Three tables: the credits a row costs, over all the tracks; the same, the ticked track's rows
alone; and, the other way round, the points its price buys as science in place of it.
"""
import json
import os
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")
load = lambda *p: json.load(open(os.path.join(ROOT, *p), encoding="utf-8"))
params = {k: v["params"] for k, v in load("configs", "baseline.json")["modules"].items()}
et, tl = params["earth_tech"], params["timeline"]
YEARS = [0, 10, 25, 50, 75]
COUNT = 8
GROWING = 3  # Industry, Aerospace and Society; Fringe grows only from Focus


def rows(name):
    x = load("content", name)
    return x if isinstance(x, list) else next(v for v in x.values() if isinstance(v, list))


grant = next(p for p in rows("projects.json") if p["id"] == "science_institute_grant")
buy = next(c for c in rows("commands.json") if c.get("produces", {}).get("science") and "credits" in c.get("costs", {}))
SCIENCE = float(buy["costs"]["credits"]) / float(buy["produces"]["science"])
ADD = next(float(r["amount"]) for r in grant["rewards"] if r["type"] == "earth_research_per_day")
FOCUS_ADD = next(float(r["amount"]) for r in grant["rewards"] if r["type"] == "focus_add")
GROWTH = float(grant["repeat"]["cost_growth"])


def main():
    focus = float(sys.argv[1]) if len(sys.argv) > 1 else 0.17
    mult = float(sys.argv[2]) if len(sys.argv) > 2 else 1.0
    base = float(next(v for k, v in et.items() if k == "passive_per_day")) * GROWING
    row = float(et["track_total"]) / 12
    price = [(float(grant["costs"]["credits"]) + float(grant["costs"]["science"]) * SCIENCE) * GROWTH**n for n in range(COUNT)]

    def day(own, share):
        """Points a day: (on the ticked track, on all)."""
        share = min(1.0, share)
        kept = own * (1 - share)
        moved = own * share * mult
        return kept / GROWING + moved, kept + moved

    def added(n, year):
        a, b = day(base + ADD * n, focus + FOCUS_ADD * n), day(base + ADD * (n + 1), focus + FOCUS_ADD * (n + 1))
        left = (100 - year) * 365
        return tuple((y - x) * left for x, y in zip(a, b))

    print(f"Earth's own research {base:g} a day, Focus {focus:.0%}, Rationalist x{mult:g}, a row {row:,.0f} points, a science {SCIENCE:g} credits\n")
    head = "| Grant | Price, credits | " + " | ".join(f"year {y}" for y in YEARS) + " |\n|---" * 1
    line = "|---" * (len(YEARS) + 2) + "|"
    for title, k in (("Credits per row gained by the arrival, all tracks", 1), ("Credits per row gained by the arrival, the ticked track alone", 0)):
        print(f"**{title}**\n")
        print(head.split("\n")[0] + "\n" + line)
        for n in range(COUNT):
            print(f"| {n + 1} | {price[n]:,.0f} | " + " | ".join(f"{price[n] / (added(n, y)[k] / row):,.0f}" for y in YEARS) + " |")
        print()
    print(f"Its price as science, all to the ticked track: {row * SCIENCE / mult:,.0f} credits a row, at any time.")
    print("Points a day the first adds: ticked track %.2f, all %.2f" % tuple(x / 36500 for x in added(0, 0)))


if __name__ == "__main__":
    main()
