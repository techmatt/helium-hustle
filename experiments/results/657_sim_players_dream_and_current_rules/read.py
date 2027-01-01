"""The write-up's tables, from the farmed `timelines --json` files (657).

    python experiments/results/657_sim_players_dream_and_current_rules/read.py DIR [play|economy|strength|moved|bars ...]

DIR holds SIDE.TIER.AXIS.jsonl (kept: the README says where): `old` and `new` players, and the skilled Humanist held
to `one` and `three` processors on Dream. The measures are scripts/farm_pair.py's.
"""

import json
import sys
from functools import cache
from pathlib import Path
from statistics import mean, stdev

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from farm_pair import MEASURES  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

READS = [("nationalist", "skilled"), ("nationalist", "medium"), ("nationalist", "casual"),
         ("humanist", "skilled"), ("humanist", "medium"), ("humanist", "casual"),
         ("rationalist", "skilled"), ("rationalist", "medium"), ("rationalist", "casual")]
PLAY = [("Days a run", "days a run"), ("Runs", "runs"), ("Dreams a day", "Dreams a day"),
        ("Dream and Theorize processors", "Dream and Theorize processors"), ("Gardens at once", "Gardens a run"),
        ("Introspect processors", "Introspect processors")]
ECONOMY = [("Credits k", "credits k"), ("Insight made", "Insight made"), ("Insight kept", "Insight kept"),
           ("Talent points", "talent points at the peak"), ("Earth Tech made", "Earth Tech made")]
STRENGTH = [("Fleet at wave 1", "strength"), ("The player's own ships", "strength: own ships"),
            ("Earth's yards", "strength: Earth's yards"), ("What launches and Drydocks add", "strength: launches and Drydocks"),
            ("Waves won", "waves won")]


@cache
def load(folder, side, tier, axis):
    path = Path(folder) / f"{side}.{tier}.{axis}.jsonl"
    lines = [json.loads(x) for x in path.read_text(encoding="utf-8").splitlines() if x.startswith("{")]
    return {x["seed"]: (x.get("career") or x)["falls"] for x in lines}


def like(c, t):
    """Whether timeline `t` is there and an ordinary one: after a second win the calendar is cut short (a later
    act's), and nothing in it compares."""
    return len(c) > t and sum(f["end"]["outcome"] == "won" for f in c[:t]) < 2


def pairs(a, b, t, key):
    """The measure on both sides, seed by seed."""
    get = MEASURES[key]
    both = [(get(a[s][t]), get(b[s][t])) for s in sorted(b) if s in a and like(a[s], t) and like(b[s], t)]
    return [(float(x), float(y)) for x, y in both if x is not None and y is not None]


def diff(ps):
    """The paired difference's mean and SE."""
    d = [y - x for x, y in ps]
    return mean(d), stdev(d) / len(d) ** 0.5


def fmt(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.1f}" if abs(x) >= 10 else f"{x:.2f}"


def signed(d, se):
    return f"{'+' if d >= 0 else '−'}{fmt(abs(d))} ({fmt(se)})"


def cell(ps):
    """old → new, a star when the paired difference is past 3 SE."""
    if len(ps) < 2:
        return ""
    d, se = diff(ps)
    return f"{fmt(mean(x for x, _ in ps))} → {fmt(mean(y for _, y in ps))}{'*' if abs(d) > 3 * se else ''}"


def sides(folder):
    for axis, tier in READS:
        old, new = load(folder, "old", tier, axis), load(folder, "new", tier, axis)
        for t in range(max(map(len, new.values()))):
            if len(pairs(old, new, t, "strength")) > 1:
                yield axis, tier, t, old, new


def table(folder, cols):
    print("| Axis | Tier | Timeline | Careers | " + " | ".join(h for h, _ in cols) + " |")
    print("|---" * (len(cols) + 4) + "|")
    for axis, tier, t, old, new in sides(folder):
        cells = " | ".join(cell(pairs(old, new, t, k)) for _, k in cols)
        print(f"| {axis} | {tier} | {t + 1} | {len(pairs(old, new, t, 'strength'))} | {cells} |")


def moved(folder):
    shown = {k for cols in (PLAY, ECONOMY, STRENGTH) for _, k in cols}
    print(f"| Measure | Moved past 3 SE in, of {len(list(sides(folder)))} timelines read | Where it moved furthest in SEs |")
    print("|---|---|---|")
    out = []
    for key in MEASURES:
        if key in shown:
            continue
        hits = []
        for axis, tier, t, old, new in sides(folder):
            ps = pairs(old, new, t, key)
            if len(ps) < 2:
                continue
            d, se = diff(ps)
            if abs(d) > 3 * se:
                hits.append((abs(d) / se if se else 99, f"{tier} {axis}, timeline {t + 1}: {cell(ps)[:-1]}"))
        if hits:
            out.append((len(hits), f"| {key} | {len(hits)} | {max(hits)[1]} |"))
    for _, row in sorted(out, key=lambda x: -x[0]):
        print(row)


def bars(folder):
    print("New less old, paired (SE):\n")
    print("| Axis | Tier | Timeline | Fleet strength | Credits k |\n|---|---|---|---|---|")
    for axis, tier, t, old, new in sides(folder):
        cells, short = [], ""
        for key in ("strength", "credits k"):
            d, se = diff(pairs(old, new, t, key))
            short = " WEAKER" if d < -se else short
            cells.append(signed(d, se))
        print(f"| {axis} | {tier} | {t + 1} | {' | '.join(cells)}{short} |")
    print("\nThe tiers' order, fleet strength, Nationalist, paired (SE):\n")
    print("| Timeline | Medium over casual | Skilled over medium |\n|---|---|---|")
    new = {tier: load(folder, "new", tier, "nationalist") for tier in ("casual", "medium", "skilled")}
    for t in range(max(map(len, new["casual"].values()))):
        print(f"| {t + 1} | " + " | ".join(signed(*diff(pairs(new[a], new[b], t, "strength")))
                                            for a, b in (("casual", "medium"), ("medium", "skilled"))) + " |")
    print("\nProcessors on Dream at most, skilled Humanist, against the chosen two, paired (SE):\n")
    print("| At most | Timeline | Dreams a day | Days a run | Fleet strength | Credits k | Waves won |\n|---|---|---|---|---|---|---|")
    two = load(folder, "new", "skilled", "humanist")
    for side in ("one", "three"):
        arm = load(folder, side, "skilled", "humanist")
        for t in range(3):
            print(f"| {side} | {t + 1} | " + " | ".join(signed(*diff(pairs(two, arm, t, k)))
                  for k in ("Dreams a day", "days a run", "strength", "credits k", "waves won")) + " |")


if __name__ == "__main__":
    what = sys.argv[2:] or ["play", "economy", "strength", "moved", "bars"]
    for w in what:
        if w in ("play", "economy", "strength"):
            table(sys.argv[1], {"play": PLAY, "economy": ECONOMY, "strength": STRENGTH}[w])
        elif w == "moved":
            moved(sys.argv[1])
        elif w == "bars":
            bars(sys.argv[1])
        else:
            sys.exit(f"no table {w}")
        print()
