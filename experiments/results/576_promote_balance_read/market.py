"""576's market reads through `hh-sim market`: a scripted seller, launches its only credits, one run.

    python market.py HH_SIM goods|hold|adds      run from the repo root; prints a markdown table

goods  one good against four, at the same launches and Promotes a day in all (does the one-good seller come back?)
hold   steady selling against batches and against waiting for a demand, at the same Promotes a day
adds   what a stronger Promote (Market Cornering x1.3, the Tower's add-on x1.1), the Tower's nudge (its closed form: a
       resting level 0.1 higher) and the Rhetoric talent (0.2 speculators a Promote: 1.33 engines on a one-good seller) add
`net` takes off each Promote's credits and its energy at 3 credits; no processor step, nor a launch's fuel and energy, is charged.
`hold` compares pay a launch too: launches still waiting on the last day are never sold.
"""
import itertools
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

DAYS = 3000
OPTS = {
    "today": (0.01, 1, 1, 3 + 2 * 3),
    "1.5%, 125%, 2+1": (0.015, 1.25, 1.25, 2 + 3),
    "all three": (0.02, 1.25, 1.25, 2 + 3),
}
ALL = "he3,titanium,circuits,propellant"


def market(o, goods, rate, promotes, engines=2, extra=(), mult=1.0, seeds=40):
    g, m, c, cost = OPTS[o]
    args = [os.path.abspath(sys.argv[1]), "market", "--goods", goods, "--rate", str(rate), "--days", str(DAYS), "--engines", str(engines),
            "--promotes", str(promotes), "--seeds", str(seeds), "--set", f"demand.promote_gap_share={round(g * mult, 6)}",
            "--set", f"demand.promote_level_max={m}", "--set", f"demand.max_demand={c}", *map(str, extra)]
    out = subprocess.run(args, capture_output=True, text=True, encoding="utf-8")
    if out.returncode:
        sys.exit(out.stderr or out.stdout)
    rows = [[x.strip() for x in l.strip("|\n ").split("|")] for l in out.stdout.splitlines() if l.startswith("| ")][1:]
    n = promotes * len(goods.split(","))
    return [dict(launches=float(r[0]), credits=float(r[4]), net=float(r[4]) - n * DAYS * cost, kept=r[6], at=float(r[8]),
                 batch=r[9], hold=r[10], waiting=float(r[11])) for r in rows]


def table(head, jobs):
    with ThreadPoolExecutor(3) as ex:
        rows = list(ex.map(lambda j: j(), jobs))
    print("| " + " | ".join(head) + " |\n|" + "---|" * len(head))
    for r in itertools.chain(*rows):
        print("| " + " | ".join(str(x) for x in r) + " |")


def goods():
    def job(o, rate, p, e):
        def f():
            one, four = (market(o, g, rate, n, e)[0] for g, n in (("he3", 4 * p), (ALL, p)))
            tit = market(o, "circuits", rate, 4 * p, e)[0]
            return [[o, rate, 4 * p, e, *(f"{x['net']:,.0f} ({x['at']:.0%}, {x['kept']})" for x in (one, tit, four)),
                     f"{four['net'] / max(one['net'], tit['net']):.2f}"]]
        return f
    table(["Values", "Launches a day", "Promotes a day, all", "Engines", "Helium-3 alone: net (demand at launch, kept)",
           "Circuit Boards alone", "All four goods", "Four over the better one"],
          [job(o, rate, p, e) for o in OPTS for rate in (0.05, 0.2) for p in (0, 1) for e in (2, 8)])


def hold():
    def job(o, goods, rate, p):
        def f():
            rows = market(o, goods, rate, p, 8, ("--batch", "1,2,4,8", "--hold-at", "0,0.6,0.8,1,1.1"))
            base = rows[0]["net"]
            return [[o, len(goods.split(",")), rate, p, r["batch"], r["hold"], f"{r['launches']:.0f}", f"{r['waiting']:.0f}",
                     f"{r['at']:.0%}", f"{r['net']:,.0f}", f"{r['net'] / base - 1:+.0%}", f"{r['credits'] / max(1, r['launches']):,.0f}"] for r in rows]
        return f
    table(["Values", "Goods", "Launches due a day", "Promotes a day a good", "Batch", "Hold for demand", "Launched", "Most waiting",
           "Demand at launch", "Net", "Against steady", "Credits a launch"],
          [job(o, "he3", rate, p) for o in OPTS for rate, p in ((0.02, 1), (0.05, 1), (0.05, 3))])


def adds():
    def job(o, rate, p):
        def f():
            none = market(o, "he3", rate, 0, 8)[0]["net"]
            base = market(o, "he3", rate, p, 8)[0]
            corner = market(o, "he3", rate, p, 8, mult=1.3)[0]
            both = market(o, "he3", rate, p, 8, mult=1.43)[0]
            tower = market(o, "he3", rate, p, 8, ("--set", "demand.rest_level=0.6"))[0]
            talent = market(o, "he3", rate, p, 8 + round(p * 4 / 3))[0]
            return [[o, rate, p, f"{none:,.0f}", *(f"{x['net']:,.0f} ({x['at']:.0%})" for x in (base, corner, both, tower, talent))]]
        return f
    table(["Values", "Launches a day", "Promotes a day", "Never promoting", "Promoting: net (demand at launch)", "with Market Cornering",
           "with the Tower's add-on too", "with the Tower's nudge alone", "with the Rhetoric talent alone"],
          [job(o, rate, p) for o in OPTS for rate in (0.02, 0.05, 0.1) for p in (1, 3)])


{"goods": goods, "hold": hold, "adds": adds}[sys.argv[2]]()
