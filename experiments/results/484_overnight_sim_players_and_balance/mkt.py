"""mkt.py FILE... : the market's numbers, a line a file, means over timelines 2-4 (not --lean)."""
import json
import sys

COLS = ["credits_k", "launch", "launches", "driver_k", "promotes", "engines", "taken%", "specs/day", "peak", "eng_kwh",
        "atlas_asked", "atlas_paid", "insight"]
print("%-22s" % "", " ".join("%11s" % c for c in COLS))
for p in sys.argv[1:]:
    S, n = [0.0] * len(COLS), 0
    for l in open(p, encoding="utf-8"):
        c = json.loads(l)
        c = c.get("career", c)
        for x in c["falls"]:
            if x["end"]["number"] < 2:
                continue
            m, a = x["market"], x.get("atlas") or {}
            f = lambda k: float(m[k])
            take, lc = f("take"), f("launch_credits")
            row = [f("credits") / 1e3, lc / 1e3, float(x["end"]["launches"]), float(m["by_source"].get("mass_driver", 0)) / 1e3,
                   f("promotes"), x["spent"].get("arbitrage_engine", {}).get("copies", 0), 100 * take / (take + lc) if lc else 0,
                   f("speculator_days") / max(f("days"), 1), f("speculators_peak"), f("engine_energy"),
                   float(a.get("asked", 0)), float(a.get("paid", 0)), float(a.get("insight_gained", 0))]
            S = [s + r for s, r in zip(S, row)]
            n += 1
    print("%-22s" % p.replace("\\", "/").split("/")[-1][:-11], " ".join("%11.1f" % (s / n) for s in S))
