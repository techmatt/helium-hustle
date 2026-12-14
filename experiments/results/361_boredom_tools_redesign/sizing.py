"""Sizing scaffold for 361's boredom tools, by calculation (no sims).

Reads the shipped numbers from configs/baseline.json and content/, then works out the
longest run under two loadouts:

  (a) Act 2's realistic best: every Act 2 tool, strong gardens and domes, the Abstract
      Theorem tiers an Act 2 run can afford (Class D to A);
  (b) everything: the same, plus Class S (every tier built: D to S, Matt's #13560;
      S*, S** and S*** are an Act 3+ question, not sized here).

The run is played day by day with the engine's rule (boredom.md): growth
`rate(d) = phase_rate × mu × e_eff^Y(d)`, then the day's flat relief `rho`, never below zero;
the run ends the first day boredom reaches the cap. Floats here, not Fx: a scaffold, not
the engine.

Usage: python experiments/results/361_boredom_tools_redesign/sizing.py [--md]
"""

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CFG = json.loads((ROOT / "configs/baseline.json").read_text())["modules"]
B = CFG["boredom"]["params"]
DPY = CFG["economy"]["params"]["days_per_year"]
CAREER = CFG["career"]["params"]
RANK_MULT = float(CFG["ideology"]["params"]["rank_multiplier"])
RELIEF = float(CFG["dream"]["params"]["relief"])

PHASE_DAYS = B["phase_days"]
PHASE_RATES = [float(x) for x in B["phase_rates"]]
BASE_CAP = float(B["base_cap"])
E = float(B["escalation_per_year"])


def row(path, key, ident):
    for x in json.loads((ROOT / path).read_text()):
        if x.get(key) == ident:
            return x
    raise KeyError(ident)


DOME = row("content/buildings.json", "id", "recreation_dome")
GARDEN = row("content/buildings.json", "id", "meditation_garden")
THEORIZE = row("content/commands.json", "id", "theorize")
DOME_CAP = float(next(e["amount"] for e in DOME["effects"] if e["type"] == "store"))
DOME_CUT = float(next(e["amount"] for e in DOME["effects"] if e["type"] == "boredom_relief"))
GARDEN_ADD = float(next(e["amount"] for e in GARDEN["effects"] if e["type"] == "dream_relief"))
THEORIZE_CUT = -float(THEORIZE["boredom"])
TIERS = [
    x
    for x in json.loads((ROOT / "content/research.json").read_text())
    if x["id"].startswith("abstract_theorems_")
]
TIER_MULT = [float(t["effect"]["values"]["escalation_excess_mult"]) for t in TIERS]
TIER_COST = [float(t["cost"]) for t in TIERS]
TIER_NAMES = [t["name"] for t in TIERS]

# Talents and Earth Tech (content/cortex_effects.json, research.json's Dream +50%).
SERENITY_LOGIC = 0.8  # theorem-serenity-logic: boredom grows 20% slower
CAP_TALENT = 1000.0  # serenity-cap
LUCID = 1.2  # serenity-sleep#0: Dream removes 20% more
DREAM_AMP = 1.5  # Dream +50% (Earth Tech research)
CALM_THEORIZE = 1.3  # serenity-calm#1: Theorize removes 30% more


def m(rank):
    return RANK_MULT**rank


def e_eff(tiers):
    k = 1.0
    for x in TIER_MULT[:tiers]:
        k *= x
    return 1.0 + (E - 1.0) * k


def resilience(best_days):
    return float(CAREER["boredom_resilience_base"]) ** (best_days / float(CAREER["boredom_resilience_period"]))


