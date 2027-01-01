"""The write-up's tables, from the farmed `timelines --json` files (659).

    python experiments/results/659_sim_players_plan_timelines/read.py play|records|strength|plan|tiers DIR
    python experiments/results/659_sim_players_plan_timelines/read.py orders BASE=FILE ARM=FILE ...

DIR holds the final read, TIER.plan.jsonl and TIER.fleet.jsonl (casual's plan is Fleet: the one file, casual.fleet). A
FILE may be several joined by `+`, each side's the same seeds.
`orders` sets any arms against the first. The measures are scripts/farm_pair.py's.
"""

import json
import sys
from functools import cache
from pathlib import Path
from statistics import mean, stdev

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from farm_pair import MEASURES  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

TIERS = ("casual", "medium", "skilled")


@cache
def load(path):
    texts = [Path(p).read_text(encoding="utf-8") for p in str(path).split("+")]
    lines = [json.loads(x) for t in texts for x in t.splitlines() if x.startswith("{")]
    return {x["seed"]: (x.get("career") or x)["falls"] for x in lines}


def won(f):
    return f["end"]["outcome"] == "won"


def like(c, t):
    return len(c) > t


def first(c):
    return next((i + 1 for i, f in enumerate(c) if won(f)), 99)


def fmt(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.1f}" if abs(x) >= 10 else f"{x:.2f}"


def signed(d):
    if len(d) < 2:
        return "–"
    m, se = mean(d), stdev(d) / len(d) ** 0.5
    return f"{'+' if m >= 0 else '−'}{fmt(abs(m))} ({fmt(se)})"


def col(c, t, get):
    xs = [get(f[t]) for f in c.values() if like(f, t)]
    xs = [float(x) for x in xs if x is not None]
    return fmt(mean(xs)) if xs else "–"


def diff(a, b, t, get):
    return signed([float(get(b[s][t])) - float(get(a[s][t])) for s in b if s in a and like(a[s], t) and like(b[s], t)])


def record(name, effect):
    """A record's effect as timeline `t` starts: read off the one before it."""
    def get(c, t):
        if t == 0:
            return None
        r = next((r for r in c[t - 1]["records"] if r["name"] == name), None)
        return effect(float(r["value"]), float(r["bonus"])) if r else 0.0
    return get


RECORDS = [("Credits ×", lambda c, t: float(c[t - 1]["credit_mult"]) if t else 1.0),
           ("Insight it starts with", lambda c, t: float(c[t - 1]["cortex"]["start_insight"]) if t else 0.0),
           ("Earth Tech control's base %", record("earth_tech", lambda e, b: 25 * e / (e + 100_000) * b)),
           ("Waves behind the credits record", record("credits", lambda _, b: (b - 1) * 10))]


def files(folder):
    for tier in TIERS:
        for side in ("plan", "fleet"):
            p = Path(folder) / f"{tier}.{side}.jsonl"
            if p.exists():
                yield tier, side, load(p)


def rows(folder, heads, cells):
    print("| Tier | Plays | Timeline | Careers | Objective | Ideology | " + " | ".join(heads) + " |")
    print("|---" * (len(heads) + 6) + "|")
    for tier, side, c in files(folder):
        for t in range(max(map(len, c.values()))):
            fs = [f[t] for f in c.values() if like(f, t)]
            if fs:
                what = f"{fs[0]['objective']} | {fs[0]['ideology']}"
                print(f"| {tier} | {'its plan' if side == 'plan' else 'Fleet throughout'} | {t + 1} | {len(fs)} | {what} | " + " | ".join(cells(c, t)) + " |")


def play(folder):
    keys = [("Credits k", "credits k"), ("Insight kept", "Insight kept"), ("Earth Tech made", "Earth Tech made"),
            ("Talent points", "talent points at the peak"), ("Days a run", "days a run")]
    rows(folder, [h for h, _ in keys], lambda c, t: [col(c, t, MEASURES[k]) for _, k in keys])


def records(folder):
    def cells(c, t):
        out = []
        for _, get in RECORDS:
            xs = [get(f, t) for f in c.values() if like(f, t)]
            out.append("–" if None in xs else fmt(mean(xs)))
        return out
    rows(folder, [h for h, _ in RECORDS], cells)


def strength(folder):
    keys = [("Fleet at wave 1", "strength"), ("Own ships", "strength: own ships"), ("Earth's yards", "strength: Earth's yards"),
            ("Launches and Drydocks", "strength: launches and Drydocks"), ("Waves won", "waves won")]

    def cells(c, t):
        full = [f[t].get("alert_full") for f in c.values() if like(f, t)]
        full = [x for x in full if x is not None]
        return [col(c, t, MEASURES[k]) for _, k in keys] + [str(sum(first(f) == t + 1 for f in c.values())),
                                                           f"{mean(full):.0f} ({len(full)})" if full else "–"]
    rows(folder, [h for h, _ in keys] + ["First wins", "Year the alert bar fills (careers)"], cells)


def by(c, n):
    return sum(first(f) <= n for f in c.values())


def against(base, arms, most):
    print("| Plays | Seeds | " + " | ".join(f"Fleet, timeline {t + 1}" for t in range(most)) + " | "
          + " | ".join(f"Won by {t + 1}" for t in range(1, most)) + " | First win, timelines later |")
    print("|---" * (2 + 2 * most) + "|")
    b = load(base[1])
    wins = " | ".join(str(by(b, t + 1)) for t in range(1, most))
    print(f"| {base[0]} | {len(b)} | " + " | ".join(col(b, t, MEASURES["strength"]) for t in range(most)) + f" | {wins} | – |")
    for name, path in arms:
        c = load(path)
        here = {s: b[s] for s in c if s in b}
        wins = " | ".join(f"{by(c, t + 1)} ({by(here, t + 1)})" if max(map(len, c.values())) > t else "–" for t in range(1, most))
        cells = " | ".join(diff(b, c, t, MEASURES["strength"]) for t in range(most))
        # (A career with no win in the read counts as winning in the timeline after it.)
        late = [min(first(c[s]), most + 1) - min(first(b[s]), most + 1) for s in here]
        later = signed(late) if max(map(len, c.values())) == most and any(late) else "–"
        print(f"| {name} | {len(c)} | {cells} | {wins} | {later} |")


def plan(folder):
    for tier in ("medium", "skilled"):
        d = Path(folder)
        print(f"{tier}, its plan against Fleet throughout:\n")
        against(("Fleet throughout", d / f"{tier}.fleet.jsonl"), [("its plan", d / f"{tier}.plan.jsonl")], 4)
        print()


def tiers(folder):
    d = Path(folder)
    own = {t: load(d / f"{t}.{'fleet' if t == 'casual' else 'plan'}.jsonl") for t in TIERS}
    print("| Timeline | Medium over casual, fleet | Skilled over medium, fleet | First wins by then, casual, medium, skilled |\n|---|---|---|---|")
    for t in range(4):
        g = MEASURES["strength"]
        print(f"| {t + 1} | {diff(own['casual'], own['medium'], t, g)} | {diff(own['medium'], own['skilled'], t, g)} | "
              + ", ".join(str(by(own[x], t + 1)) for x in TIERS) + " |")


if __name__ == "__main__":
    what, *args = sys.argv[1:]
    if what == "orders":
        named = [a.split("=", 1) for a in args]
        against(named[0], named[1:], max(max(map(len, load(p).values())) for _, p in named))
    else:
        {"play": play, "records": records, "strength": strength, "plan": plan, "tiers": tiers}[what](args[0])
