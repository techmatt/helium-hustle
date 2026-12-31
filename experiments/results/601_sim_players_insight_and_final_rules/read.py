"""The write-up's tables, from the farmed `timelines --json` files (601).

    python experiments/results/601_sim_players_insight_and_final_rules/read.py DIR insight|play|atlas|strength|runs|wins|axes|levers

DIR holds old4/new4.skilled, old6/new6.medium and old8/new8.casual `.jsonl` (kept: the README says where).
"old" is the base's players under this item's tables, so both sides hold every field.
"""

import json
import sys
from pathlib import Path
from statistics import mean, stdev

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

TIERS = [("skilled", 4), ("medium", 6), ("casual", 8)]
KINDS = [("land_tax", "Land tax"), ("grid_disruption", "Grid disruption"), ("lunar_fracking", "Lunar fracking")]


def careers(path):
    lines = [json.loads(x) for x in path.read_text(encoding="utf-8").splitlines() if x.startswith("{")]
    return {x["seed"]: (x.get("career") or x)["falls"] for x in lines}


def load(folder):
    out = {}
    for tier, t in TIERS:
        for side in ("old", "new"):
            out[tier, side] = careers(Path(folder) / f"{side}{t}.{tier}.jsonl")
    return out


def like(c, t):
    """Whether timeline `t` is there and an ordinary one: after a second win the calendar is cut short (a later
    act's), and nothing in it compares."""
    return len(c) > t and sum(f["end"]["outcome"] == "won" for f in c[:t]) < 2


def split(f):
    """The fleet that met wave 1 in its three parts, as hh-sim's `Reads::met` splits it. (The read was farmed just before
    that: its parts stop at the last day played, often a retirement's gap short of the arrival.)"""
    own, yards, added = (float(f["fleet"][k]) for k in ("own_strength", "yards_strength", "added_strength"))
    more = float(f["end"]["fleet_strength"]) - own - yards - added
    share = yards / (yards + added)
    return own, yards + more * share, added + more * (1 - share)


def kept(f):
    # (Without what the timeline started with, and less what ATLAS took.)
    return float(f["end"]["insight"])


def rebuilt(f):
    pins = f["end"]["chronicle"]["pins"]
    return any(p["kind"] == "project" and p["id"] == "artificial_cognition" for p in pins)


def runs(f):
    # (The last is the next timeline's first day.)
    return [r for r in f["market"]["runs"] if r["days"] > 2]


def won(f, n):
    return sum(b["outcome"] == "won" for b in f["end"]["battles"]) >= n


M = {
    "made": lambda f: kept(f) + float(f["atlas"]["paid"]),
    "kept": kept,
    "paid": lambda f: float(f["atlas"]["paid"]),
    "procs": lambda f: f["market"]["command_runs"].get("introspect", 0) / max(1, f["atlas"]["introspect_days"]),
    "points": lambda f: f["cortex"]["peak_spent"],
    "ac": lambda f: 100 * rebuilt(f),
    "credits": lambda f: float(f["end"]["credits_earned"]) / 1000,
    "et": lambda f: float(f["end"]["earth_tech_made"]) / 1000,
    "dreams": lambda f: f["market"]["command_runs"].get("dream", 0),
    "promotes": lambda f: float(f["market"]["promotes"]),
    "engines": lambda f: f["market"]["engines_peak"],
    "runs": lambda f: len(runs(f)),
    "strength": lambda f: float(f["end"]["fleet_strength"]),
    "own": lambda f: split(f)[0],
    "yards": lambda f: split(f)[1],
    "added": lambda f: split(f)[2],
}


def fmt(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.1f}" if abs(x) >= 10 else f"{x:.2f}"


def cell(d, tier, t, key):
    """old → new, a star when the paired difference is past 3 SE."""
    old, new = d[tier, "old"], d[tier, "new"]
    get = M.get(key, len)
    pairs = [(get(old[s][t]), get(new[s][t])) for s in new if s in old and like(old[s], t) and like(new[s], t)]
    diff = [b - a for a, b in pairs]
    se = stdev(diff) / len(diff) ** 0.5
    star = "*" if abs(mean(diff)) > 3 * se else ""
    if key == "careers":
        return str(len(pairs))
    return f"{fmt(mean(a for a, _ in pairs))} → {fmt(mean(b for _, b in pairs))}{star}"


def table(d, keys, heads):
    print("| Tier | Timeline | " + " | ".join(heads) + " |")
    print("|---" * (len(heads) + 2) + "|")
    for tier, ts in TIERS:
        for t in range(ts):
            print(f"| {tier} | {t + 1} | " + " | ".join(cell(d, tier, t, k) for k in keys) + " |")


def atlas(d):
    print("| Tier | Action | Timelines | Paid: actions, cost, price | share met | Unpaid: actions, cost, price | Agree |")
    print("|---|---|---|---|---|---|---|")
    for tier, ts in TIERS[:2]:
        for k, name in KINDS:
            for label, span in (("1", range(1)), (f"2-{ts}", range(1, ts))):
                fs = [c[t] for c in d[tier, "new"].values() for t in span if like(c, t)]
                sides = [[f["atlas"]["choices"][k][i] for f in fs if k in f["atlas"]["choices"]] for i in (0, 1)]
                total = lambda cs, key: sum(float(c[key]) for c in cs)
                out, agree = [], 0
                for i, cs in enumerate(sides):
                    n = total(cs, "actions")
                    agree += total(cs, "worth") if i == 0 else n - total(cs, "worth")
                    out.append(f"{n / len(fs):.1f}, {total(cs, 'cost') / max(n, 1):,.0f}, {total(cs, 'price') / max(n, 1):,.0f}")
                met = 100 * total(sides[0], "paid") / max(1, total(sides[0], "asked"))
                n = sum(total(cs, "actions") for cs in sides)
                print(f"| {tier} | {name} | {label} | {out[0]} | {met:.0f}% | {out[1]} | {100 * agree / n:.1f}% |")