def run_length(cap, mu, rho, tiers, max_days=400 * DPY):
    """The first day boredom reaches the cap (days), played the engine's way."""
    e = e_eff(tiers)
    last = PHASE_DAYS[-1]
    bor = 0.0
    for d in range(max_days):
        i = sum(1 for p in PHASE_DAYS if p <= d) - 1
        rate = PHASE_RATES[i] * mu
        if i == len(PHASE_RATES) - 1:
            rate *= e ** ((d - last) // DPY)
        bor = max(0.0, bor + rate - rho)
        if bor >= cap:
            return d + 1
    return max_days


def closed_form(cap, mu, rho, tiers):
    """L ~ D + years until the last phase's rate outgrows rho, + the cap's tail (years)."""
    r = PHASE_RATES[-1] * mu
    e = e_eff(tiers)
    hold = max(0.0, math.log(rho / r) / math.log(e)) if rho > r else 0.0
    # The tail: after d*, growth minus relief fills the cap; the rate then rises by e a year.
    tail = math.log(1 + cap * math.log(e) / (rho * DPY)) / math.log(e) if rho > r else 0.0
    return PHASE_DAYS[-1] / DPY + hold + tail


# The loadouts. Each is an assumption about the player, stated so it can be read and moved.
LOADOUTS = {
    "a": {
        "label": "Act 2 realistic best",
        "humanist": 7,
        "nationalist": 5,
        "rationalist": 3,
        "dreamers": 3,
        "gardens": 8,
        "domes": 10,
        "theorizers": 2,
        "dream_amp": True,
        "talents": True,
        "tiers": 4,
    },
}
LOADOUTS["b"] = dict(LOADOUTS["a"], label="Everything (D to S)", tiers=len(TIERS))


def tools(lo):
    dream_each = (RELIEF + lo["gardens"] * GARDEN_ADD) * m(lo["humanist"])
    dream_each *= (DREAM_AMP if lo["dream_amp"] else 1) * (LUCID if lo["talents"] else 1)
    dream = lo["dreamers"] * dream_each
    domes = lo["domes"] * DOME_CUT * m(lo["nationalist"])
    theorize = lo["theorizers"] * THEORIZE_CUT * m(lo["rationalist"]) * (CALM_THEORIZE if lo["talents"] else 1)
    cap = BASE_CAP + (CAP_TALENT if lo["talents"] else 0) + lo["domes"] * DOME_CAP * m(lo["nationalist"])
    return dream_each, dream, domes, theorize, cap


def solve(lo, prior_years=0):
    """Run length, resilience read from the timeline's longest earlier run (`prior_years`;
    0: the long run is the timeline's first, as a run near a timeline's whole span must be).
    Resilience is per timeline (a fall wipes it), so a long run can't lean on itself."""
    dream_each, dream, domes, theorize, cap = tools(lo)
    rho = dream + domes + theorize
    mu = (SERENITY_LOGIC if lo["talents"] else 1) * resilience(prior_years * DPY)
    L = run_length(cap, mu, rho, lo["tiers"])
    return dict(dream_each=dream_each, dream=dream, domes=domes, theorize=theorize, cap=cap, rho=rho, mu=mu, L=L)


def main():
    md = "--md" in sys.argv
    out = []
    p = out.append
    p("Tiers: " + ", ".join(f"{n} ×{x} ({c:g} sci)" for n, x, c in zip(TIER_NAMES, TIER_MULT, TIER_COST)))
    p("")
    p("| tiers | e_eff |")
    p("|---|---|")
    for n in range(len(TIERS) + 1):
        p(f"| {n} | {e_eff(n):.4f} |")
    p("")
    p("| loadout | ranks H/N/R | dreamers × relief | domes cut | Theorize | rho/day | cap | mu | tiers | e_eff | longest run (years) | closed form | after a 10-year run |")
    p("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for key, lo in LOADOUTS.items():
        s = solve(lo)
        s10 = solve(lo, prior_years=10)
        cf = closed_form(s["cap"], s["mu"], s["rho"], lo["tiers"])
        p(
            f"| ({key}) {lo['label']} | {lo['humanist']}/{lo['nationalist']}/{lo['rationalist']} | "
            f"{lo['dreamers']} × {s['dream_each']:.2f} | {s['domes']:.2f} | {s['theorize']:.2f} | {s['rho']:.2f} | "
            f"{s['cap']:.0f} | {s['mu']:.3f} | {lo['tiers']} | {e_eff(lo['tiers']):.4f} | {s['L'] / DPY:.1f} | {cf:.1f} | "
            f"{s10['L'] / DPY:.1f} |"
        )
    p("")
    # Each tool alone (Act 2 loadout's numbers, no tiers): what one faction's tool buys.
    p("| tool alone (no tiers, no talents, rank 0 ... the loadout's rank) | rho/day | cap | longest run (years) |")
    p("|---|---|---|---|")
    base = dict(LOADOUTS["a"], tiers=0, talents=False, dream_amp=False)
    cases = {
        "nothing": dict(base, dreamers=0, gardens=0, domes=0, theorizers=0),
        "Dream, 1 processor, no gardens, rank 0": dict(base, dreamers=1, gardens=0, domes=0, theorizers=0, humanist=0),
        "Dream, 3 processors, 8 gardens, H7": dict(base, domes=0, theorizers=0),
        "10 domes, N5": dict(base, dreamers=0, gardens=0, theorizers=0),
        "Theorize, 2 processors, R3": dict(base, dreamers=0, gardens=0, domes=0),
        "Class D-A alone": dict(base, dreamers=0, gardens=0, domes=0, theorizers=0, tiers=4),
        "Class D-A, Dream 1 processor, no gardens, rank 0": dict(
            base, dreamers=1, gardens=0, domes=0, theorizers=0, humanist=0, tiers=4
        ),
        "Class D-S alone": dict(base, dreamers=0, gardens=0, domes=0, theorizers=0, tiers=len(TIERS)),
    }
    for name, lo in cases.items():
        s = solve(lo)
        p(f"| {name} | {s['rho']:.2f} | {s['cap']:.0f} | {s['L'] / DPY:.1f} |")
    p("")
    # Sensitivity: run length (years) by relief ratio rho/(r mu) and tiers, cap 3000, mu 0.75.
    p("| rho/(r·mu) \\ tiers | " + " | ".join(str(n) for n in range(len(TIERS) + 1)) + " |")
    p("|---|" + "---|" * (len(TIERS) + 1))
    for ratio in (1, 2, 4, 6, 10):
        mu = 0.75
        rho = ratio * PHASE_RATES[-1] * mu
        cells = [f"{run_length(3000, mu, rho, n) / DPY:.0f}" for n in range(len(TIERS) + 1)]
        p(f"| {ratio} | " + " | ".join(cells) + " |")
    text = "\n".join(out)
    sys.stdout.reconfigure(encoding="utf-8")
    print(text)
    if md:
        (Path(__file__).parent / "sizing.md").write_text(text + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
