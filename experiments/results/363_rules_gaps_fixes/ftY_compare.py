"""Feed the Yards before/after (363): per side, per timeline, the years from Artificial
Cognition's completion to Feed the Yards' and to Earth's Armada's, how many timelines finish
each, the fleet strength at the end and the wave-1 outcome.

    python out/363_rules_gaps_fixes/ftY_compare.py before.jsonl after.jsonl [--seeds]
"""
import json
import statistics
import sys

QUESTS = ["qartificial_cognition", "qfeed_the_yards", "qearths_armada"]


def read(path):
    rows = {}
    for line in open(path):
        d = json.loads(line)
        for f in d["career"]["falls"]:
            e = f["end"]
            dpy = f["days_per_year"]
            pins = {}
            for p in e["chronicle"]["pins"]:
                if not p["at"].get("act1") and p["id"] in QUESTS:
                    pins.setdefault(p["id"], p["at"]["day"])
            rows[(d["seed"], e["number"])] = {
                "dpy": dpy,
                "pins": pins,
                "launches": float(e["launches"]),
                "fleet": float(e["fleet_strength"]),
                "battle": [b["outcome"] for b in e["battles"]],
            }
    return rows


def years(r, a, b):
    p = r["pins"]
    return (p[b] - p[a]) / r["dpy"] if a in p and b in p else None


def summary(name, rows):
    for t in (1, 2):
        rs = [r for (s, n), r in rows.items() if n == t]
        fy = [y for r in rs if (y := years(r, "qartificial_cognition", "qfeed_the_yards")) is not None]
        ar = [y for r in rs if (y := years(r, "qartificial_cognition", "qearths_armada")) is not None]
        done = {q: sum(q in r["pins"] for r in rs) for q in QUESTS}
        med = lambda xs: f"{statistics.median(xs):.2f}" if xs else "-"
        print(f"{name} t{t}: n {len(rs)}  done AC/FtY/Armada {done[QUESTS[0]]}/{done[QUESTS[1]]}/{done[QUESTS[2]]}"
              f"  yrs AC->FtY median {med(fy)} (min {min(fy, default=0):.2f} max {max(fy, default=0):.2f})"
              f"  AC->Armada median {med(ar)}  launches median {med([r['launches'] for r in rs])}"
              f"  fleet median {med([r['fleet'] for r in rs])}  waves won {sum(o == 'won' for r in rs for o in r['battle'])}")


before, after = read(sys.argv[1]), read(sys.argv[2])
summary("before", before)
summary("after ", after)
if "--seeds" in sys.argv:
    for k in sorted(after):
        b, a = before.get(k), after[k]
        fmt = lambda r: "-" if r is None else f"FtY {years(r, 'qartificial_cognition', 'qfeed_the_yards')} Armada {years(r, 'qartificial_cognition', 'qearths_armada')} fleet {r['fleet']:.0f}"
        print(k, "before:", fmt(b), "| after:", fmt(a))
