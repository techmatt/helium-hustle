"""Which of two reads is better, timeline by timeline: farmed `timelines --json` lines (or `handsfree
--json`'s, or `hh-sim timelines --json`'s own output), paired by seed.

    python scripts/farm_pair.py BASE=FILE ARM=FILE ...           each arm against the first side
    python scripts/farm_pair.py win NAME=FILE ...                each side's first win

The first prints a table an arm, a row a measure and a column a timeline: the base's mean, the arm's
difference from it and, in brackets, that difference's SE. A last line names every measure that moved by
more than 3 SE, those `--keys` leaves out of the table too. It pairs the careers that both reached the
timeline (after `--stop-won` they are fewer each time: the `careers` row).

    -t A-B       only timelines A to B
    --mean A-B   one column: each career's mean over timelines A to B (`--mean 2-4` with `--keys strength`
                 is the sim tiers' measure, 433)
    --keys K,K   only the measures whose names hold K; also `paid:PROJECT` or `paid:PROJECT:GOOD` (what a
                 timeline paid into a project, credits unless GOOD is named), `excess:PROJECT:GOOD` (how much
                 of it was excess production, not a set rate) and `day:PROJECT` (the
                 calendar day, counted from 2100, its first copy finished, over the pairs in which both sides finished it)

`win` prints the first timeline won (the Resonator beaten): the median, the 10th to 90th percentile, how
many never won, the count by timeline, the first timelines whose waves 1 and 2 were won, and how many
careers first won both in one timeline (of those that won wave 1).

The measures are `MEASURES`, each read off one record of `falls` (hh-sim's `timelines::Fall`), so it is
also the list of where a number sits in that JSON. Both end with a line for each
tool a side's tier knows and never used in the whole file, or hardly (docs/simulator.md, *A tool a tier
stopped using*). Whether two reads are the same careers at all:
scripts/farm_diff.py. Ships at the first win: scripts/falls.py.
"""

import argparse
import json
import sys
from math import ceil
from pathlib import Path
from statistics import mean, median, stdev

from falls import first_fall
from farm_diff import careers

NEVER = 99
MOVED_SE = 3
PROJECTS = Path(__file__).resolve().parent.parent / "content" / "projects.json"
# What a `--lean` read leaves empty: blank in the table, never a false 0.
LEAN_EMPTY = ("market", "ship_funding", "projects_paid", "projects_excess")


def alert(f):
    """The percent of the shipyards' most that the alert level let them make, by wave 1."""
    levers = f["end"]["battles"][0].get("levers") if f["end"]["battles"] else None
    if not levers:
        return None
    full = float(levers["day"]["made_full"])
    return 100 * float(levers["day"]["made"]) / full if full else None


def drydocks(f):
    """Orbital Drydocks finished before the arrival (`done` holds the year)."""
    arrival = f["battles"][0]["year"] if f["battles"] else 9999
    return sum(what == "project:orbital_drydock" and year < arrival for what, year in f["done"])


def introspecting(f):
    """Processors on Introspect, over the days it was open."""
    days = f["atlas"]["introspect_days"]
    return f["market"]["command_runs"].get("introspect", 0) / days if days else None


def pinned(kind):
    """How many of a kind (`research`, `project`) the timeline finished, each run's and each copy counted."""
    return lambda f: sum(p["kind"] == kind for p in f["end"]["chronicle"]["pins"])


def science(*keys):
    """Thousands of science: `labs`, `theorized`, `bought` and `other` made; `sent` and `researched` spent."""
    return lambda f: sum(float(f["science"][k]) for k in keys) / 1000


def rows(track=None):
    """Earth Tech rows reached at the end, on one track or on all (a track is id, rows reached, rows, points)."""
    return lambda f: sum(t[1] for t in f["earth_tech"]["tracks"] if track in (None, t[0]))


