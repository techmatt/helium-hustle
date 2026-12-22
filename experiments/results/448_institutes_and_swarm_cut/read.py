"""448: farm reads of `timelines --timelines 4 --json` side by side, the institutes with them.

    python experiments/results/448_institutes_and_swarm_cut/read.py BASE.jsonl[@TOTAL[@UNIT]] ARM.jsonl[@TOTAL[@UNIT]] ...

Over the seeds every file holds: the fleet's strength at the arrival (433's measure) and the
arrival waves won a timeline, each with its paired difference from BASE and SE (a seed's mean
over the timelines), timelines won, Science Institute Grants funded a timeline and their mean
year, the row each track came to (its points in twelfths of TOTAL, the arm's `track_total`,
1,000,000 by default), Focus's share at the arrival, the player's own ships. UNIT (1 by
default) divides the strengths: `strength_scale` over the one before 448, 1.4776 on the shipped
rules, so both sides read in the old unit. Timelines 2-4
together, then each of 1 to 4.
"""
import json
import math
import os
import statistics
import sys

TRACKS = ["industry", "space", "society", "fringe"]
GRANT = "project:science_institute_grant"


def load(path, total, unit):
    out = {}
    for line in open(path, encoding="utf-8"):
        if not line.strip():
            continue
        rec = json.loads(line)
        rows = {}
        for x in rec.get("career", rec)["falls"]:
            tr = {t[0]: float(t[3]) for t in x["earth_tech"]["tracks"]}
            years = [y for q, y in x["done"] if q == GRANT]
            rows[x["end"]["number"]] = dict(
                fleet=float(x["end"]["fleet_strength"]) / unit,
                waves=sum(1 for b in x["end"]["battles"] if b["outcome"] == "won"),
                won=x["end"]["outcome"] == "won", grants=len(years), years=years,
                rows=[min(12, int(tr.get(t, 0) / (total / 12) + 1e-9)) for t in TRACKS],
                control=float(x["earth_tech"]["control"]), own=x["ships_built"],
                ratios={b["wave"]: float(b["ratio"]) for b in x.get("battles", [])})
        out[rec["seed"]] = rows
    return out


def se(xs):
    return statistics.stdev(xs) / math.sqrt(len(xs)) if len(xs) > 1 else 0.0


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    arms = []
    for a in sys.argv[1:]:
        p, total, unit = (a.split("@") + ["", ""])[:3]
        arms.append((os.path.basename(p)[:-6], load(p, float(total or 1_000_000), float(unit or 1))))
    seeds = sorted(set.intersection(*(set(a) for _, a in arms)))
    print(f"{len(seeds)} seeds, {seeds[0]}-{seeds[-1]}")
    base = arms[0][1]
    for tls in [(2, 3, 4), (1,), (2,), (3,), (4,)]:
        print(f"\ntimelines {tls}\n{'arm':20} fleet      d (SE)   waves     d (SE)    won  wave1 ratio  grants  year   Ind Aero  Soc  Fri  Focus  own ships")
        for name, a in arms:
            g = [a[s][n] for s in seeds for n in tls if n in a[s]]
            m = lambda k: sum(x[k] for x in g) / len(g)
            per = lambda arm, s, k: statistics.mean(arm[s][n][k] for n in tls if n in arm[s])
            d = {k: [per(a, s, k) - per(base, s, k) for s in seeds] for k in ("fleet", "waves")}
            r1 = [x["ratios"][1] for x in g if 1 in x["ratios"]]
            ys = [y for x in g for y in x["years"]]
            rows = " ".join(f"{sum(x['rows'][i] for x in g) / len(g):4.1f}" for i in range(4))
            print(f"{name:20} {m('fleet'):6.1f} {statistics.mean(d['fleet']):+6.1f} ({se(d['fleet']):4.1f})  {m('waves'):5.2f} {statistics.mean(d['waves']):+6.2f} ({se(d['waves']):4.2f})"
                  f"  {m('won'):4.0%}  {statistics.mean(r1) if r1 else 0:8.2f}     {m('grants'):5.2f}  {statistics.mean(ys) if ys else 0:4.0f}  {rows}  {m('control'):5.1%} {m('own'):5.1f}")


if __name__ == "__main__":
    main()
