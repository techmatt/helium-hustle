"""576's tables from farms of `timelines --timelines 3 --ideology nationalist --json` (arms.sh; files TIER.OPTION.ARM.jsonl).

    python read.py worth DIR [TIER...]             each option's always, own and other arms against never promoting (paired by seed, SE in brackets)
    python read.py displaced DIR [TIER...]         runs of each command a timeline, each arm less never promoting (mean of timelines 2 and 3)
    python read.py pair OLD.jsonl NEW.jsonl [...]  every measure by timeline: the first file's mean, then each other's change
    python read.py all OLD.jsonl NEW.jsonl         every number in a timeline's record that moved by more than 3 SE
    python read.py wins FILE.jsonl [...]           the first win over each arrival wave, by timeline (`--stop-won` farms)

An option that leaves the demand cap alone shares today's never arm; one that raises it to C shares `c=C`'s.
Launch pay falls and rises with the credits record too, so a later timeline's gain includes what an earlier one's credits added.
Net credits are those earned less what commands cost (Promote's credits, the power and science bought); `after science`
also takes off Trade Promotion's science at 15 credits each, what Buy Science charges, but for the extra science already
bought. Commands' costs are counted only from the first ship class on sale, so timeline 1's first ~5,400 of 17,520 days
leave them out: its net flatters a promoting arm. `*` is past 3 SE.
"""
import json
import re
import sys
from collections import Counter
from pathlib import Path
from statistics import mean, stdev

F = float


def net(f):
    return F(f["end"]["credits_earned"]) - F(f["ship_funding"]["command_spend"])


def bought(f):
    return f["market"]["research_bought"][1]


def days(f):
    return f["market"]["days"]


EACH = {
    "Credits earned": lambda f: F(f["end"]["credits_earned"]),
    "Credits net of commands": net,
    "Launch credits": lambda f: F(f["market"]["launch_credits"]),
    "Science made (labs, Theorize)": lambda f: F(f["science"]["labs"]) + F(f["science"]["theorized"]),
    "Science spent on research": lambda f: F(f["science"]["researched"]),
    "Earth Tech made": lambda f: F(f["end"]["earth_tech_made"]),
    "Insight made": lambda f: F(f["atlas"]["insight_gained"]),
    "Trade Promotion bought": bought,
    "Promotes": lambda f: F(f["market"]["promotes"]),
    "Promotes a day": lambda f: F(f["market"]["promotes"]) / days(f),
    "Launches": lambda f: F(f["end"]["launches"]),
    "Credits a launch": lambda f: F(f["market"]["launch_credits"]) / max(1, F(f["end"]["launches"])),
    "Level at launch, %": lambda f: 100 * F(f["market"].get("sold_level", 0)) / max(1, f["market"].get("sales", 0)),
    "Demand at launch, %": lambda f: 100 * F(f["market"].get("sold_demand", 0)) / max(1, f["market"].get("sales", 0)),
    "Arbitrage Engines built": lambda f: f["spent"].get("arbitrage_engine", {}).get("copies", 0),
    "Speculators took, credits": lambda f: F(f["market"]["take"]),
    "Own ships built": lambda f: f["ships_built"],
    "Fleet strength at the arrival": lambda f: F(f["fleet"]["strength"]),
    "Waves won": lambda f: sum(b["outcome"] == "won" for b in f["battles"]),
}


def load(path):
    rows = map(json.loads, Path(path).read_text(encoding="utf-8").splitlines())
    return {r["seed"]: {f["end"]["number"]: f for f in (r.get("career") or r)["falls"]} for r in rows}


def show(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.2f}" if abs(x) < 10 else f"{x:.1f}"


def moved(d, k=1):
    m, se = mean(d), stdev(d) / len(d) ** 0.5
    s = (lambda x: f"{x / 1000:.0f}k") if k > 1 else show
    return f"{'+' if m >= 0 else '-'}{s(abs(m))} ({s(se)}){' *' if abs(m) > 3 * se else ''}"


def pair(paths):
    base, *arms = [load(p) for p in paths]
    print("| | Timeline 1 | Timeline 2 | Timeline 3 |\n|---|---|---|---|")
    for name, get in EACH.items():
        cells = []
        for t in (1, 2, 3):
            seeds = [s for s in base if t in base[s] and all(t in a.get(s, {}) for a in arms)]
            cells.append(show(mean(get(base[s][t]) for s in seeds)) + " → "
                         + ", ".join(moved([get(a[s][t]) - get(base[s][t]) for s in seeds]) for a in arms))
        print(f"| {name} | " + " | ".join(cells) + " |")


def arms(d):
    """(tier, option, arm) -> file."""
    out = {}
    for p in Path(d).glob("*.jsonl"):
        tier, rest = p.name[:-6].split(".", 1)
        out[(tier, *rest.rsplit(".", 1))] = p
    return out


def never(tier, o):
    """The never arm option `o` is read against: the one under its demand cap."""
    cap = re.search(r"(?:^|,)c=([\d.]+)", o)
    return (tier, f"c={cap[1]}" if cap else "today", "never")