MEASURES = {
    "credits k": lambda f: float(f["end"]["credits_earned"]) / 1000,
    # (Less what commands cost, over the whole timeline: 585's record on.)
    "net credits k": lambda f: (float(f["end"]["credits_earned"]) - float(f["market"]["command_costs"])) / 1000,
    "Promotes": lambda f: f["market"]["promotes"],
    "command credits k": lambda f: float(f["market"]["command_credits"]) / 1000,
    "launches": lambda f: float(f["end"]["launches"]),
    "first launch day": lambda f: f["market"]["first_launch"][0] if f["market"]["first_launch"] else None,
    "runs": lambda f: f["runs"],
    "strength": lambda f: f["end"]["fleet_strength"],
    # (601: the three parts `strength` splits into; a read farmed before it has none, and shows blanks.)
    "strength: own ships": lambda f: f["fleet"]["own_strength"],
    "strength: Earth's yards": lambda f: f["fleet"]["yards_strength"],
    "strength: launches and Drydocks": lambda f: f["fleet"]["added_strength"],
    "Earth's ships": lambda f: f["fleet"]["ships"] - f["fleet"]["own_ships"],
    "own ships": lambda f: f["fleet"]["own_ships"],
    "unfinished ships k": lambda f: sum(map(float, f["ship_funding"]["left"].values())) / 1000,
    "mix %": lambda f: 100 * float(f["fleet"]["mix"]),
    "launch bonus": lambda f: f["fleet"]["launch_bonus"],
    "drydocks": drydocks,
    "alert %": alert,
    "intel rank": lambda f: f["end"]["intel_rank"],
    "Earth Tech made": lambda f: f["end"]["earth_tech_made"],
    "Earth Tech rows": rows(),
    "rows: Industry": rows("industry"),
    "rows: Aerospace": rows("space"),
    "rows: Society": rows("society"),
    "rows: Fringe": rows("fringe"),
    "science made k": science("labs", "theorized", "bought", "other"),
    "science from labs k": science("labs"),
    "science sent to Earth k": science("sent"),
    "science on research k": science("researched"),
    "research done": pinned("research"),
    "projects completed": pinned("project"),
    "Insight kept": lambda f: float(f["end"]["insight"]) - float(f["end"].get("insight_start", 0)),
    "Insight made": lambda f: float(f["end"]["insight"]) - float(f["end"].get("insight_start", 0)) + float(f["atlas"]["paid"]),
    "days a building was short": lambda f: f.get("short_days", {}).get("days"),
    "days a Data Center was short": lambda f: f.get("short_days", {}).get("processors"),
    "Insight to ATLAS": lambda f: f["atlas"]["paid"],
    "Introspect processors": introspecting,
    "talent points at the peak": lambda f: f["cortex"]["peak_spent"],
    "waves won": lambda f: sum(b["outcome"] == "won" for b in f["end"]["battles"]),
    "timeline won": lambda f: f["end"]["outcome"] == "won",
}


def project_measure(key):
    """`paid:PROJECT[:GOOD]`, `excess:PROJECT:GOOD` or `day:PROJECT`; None for any other key."""
    kind, _, rest = key.partition(":")
    project, _, good = rest.partition(":")
    if kind in ("paid", "excess", "day") and all(p["id"] != project for p in json.loads(PROJECTS.read_text(encoding="utf-8"))):
        sys.exit(f"--keys: {key}: no project {project!r} in content/projects.json")
    if kind == "paid":
        return lambda f: f["projects_paid"].get(project, {}).get(good or "credits", 0)
    if kind == "excess":
        if not good:
            sys.exit(f"--keys: {key}: name the good (excess:{project}:energy)")
        return lambda f: float(f["projects_excess"].get(project, {}).get(good, 0))
    if kind == "day":
        return lambda f: next(
            (p["at"]["day"] for p in f["end"]["chronicle"]["pins"] if p["kind"] == "project" and p["id"] == project), None
        )
    return None


