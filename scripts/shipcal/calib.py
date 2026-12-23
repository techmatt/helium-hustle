"""Ship cost calibration against the arrival's three waves (`hh-sim battle arrival`): the
shared copy of the per-item calib.py (233, then 235, 236, 238 and 239, each under
`experiments/results/<item>/`; 239's is this one's source).

    python scripts/shipcal/calib.py singles [--config F] [--rank R] [--seeds N] [--first-seed S] [--costs FILE] [--grid SMALL_HI,BIG_HI] [--reuse] [--tag T] [--fit] [--out DIR]
    python scripts/shipcal/calib.py mixes   [--config F] [--rank R] [--seeds N] [--first-seed S] [--costs FILE]
        [--only a,b] [--mix NAME=SPEC] [--no-loo] [--tag T] [--budgets LO,HI,STEPS] [--out DIR]
    Both take --game-config G (345): the game config the between-wave repair and intel come from.

Needs a release hh-sim (`cargo build --release -p hh-sim`), or HH_SIM (env) naming another
build (a before read's, from `scripts/baseline.py`, with HH_SIM_CWD its copy's root). Costs
default to the battle config's (`--config`, else configs/battle.json); `--costs` a JSON
{type: cost} overrides them (a trial). THREADS (env, default 3) threads. Raw rows and fleet
files go to `--out` (default out/shipcal/).

singles: for each type, fleets of n ships on a geometric grid. n1, n2, n50: the counts at
which half the seeds beat wave 1, waves 1-2, all three (linear between grid points; None if
no grid fleet gets there). Budget = n x cost; a flat value per cost means equal budgets.
The counts don't depend on cost, so `--reuse` recomputes from the last run's saved rows.

mixes: each named mix (SPEC: weights of budget share by type, or `COUNT:` weights of ship
count) and, unless --no-loo, its leave-one-out variants (the type's budget share spread over
the others in proportion), at a grid of budgets; B1, B2, B50 as above, and dB50, a
leave-one-out variant's B50 against its mix's. The default grid steps about 23% a budget:
confirm a difference under that on a finer grid (docs/experiments-costs-battle.md, *Ship cost reads*).

--fit (singles): 233's method, held until 319 and on the cost scale before 337's x3, so its
costs come out near a third of the shipped ones. cycle.py is the current fit (a type costed by
its worth). The fair cost of each type is ANCHOR x the Picket's geometric mean of n1,
n2, n50 over the type's (233's rule; the fair Picket's anchor is a ruling default,
docs/rulings/battle.md: 1500, 3600 since 239's rescale); the shipped cost is the fair one
rounded to 50, the start's pair (Picket, Cutter) times STARTER_PENALTY (236, Matt:
noticeably, not dramatically, worse value per industry; a placeholder). A type with no
n1/n2/n50 on the grid exits naming it (widen the grid).
"""

import argparse
import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
EXE = os.path.abspath(os.environ.get("HH_SIM") or os.path.join(ROOT, "target", "release", "hh-sim.exe"))
OUT = os.path.join(ROOT, "out", "shipcal")
# The fair Picket's anchor (docs/rulings/battle.md), on the scale before 337's x3. 239: every unit x3, the anchor 1500 x
# 2.4, not x 3: the rescale isn't exact (fewer, stronger swarm units hit the start's pair
# hardest, and the Picket is the anchor); 2.4 put the drawn mix's points to win back at 238's.
ANCHOR = 3600
# Production's eight types (AEGIS, 248's capstone ship, is not drawn and not calibrated here).
TYPES = ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"]
BIG = {"carrier", "dreadnought", "ark"}
THREADS = int(os.environ.get("THREADS", "3"))
STARTERS = {"picket", "cutter"}
STARTER_PENALTY = 1.15

MIXES = {
    # 233's production mix by count, and 235's refit.
    "game_mix": "COUNT:picket=2,cutter=2,hornet=2,tender=2,ranger=1,carrier=1,dreadnought=1,ark=1",
    "refit_mix": "COUNT:picket=2,cutter=1,hornet=2,tender=2,ranger=2,carrier=1,dreadnought=1,ark=2",
    "even_all": "picket=1,cutter=1,hornet=1,tender=1,ranger=1,carrier=1,dreadnought=1,ark=1",
    "small_all": "picket=1,cutter=1,hornet=1,tender=1,ranger=1",
    "big_all": "carrier=1,dreadnought=1,ark=1",
    "start": "picket=1,cutter=1",
    "no_heal": "picket=1,cutter=1,hornet=1,ranger=1,carrier=1,dreadnought=1",
    "line_heal": "picket=2,cutter=2,tender=1",
    "missiles": "hornet=1,carrier=1",
    "brawl": "picket=1,cutter=1,dreadnought=1",
    "range": "hornet=1,ranger=1,dreadnought=1",
    "carrier_ark": "carrier=1,ark=1",
    "cutter_tender": "cutter=2,tender=1",
    # 236: production's draw by budget share. Each type's count goes as weight x mult / cost,
    # so its points as weight x mult: every type open, at multiplier 1 (`drawn_flat`, the
    # game's draw).
    "drawn_flat": "picket=1,cutter=1,hornet=1,tender=1,ranger=1,carrier=1,dreadnought=1,ark=1",
}


