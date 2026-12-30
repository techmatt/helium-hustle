"""574's tables from farms of `timelines --timelines 3 --ideology nationalist --json` (a line a seed).

    python read.py pair OLD.jsonl NEW.jsonl [...]   by timeline: the first file's mean, then each other's change, paired by seed (SE)
    python read.py all OLD.jsonl NEW.jsonl          every other number in a timeline's record that moved by more than 3 SE
    python read.py run BASE.jsonl ARM.jsonl TR      one run's Trade Promotion against none: timeline T, run R (34: timeline 3's run 4)

`net` is credits earned less what commands cost: `credits_earned` is gross of Promote's own 3 credits, Buy Power and the like.
"""
import json
import sys
from pathlib import Path
from statistics import mean, stdev

F = float
EACH = {
    "Credits earned": lambda f: F(f["end"]["credits_earned"]),
    "Credits net of commands": lambda f: net(f),
    "Science made (labs, Theorize)": lambda f: F(f["science"]["labs"]) + F(f["science"]["theorized"]),
    "Science spent on research": lambda f: F(f["science"]["researched"]),
    "Earth Tech made": lambda f: F(f["end"]["earth_tech_made"]),
    "Trade Promotion bought": lambda f: f["market"]["research_bought"][1],
    "Promotes": lambda f: F(f["market"]["promotes"]),
    "Launches": lambda f: F(f["end"]["launches"]),
    "Arbitrage Engines built": lambda f: f["spent"].get("arbitrage_engine", {}).get("copies", 0),
    "Speculators took, credits": lambda f: F(f["market"]["take"]),
    "Own ships built": lambda f: f["ships_built"],
    "Fleet strength at the arrival": lambda f: F(f["fleet"]["strength"]),
    "Waves won": lambda f: sum(b["outcome"] == "won" for b in f["battles"]),
    "Timelines won": lambda f: f["end"]["outcome"] == "won",
}


def net(f):
    return F(f["end"]["credits_earned"]) - F(f["ship_funding"]["command_spend"])


def load(path):
    rows = map(json.loads, Path(path).read_text(encoding="utf-8").splitlines())
    return {r["seed"]: {f["end"]["number"]: f for f in (r.get("career") or r)["falls"]} for r in rows}


def show(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.2f}" if abs(x) < 10 else f"{x:.1f}"


def moved(d):
    se = stdev(d) / len(d) ** 0.5
    return f"{'+' if mean(d) >= 0 else '-'}{show(abs(mean(d)))} ({show(se)}){' *' if abs(mean(d)) > 3 * se else ''}"


def pair(paths):
    base, *arms = [load(p) for p in paths]
    print("| | Timeline 1 | Timeline 2 | Timeline 3 |\n|---|---|---|---|")
    for name, get in EACH.items():
        cells = []
        for t in (1, 2, 3):
            seeds = [s for s in base if t in base[s] and all(t in a.get(s, {}) for a in arms)]
            cells.append(show(mean(get(base[s][t]) for s in seeds)) + " → " + ", ".join(moved([get(a[s][t]) - get(base[s][t]) for s in seeds]) for a in arms))
        print(f"| {name} | " + " | ".join(cells) + " |")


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


def one_run(base, arm, tr):
    t, r = int(tr[0]), int(tr[1:])
    base, arm = load(base), load(arm)
    runs = lambda f: f["end"]["chronicle"]["runs"]
    pairs = [(base[s][t], arm[s][t]) for s in base if t in base[s] and t in arm.get(s, {})]
    pairs = [(a, b) for a, b in pairs if min(len(runs(a)), len(runs(b))) >= r and b["market"]["research_bought"][1] > a["market"]["research_bought"][1]]
    d = lambda get: moved([get(b) - get(a) for a, b in pairs])
    print(f"| T{t} run {r} | {len(pairs)} | {mean(F(b['market']['promotes']) - F(a['market']['promotes']) for a, b in pairs):,.0f} | "
          f"{d(lambda f: F(f['end']['credits_earned']))} | {d(net)} | {d(lambda f: F(f['end']['earth_tech_made']))} | {d(lambda f: F(f['fleet']['strength']))} |")


if __name__ == "__main__":
    todo, *rest = sys.argv[1:] or [""]
    if todo == "pair" and len(rest) >= 2:
        pair(rest)
    elif todo == "all" and len(rest) == 2:
        everything(rest)
    elif todo == "run" and len(rest) == 3:
        one_run(*rest)
    else:
        sys.exit(__doc__)