def measures(keys):
    """The measures `keys` (comma-separated) name, all of them for None."""
    if keys is None:
        return MEASURES
    out = {}
    for key in keys.split(","):
        own = project_measure(key)
        found = {key: own} if own else {k: g for k, g in MEASURES.items() if key.lower() in k.lower()}
        if not found:
            sys.exit(f"--keys: no measure holds {key!r}; they are: {', '.join(MEASURES)}, paid:PROJECT[:GOOD], excess:PROJECT:GOOD, day:PROJECT")
        out.update(found)
    return out


# The lines `main` ends with, a side at a time.
UNUSED = []


def unused(name, tools):
    """hh-sim's own lines (timelines/tools.rs's `warnings`), of a farmed `--json` file."""
    for (tier, tool, unit), (used, least, timelines) in tools.items():
        if used < least:
            how = "hardly" if used else "never"
            yield f"warning: {name}: {tool} {how} used by {tier}: {ceil(used)} {unit} in {timelines:g} timelines"


def load(arg):
    """NAME=FILE: the name, and each seed's timelines by number."""
    name, eq, path = arg.partition("=")
    if not eq:
        sys.exit(f"{arg}: give NAME=FILE")
    out, tools = {}, {}
    for seed, r in careers(Path(path)).items():
        career = r.get("career") or r
        for u in career.get("tools", []):
            t = tools.setdefault((u["tier"], u["tool"], u["unit"]), [0, 0, 0])
            for i, key in enumerate(("used", "least", "timelines")):
                t[i] += float(u[key])
        falls = career.get("falls")
        if falls is None:
            sys.exit(f"{path}: seed {seed} has no `falls`: farm the read with --json")
        if career.get("lean"):
            falls = [{k: v for k, v in f.items() if k not in LEAN_EMPTY} for f in falls]
        # The engine leaves out a start of 0: timeline 1's, or any where another timeline has one. In none at
        # all, the build may not have written it (before 532), so those stay blank.
        writes = any("insight_start" in f["end"] for f in falls)
        for f in falls:
            if writes or f["end"]["number"] == 1:
                f["end"].setdefault("insight_start", 0)
        out[seed] = {f["end"]["number"]: f for f in falls}
    UNUSED.extend(unused(name, tools))
    return name, out


def span(text):
    a, _, b = text.partition("-")
    return range(int(a), int(b or a) + 1)


def number(x):
    return f"{x:,.0f}" if abs(x) >= 100 else f"{x:.1f}" if abs(x) >= 10 else f"{x:.2f}"


def value(career, timelines, get):
    """The measure's mean over those of `timelines` that have it, None if none does (or if the read
    doesn't hold the field: a `--lean` one, or an older build's)."""
    vs = []
    for t in timelines:
        try:
            vs.append(get(career[t]))
        except KeyError:
            pass
    vs = [v for v in vs if v is not None]
    return mean(map(float, vs)) if vs else None


def cell(pairs):
    if not pairs:
        return ""
    d = [y - x for x, y in pairs]
    diff = number(mean(d))
    se = f" ({number(stdev(d) / len(d) ** 0.5)})" if len(d) > 1 else ""
    return f"{number(mean(x for x, _ in pairs))} {diff if diff.startswith('-') else '+' + diff}{se}"


def moved(pairs):
    """Whether the mean difference is more than `MOVED_SE` of its SEs from 0 (the same change on every seed is)."""
    if len(pairs) < 2:
        return False
    d = [y - x for x, y in pairs]
    return abs(mean(d)) > MOVED_SE * stdev(d) / len(d) ** 0.5