def costs_from_config(path=None):
    with open(path or os.path.join(ROOT, "configs", "battle.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    return {s["id"]: float(s["cost"]) for s in cfg["ships"]}


def run(fleets, a, tag):
    out = os.path.abspath(a.out)
    os.makedirs(out, exist_ok=True)
    rows_path = os.path.join(out, f"rows_{tag}.json")
    if getattr(a, "reuse", False):
        with open(rows_path, encoding="utf-8") as f:
            return json.load(f)
    path = os.path.join(out, f"fleets_{tag}.json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(fleets, f)
    cmd = [EXE, "battle", "arrival", "--fleets", path, "--rank", str(a.rank), "--seeds", str(a.seeds),
           "--first-seed", str(a.first_seed), "--threads", str(THREADS), "--json"]
    if a.config:
        cmd += ["--config", os.path.abspath(a.config)]
    if a.game_config:
        cmd += ["--game-config", os.path.abspath(a.game_config)]
    # HH_SIM_CWD: the root a baseline copy's hh-sim runs from (it reads configs/ there).
    res = subprocess.run(cmd, capture_output=True, text=True, check=True, cwd=os.environ.get("HH_SIM_CWD") or ROOT)
    rows = json.loads(res.stdout)
    with open(rows_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(rows, f, indent=1)
    return rows


def beat(row, k):
    """The share of seeds on which the fleet beat waves 1..=k."""
    lost = sum(c for w, c in row["lost_on_wave"].items() if int(w) <= k)
    return (row["seeds"] - lost) / row["seeds"]


def cross(xs, ys, level):
    """The x where ys (rising with x, roughly) first reaches level, linear between grid points."""
    for i, (x, y) in enumerate(zip(xs, ys)):
        if y >= level:
            if i == 0:
                return x
            x0, y0 = xs[i - 1], ys[i - 1]
            return x0 + (x - x0) * (level - y0) / (y - y0)
    return None


def thresholds(xs, rows):
    return [cross(xs, [beat(r, k) for r in rows], 0.5) for k in (1, 2, 3)]


def grid(lo, hi, steps):
    out = []
    for i in range(steps):
        v = round(lo * (hi / lo) ** (i / (steps - 1)))
        if v not in out:
            out.append(v)
    return out


def singles(a, costs):
    fleets = []
    for t in TYPES:
        # 238: a grid to 900 small ships costs about 6x the read (the battle is quadratic in
        # units); 239: a third of 238's counts (every unit x3). `--grid` (337) moves the tops
        # after a rescale.
        small_hi, big_hi = (int(x) for x in a.grid.split(","))
        g = grid(1, big_hi, 30) if t in BIG else grid(2, small_hi, 34)
        fleets += [{"name": f"{t}:{n}", "fleet": {t: n}} for n in g]
    rows = run(fleets, a, f"singles_r{a.rank}_s{a.first_seed}_{a.tag}")
    table = []
    for t in TYPES:
        mine = [r for r in rows if r["name"].split(":")[0] == t]
        n1, n2, n50 = thresholds([r["ships"] for r in mine], mine)
        c = costs[t]
        table.append({"type": t, "cost": c, "n1": n1, "n2": n2, "n50": n50,
                      "B1": n1 and n1 * c, "B2": n2 and n2 * c, "B50": n50 and n50 * c})
    return table


def parse_mix(s, costs):
    by_count = s.startswith("COUNT:")
    w = {}
    for part in s.replace("COUNT:", "").split(","):
        k, v = part.split("=")
        w[k] = float(v)
    if by_count:  # a count mix's budget shares
        w = {k: v * costs[k] for k, v in w.items()}
    tot = sum(w.values())
    return {k: v / tot for k, v in w.items()}


def fleet_at(shares, budget, costs):
    """Ships of each type for `budget` split by `shares`; at least one of each type with a share."""
    return {t: max(1, round(budget * s / costs[t])) for t, s in shares.items() if s > 0}


def fleet_cost(fleet, costs):
    return sum(n * costs[t] for t, n in fleet.items())


def mixes(a, costs):
    variants = []
    names = dict(MIXES) if a.only is None else {k: MIXES[k] for k in a.only.split(",") if k and k != "none"}
    for m in a.mix:
        k, spec = m.split("=", 1)
        names[k] = spec
    for name, spec in names.items():
        shares = parse_mix(spec, costs)
        variants.append((name, None, shares))
        if len(shares) > 1 and not a.no_loo:
            for t in shares:
                rest = {k: v for k, v in shares.items() if k != t}
                tot = sum(rest.values())
                variants.append((name, t, {k: v / tot for k, v in rest.items()}))
    lo, hi, steps = (int(x) for x in a.budgets.split(","))
    budgets = [b * 1000 for b in grid(lo, hi, steps)]
    fleets = []
    for vi, (name, drop, shares) in enumerate(variants):
        for b in budgets:
            fleets.append({"name": f"{vi}:{b}", "fleet": fleet_at(shares, b, costs)})
    rows = run(fleets, a, f"mixes_r{a.rank}_s{a.first_seed}_{a.tag}")
    table = []
    for vi, (name, drop, shares) in enumerate(variants):
        mine = [r for r in rows if r["name"].split(":")[0] == str(vi)]
        b1, b2, b50 = thresholds([fleet_cost(r["fleet"], costs) for r in mine], mine)
        table.append({"mix": name, "drop": drop, "B1": b1, "B2": b2, "B50": b50})
    return table


def fmt(x):
    return "-" if x is None else f"{x / 1000:.0f}k" if x >= 1000 else f"{x:.1f}"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("what", choices=["singles", "mixes"])
    p.add_argument("--rank", type=int, default=5)
    p.add_argument("--seeds", type=int, default=16)
    p.add_argument("--first-seed", type=int, default=1)
    p.add_argument("--costs")
    p.add_argument("--config", help="a trial battle config (its costs are the read's)")
    p.add_argument("--game-config", help="a trial game config: the between-wave repair and intel (345; default the baseline)")
    p.add_argument("--only", help="mixes: the built-in mixes to read, by name (`none`: only --mix's)")
    p.add_argument("--tag", default="all")
    p.add_argument("--out", default=OUT, help="raw rows and fleet files (default out/shipcal/)")
    p.add_argument("--budgets", default="50,800,14", help="mixes: LO,HI,STEPS in thousands (geometric)")
    p.add_argument("--grid", default="140,40", help="singles: SMALL_HI,BIG_HI, the grid's top counts")
    p.add_argument("--reuse", action="store_true", help="singles: recompute from the saved rows")
    p.add_argument("--no-loo", action="store_true", help="no leave-one-out variants")
    p.add_argument("--mix", action="append", default=[], help="NAME=SPEC: an extra mix")
    p.add_argument("--fit", action="store_true", help="singles: print the fitted costs (236)")
    a = p.parse_args()
    costs = costs_from_config(a.config)
    if a.costs:
        with open(a.costs, encoding="utf-8") as f:
            costs.update({k: float(v) for k, v in json.load(f).items()})
    if a.what == "singles":
        t = singles(a, costs)
        print(f"{'type':<12}{'cost':>7}{'n1':>7}{'n2':>7}{'n50':>7}{'B1':>8}{'B2':>8}{'B50':>8}")
        for r in t:
            print(f"{r['type']:<12}{r['cost']:>7.0f}{fmt(r['n1']):>7}{fmt(r['n2']):>7}{fmt(r['n50']):>7}"
                  f"{fmt(r['B1']):>8}{fmt(r['B2']):>8}{fmt(r['B50']):>8}")
        if a.fit:
            short = [r["type"] for r in t if None in (r["n1"], r["n2"], r["n50"])]
            if short:
                sys.exit(f"--fit: no n1/n2/n50 on the grid for {', '.join(short)} (widen the grid)")
            gm = lambda r: (r["n1"] * r["n2"] * r["n50"]) ** (1 / 3)
            pk = gm(next(r for r in t if r["type"] == "picket"))
            fit = {}
            for r in t:
                fair = ANCHOR * pk / gm(r)
                fit[r["type"]] = round(fair * (STARTER_PENALTY if r["type"] in STARTERS else 1) / 50) * 50
            print("FIT " + json.dumps(fit))
    else:
        t = mixes(a, costs)
        base = {}
        print(f"{'mix':<16}{'drop':<13}{'B1':>8}{'B2':>8}{'B50':>8}{'dB50':>8}")
        for r in t:
            if r["drop"] is None:
                base[r["mix"]] = r["B50"]
            d = ""
            if r["drop"] and r["B50"] and base.get(r["mix"]):
                d = f"{100 * (r['B50'] / base[r['mix']] - 1):+.0f}%"
            elif r["drop"]:
                d = "beyond"
            print(f"{r['mix']:<16}{(r['drop'] or ''):<13}{fmt(r['B1']):>8}{fmt(r['B2']):>8}{fmt(r['B50']):>8}{d:>8}")
    print("JSON " + json.dumps(t))


if __name__ == "__main__":
    sys.exit(main())
