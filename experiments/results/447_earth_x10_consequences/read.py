"""447: farm reads of `timelines --timelines 4 --json` (not --lean) side by side.

    python experiments/results/447_earth_x10_consequences/read.py BASE.jsonl[@TOTAL] ARM.jsonl[@TOTAL] [...] [--years] [--by-timeline]

Over timelines 2-4 and the seeds every file holds: the fleet's strength at the arrival (433's
measure, `scripts/tiers.py`) with its paired difference from BASE and SE, waves won a timeline,
the row each track came to by the arrival (its points in twelfths of TOTAL, the arm's
`track_total`, 1,000,000 by default, so an empty row counts, as in `matt.py`), Focus's part of
the points of the track with the most, Focus's part of all that was directed (Focus plus sent),
Focus's share (control) at the arrival, the Earth Tech sent. `--years`: the median calendar year
each track's rows were reached by the arrival, a miss counted as later (`-`: half or more
missed). `--by-timeline`: each line again for timelines 1 to 4.
"""
import json
import math
import os
import statistics
import sys

ROWS = {r["id"]: (r["track"], r["row"]) for r in json.load(open(
    os.path.join(os.path.dirname(__file__), "../../../content/earth_tech.json"), encoding="utf-8"))}
TRACKS = ["industry", "space", "society", "fringe"]


def f(v):
    return float(v)


def load(path, total):
    out = {}
    for line in open(path, encoding="utf-8"):
        if not line.strip():
            continue
        rec = json.loads(line)
        rows = {}
        for x in rec.get("career", rec)["falls"]:
            n = x["end"]["number"]
            et = x["earth_tech"]
            tr = {t[0]: (t[1], f(t[3])) for t in et["tracks"]}
            foc = {k: f(v) for k, v in et.get("focused", {}).items()}
            made = f(et["made"])
            top = max(TRACKS, key=lambda t: tr.get(t, (0, 0))[1])
            years = {}
            met = min([b["day"] for b in x["end"]["battles"]], default=36_500)
            for p in x["end"]["chronicle"]["pins"]:
                if p["id"] in ROWS and int(p["at"]["day"]) < met:
                    years.setdefault(ROWS[p["id"]], 2100 + int(p["at"]["day"]) // 365)
            rows[n] = dict(
                fleet=f(x["end"]["fleet_strength"]), waves=sum(1 for b in x["end"]["battles"] if b["outcome"] == "won"),
                won=x["end"]["outcome"] == "won", player=f(x["fleet"]["player_made"]),
                rows=[min(12, int(tr.get(t, (0, 0))[1] / (total / 12) + 1e-9)) for t in TRACKS], pts=[tr.get(t, (0, 0))[1] for t in TRACKS],
                top=foc.get(top, 0) / max(tr[top][1], 1), directed=sum(foc.values()) / max(sum(foc.values()) + made, 1),
                control=f(et["control"]), made=made, years=years, credits=f(x["end"]["credits_earned"]))
        out[rec["seed"]] = rows
    return out


def se(xs):
    return statistics.stdev(xs) / math.sqrt(len(xs)) if len(xs) > 1 else 0.0


def line(name, arm, base, seeds, tls):
    g = [arm[s][n] for s in seeds for n in tls if n in arm[s]]
    m = lambda k: sum(x[k] for x in g) / len(g)
    per = lambda a, s: statistics.mean(a[s][n]["fleet"] for n in tls if n in a[s])
    d = [per(arm, s) - per(base, s) for s in seeds]
    rows = " ".join(f"{sum(x['rows'][i] for x in g) / len(g):4.1f}" for i in range(4))
    print(f"{name:22} {m('fleet'):6.1f} {statistics.mean(d):+6.1f} ({se(d):4.1f}) {m('player'):6.1f} {m('waves'):5.2f} {m('won'):5.2f}"
          f"  {rows}  {m('top'):4.0%} {m('directed'):4.0%} {m('control'):5.1%} {m('made') / 1000:6.0f}k {m('credits') / 1000:6.0f}k")


def main():
    files = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not files:
        sys.exit(__doc__)
    arms = []
    for a in files:
        p, _, total = a.partition("@")
        arms.append((os.path.basename(p)[:-6], load(p, float(total or 1_000_000))))
    seeds = sorted(set.intersection(*(set(a) for _, a in arms)))
    print(f"{len(seeds)} seeds, {seeds[0]}-{seeds[-1]}")
    head = f"{'arm':22} fleet      d (SE)   player waves   won   Ind Aero  Soc  Fri   top directed control sent credits"
    groups = [(2, 3, 4)] + ([(n,) for n in (1, 2, 3, 4)] if "--by-timeline" in sys.argv else [])
    for tls in groups:
        print(f"\ntimelines {tls}\n{head}")
        for name, a in arms:
            line(name, a, arms[0][1], seeds, tls)
    if "--years" in sys.argv:
        for n in (2, 3, 4):
            print(f"\ntimeline {n}: the median year each row was reached, rows 1 to 12")
            for name, a in arms:
                g = [a[s][n] for s in seeds if n in a[s]]
                for t in TRACKS:
                    cells = []
                    for r in range(1, 13):
                        y = statistics.median(x["years"].get((t, r), math.inf) for x in g)
                        there = any(v == (t, r) for v in ROWS.values())
                        cells.append("    ." if not there else f"{y:5.0f}" if y < math.inf else "    -")
                    print(f"  {name:20} {t:9}{''.join(cells)}")


if __name__ == "__main__":
    main()