def compare(base, arm, columns, wanted):
    """The table of one arm. A column is the timelines it averages over, those both careers played."""
    (base_name, xs), (arm_name, ys) = base, arm
    seeds = sorted(set(xs) & set(ys))
    if not seeds:
        sys.exit(f"{arm_name} and {base_name} share no seed")
    print(f"\n{arm_name} against {base_name}: {len(seeds)} seeds")
    for name, only in ((base_name, set(xs) - set(ys)), (arm_name, set(ys) - set(xs))):
        if only:
            print(f"left out, only in {name}: {', '.join(map(str, sorted(only)))}")
    both = {c: [(xs[s], ys[s], ts) for s in seeds if (ts := [t for t in c if t in xs[s] and t in ys[s]])] for c in columns}
    heads = [f"t{c[0]}" if len(c) == 1 else f"t{c[0]}-{c[-1]}" for c in columns]
    print("\n| Measure | " + " | ".join(heads) + " |\n|" + "---|" * (len(columns) + 1))
    print("| careers | " + " | ".join(str(len(both[c])) for c in columns) + " |")
    far = []
    for name, get in {**MEASURES, **wanted}.items():
        pairs = [[p for x, y, ts in both[c] if None not in (p := (value(x, ts, get), value(y, ts, get)))] for c in columns]
        if name in wanted:
            print(f"| {name} | " + " | ".join(map(cell, pairs)) + " |")
        at = [h for h, ps in zip(heads, pairs) if moved(ps)]
        if at:
            far.append(f"{name} ({', '.join(at)})")
    print(f"\nMoved by more than {MOVED_SE} SE: {'; '.join(far) or 'nothing'}")


def wins(sides):
    print("| Read | careers | first win, median | 10th to 90th | never | by timeline | wave 1 first won, median | wave 2, median | both at once |")
    print("|" + "---|" * 9)

    def show(t):
        return "never" if t > NEVER / 2 else f"{t:g}"

    def middle(ts):
        """The median; between a win and a career that never won, a range, not their mean."""
        ts = sorted(ts)
        low, high = ts[(len(ts) - 1) // 2], ts[len(ts) // 2]
        return f"{low} to never" if low < NEVER == high else show(median(ts))

    for name, cs in sides:
        won, waves = [], {1: [], 2: []}
        for c in cs.values():
            falls = [c[t] for t in sorted(c)]
            won.append(first_fall((f["end"]["number"], f["end"]["outcome"]) for f in falls) or NEVER)
            for wave, firsts in waves.items():
                firsts.append(next((f["end"]["number"] for f in falls for b in f["end"]["battles"]
                                    if b["wave"] == wave and b["outcome"] == "won"), NEVER))
        won.sort()
        ends = [won[min(len(won) - 1, int(p * len(won)))] for p in (0.1, 0.9)]
        by = ", ".join(f"t{t}: {won.count(t)}" for t in sorted(set(won)) if t != NEVER)
        both = sum(a == b != NEVER for a, b in zip(waves[1], waves[2]))
        print(f"| {name} | {len(won)} | {middle(won)} | {show(ends[0])} to {show(ends[1])} | {won.count(NEVER)} | {by} | "
              f"{middle(waves[1])} | {middle(waves[2])} | {both} of {len(won) - waves[1].count(NEVER)} |")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("sides", nargs="+", metavar="NAME=FILE", help="or `win`, then NAME=FILE ...")
    ap.add_argument("-t", type=span, metavar="A-B")
    ap.add_argument("--mean", type=span, metavar="A-B")
    ap.add_argument("--keys")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if args.sides[0] == "win":
        wins([load(s) for s in args.sides[1:]])
        print(*UNUSED, sep="\n", end="\n" if UNUSED else "")
        return
    if len(args.sides) < 2:
        ap.error("give a base and at least one arm")
    base, *arms = [load(s) for s in args.sides]
    for arm in arms:
        last = max(t for side in (base, arm) for c in side[1].values() for t in c)
        columns = [args.mean] if args.mean else [range(t, t + 1) for t in args.t or range(1, last + 1)]
        compare(base, arm, columns, measures(args.keys))
    print(*UNUSED, sep="\n", end="\n" if UNUSED else "")


if __name__ == "__main__":
    main()