def displaced(d, tiers):
    files = arms(d)
    for tier in tiers or ("medium", "skilled"):
        keys = [k for k in sorted(files) if k[0] == tier and k[2] != "never" and never(tier, k[1]) in files]
        runs = {}
        for k in {*keys, *(never(tier, k[1]) for k in keys)}:
            r = load(files[k])
            t = Counter()
            for c in r.values():
                for n in (2, 3):
                    for cmd, x in c[n]["market"]["command_runs"].items():
                        t["promote" if cmd.startswith("promote") else cmd] += x / 2 / len(r)
            runs[k] = t
        base = runs[(tier, "today", "never")]
        cmds = [c for c, _ in base.most_common() if any(abs(runs[k][c] - runs[never(tier, k[1])][c]) >= 100 for k in keys)]
        print(f"\n**{tier}**\n\n| Option | Arm | Promote | " + " | ".join(cmds) + " |\n" + "|---" * (len(cmds) + 3) + "|")
        print("| today | never, runs a timeline | 0 | " + " | ".join(f"{base[c]:,.0f}" for c in cmds) + " |")
        for k in keys:
            n = runs[never(tier, k[1])]
            print(f"| {k[1]} | {k[2]} | {runs[k]['promote']:,.0f} | " + " | ".join(f"{runs[k][c] - n[c]:+,.0f}" for c in cmds) + " |")


def worth(d, tiers):
    files = arms(d)
    cache = {}
    get = lambda k: cache.setdefault(k, load(files[k]))
    for tier in tiers or ("medium", "skilled"):
        print(f"\n**{tier}**, against never promoting under the same cap (timelines 1 / 2 / 3)\n")
        print("| Option | Arm | Trade Promotion bought | Promotes | Net credits | After its science | Earth Tech made | Fleet strength | Launches | Credits a launch |")
        print("|---|---|---|---|---|---|---|---|---|---|")
        for t, o, a in sorted(k for k in files if k[0] == tier):
            if a == "never" and o == "today":
                continue
            nev = (tier, "today", "never") if a == "never" else never(tier, o)
            if nev not in files:
                continue
            sci = F((re.search(r"(?:^|,)s=(\d+)", o) or [0, 1500])[1])
            base, arm = get(nev), get((t, o, a))
            cols = [[] for _ in range(8)]
            for n in (1, 2, 3):
                ss = [s for s in base if n in base[s] and n in arm.get(s, {})]
                ab = [(base[s][n], arm[s][n]) for s in ss]
                cols[0].append(f"{mean(bought(b) for _, b in ab):.1f}")
                cols[1].append(f"{mean(b['market']['promotes'] for _, b in ab):,.0f}")
                cols[2].append(moved([net(b) - net(x) for x, b in ab], 1000))
                cols[3].append(moved([net(b) - net(x) - 15 * (sci * (bought(b) - bought(x)) - (F(b["science"]["bought"]) - F(x["science"]["bought"]))) for x, b in ab], 1000))
                for c, m in ((4, "Earth Tech made"), (5, "Fleet strength at the arrival"), (6, "Launches"), (7, "Credits a launch")):
                    cols[c].append(moved([EACH[m](b) - EACH[m](x) for x, b in ab]))
            print(f"| {o} | {a}{' (against today)' if a == 'never' else ''} | " + " | ".join(" / ".join(c) for c in cols) + " |")


def flat(x, at=""):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from flat(v, f"{at}.{k}" if at else k)
    elif isinstance(x, (int, float, str)) and not isinstance(x, bool):
        try:
            yield at, F(x)
        except ValueError:
            pass


def everything(paths):
    base, arm = (load(p) for p in paths)
    for t in (1, 2, 3):
        a = {s: dict(flat(base[s][t])) for s in base if t in base[s]}
        b = {s: dict(flat(arm[s][t])) for s in arm if t in arm[s]}
        out = []
        for k in sorted({k for r in (*a.values(), *b.values()) for k in r}):
            d = [b[s].get(k, 0) - a[s].get(k, 0) for s in a if s in b]
            se = stdev(d) / len(d) ** 0.5
            if se and abs(mean(d)) > 3 * se:
                out.append((abs(mean(d)) / se, k, mean(r.get(k, 0) for r in a.values()), mean(d), se))
        print(f"Timeline {t}: {len(out)} moved")
        for z, k, m, d, se in sorted(out, reverse=True):
            print(f"  {k:52} {show(m):>12} {d:+14,.2f} ({se:,.2f}) z {z:.0f}")


def wins(paths):
    print("| Read | Careers | First win over wave 1 | Wave 2 | Wave 3 | The Resonator |\n|---|---|---|---|---|---|")
    for p in paths:
        r = load(p)
        first = lambda ok: ", ".join(f"{t}: {n}" for t, n in sorted(Counter(
            next((t for t in sorted(c) if ok(c[t])), 99) for c in r.values()).items())).replace("99:", "never:")
        won = lambda i: lambda f: len(f["battles"]) > i and f["battles"][i]["outcome"] == "won"
        print(f"| {Path(p).stem} | {len(r)} | {first(won(0))} | {first(won(1))} | {first(won(2))} | {first(lambda f: f['end']['outcome'] == 'won')} |")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    todo, *rest = sys.argv[1:] or [""]
    if todo == "worth" and rest:
        worth(rest[0], rest[1:])
    elif todo == "displaced" and rest:
        displaced(rest[0], rest[1:])
    elif todo == "pair" and len(rest) >= 2:
        pair(rest)
    elif todo == "all" and len(rest) == 2:
        everything(rest)
    elif todo == "wins" and rest:
        wins(rest)
    else:
        sys.exit(__doc__)