def by_run(d):
    print("| Tier | Timeline | Run | Careers | Days | Dreams a day | Credits k | Earth Tech k | Promotes | Engines |")
    print("|---" * 10 + "|")
    for tier, _ in TIERS:
        for t in (0, 1, 2):
            sides = [[runs(c[t]) for c in d[tier, s].values()] for s in ("old", "new")]
            for i in range(max(len(r) for side in sides for r in side)):
                at = [[r[i] for r in side if len(r) > i] for side in sides]
                if min(map(len, at)) < 5:
                    continue
                m = lambda g: " → ".join(fmt(mean(map(g, x))) for x in at)
                print(f"| {tier} | {t + 1} | {i + 1} | {len(at[0])} → {len(at[1])} | {m(lambda r: r['days'])} | "
                      f"{m(lambda r: r['dreams'] / r['days'])} | {m(lambda r: float(r['credits']) / 1000)} | "
                      f"{m(lambda r: float(r['earth_tech']) / 1000)} | {m(lambda r: float(r['promotes']))} | {m(lambda r: r['engines'])} |")


def axes(folder):
    print("| Axis | Timeline | Fleet at wave 1 | The player's own ships | Insight made | Processors on Introspect | Credits k | Beat waves 1 / 2 / 3, of 24 |")
    print("|---" * 8 + "|")
    for axis in ("humanist", "rationalist"):
        d = {("skilled", s): careers(Path(folder) / f"{s}_{axis}.skilled.jsonl") for s in ("old", "new")}
        for t in range(3):
            waves = " → ".join("/".join(str(sum(won(c[t], n) for c in d["skilled", s].values())) for n in (1, 2, 3)) for s in ("old", "new"))
            cells = " | ".join(cell(d, "skilled", t, k) for k in ("strength", "own", "made", "procs", "credits"))
            print(f"| {axis} | {t + 1} | {cells} | {waves} |")


LEVERS = [("Shipped", "new"), ("Earth's yards x1.1", "Ly0"), ("x1.25", "Ly1"), ("x1.4", "Ly3"), ("x1.6", "Ly2"), ("Ship price x0.88", "Lp0"),
          ("x0.7", "Lp1"), ("x0.4", "Lp2"), ("Waves x0.93", "Lw0"), ("x0.85", "Lw1"), ("x0.75", "Lw3"), ("x0.65", "Lw2")]


def levers(folder):
    """First wins on 24 of the seeds, each lever alone (`levers.py`'s configs)."""
    print("| Lever | skilled, first won in timeline 1 / 2 / 3 / not by 3 | medium, 1 / 2 / 3 / 4 / 5 / not by 5 | casual, 1 to 8 / not by 8 |")
    print("|---|---|---|---|")
    for name, side in LEVERS:
        cells = []
        for tier, n, base in (("skilled", 3, "new4"), ("medium", 5, "new6"), ("casual", 8, "new8")):
            p = Path(folder) / f"{base if side == 'new' else side}.{tier}.jsonl"
            if not p.exists():
                cells.append("")
                continue
            cs = [c for s, c in careers(p).items() if s < 7887]
            first = [next((t + 1 for t, f in enumerate(c[:n]) if f["end"]["outcome"] == "won"), None) for c in cs]
            cells.append(" / ".join(str(first.count(t)) for t in [*range(1, n + 1), None]))
        print(f"| {name} | " + " | ".join(cells) + " |")


def wins(d):
    print("| Tier | Side | Timeline won first (careers of 48) | Won by the last | Beat waves 1 / 2 / 3, by timeline |")
    print("|---|---|---|---|---|")
    for tier, ts in TIERS:
        for side in ("old", "new"):
            cs = list(d[tier, side].values())
            first = [next((t + 1 for t in range(ts) if c[t]["end"]["outcome"] == "won"), None) for c in cs]
            by = ", ".join(f"{first.count(t)} in {t}" for t in range(1, ts + 1) if first.count(t)) or "none"
            waves = "; ".join("/".join(str(sum(won(c[t], n) for c in cs)) for n in (1, 2, 3)) for t in range(ts))
            print(f"| {tier} | {side} | {by} | {sum(x is not None for x in first)} | {waves} |")


if __name__ == "__main__":
    d = load(sys.argv[1])
    for what in sys.argv[2:]:
        if what == "insight":
            table(d, ["made", "kept", "paid", "procs", "points", "ac"],
                  ["Insight made", "Kept", "Paid to ATLAS", "Processors on Introspect", "Talent points", "Artificial Cognition built, %"])
        elif what == "play":
            table(d, ["credits", "et", "dreams", "promotes", "engines", "runs"],
                  ["Credits k", "Earth Tech k", "Dreams", "Promotes", "Engines at once", "Runs"])
        elif what == "strength":
            table(d, ["careers", "strength", "own", "yards", "added"],
                  ["Careers", "Fleet at wave 1", "The player's own ships", "Earth's yards", "What launches and Drydocks add"])
        elif what == "atlas":
            atlas(d)
        elif what == "runs":
            by_run(d)
        elif what == "levers":
            levers(sys.argv[1])
        elif what == "axes":
            axes(sys.argv[1])
        elif what == "wins":
            wins(d)
        else:
            sys.exit(f"no table {what}")
        print()
