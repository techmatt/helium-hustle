"""runs.py FILE... : per timeline: runs, days, credits a day, launches, building copies"""
import json
import sys


def f(x):
    try:
        return float(str(x).replace(",", ""))
    except ValueError:
        return 0.0


for p in sys.argv[1:]:
    R = [json.loads(l) for l in open(p, encoding="utf-8")]
    out = []
    for t in range(4):
        fs = [r.get("career", r)["falls"][t] for r in R if len(r.get("career", r)["falls"]) > t]
        if not fs:
            continue
        k = len(fs)
        runs = sum(x["runs"] if not isinstance(x["runs"], list) else len(x["runs"]) for x in fs)
        days = sum(f(x["end"]["days"]) for x in fs)
        cr = sum(f(x["end"]["credits_earned"]) for x in fs)
        ld = [f(x["end"]["launches"]) if not isinstance(x["end"]["launches"], (list, dict)) else 0 for x in fs]
        c = lambda b: sum(f(x["spent"].get(b, {}).get("copies", 0)) for x in fs) / runs
        out.append(f"t{t+1} runs {runs/k:.1f} days {days/k:.0f} cr/d {cr/days:.0f} launch {sum(ld)/k:.0f} a run: dome {c('recreation_dome'):.1f} "
                   f"sol {c('solar_panel'):.1f} ref {c('refinery'):.1f} fab {c('fabricator'):.1f} pad {c('launch_pad'):.1f} dc {c('data_center'):.1f} eng {c('arbitrage_engine'):.1f}")
    print(p.replace("\\", "/").split("/")[-1])
    for o in out:
        print("  ", o)
