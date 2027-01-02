"""Which of two reads is better, timeline by timeline: farmed `timelines --json` lines (or `handsfree
--json`'s, or `hh-sim timelines --json`'s own output), paired by seed.

    python scripts/farm_pair.py BASE=FILE ARM=FILE ...           each arm against the first side
    python scripts/farm_pair.py win NAME=FILE ...                each side's first win
    python scripts/farm_pair.py act1 BASE=FILE ARM=FILE ...      Act 1 by player, from farmed `generalist` lines

The first prints a table an arm, a row a measure and a column a timeline: the base's mean, the arm's
difference from it and, in brackets, that difference's SE. A last line names every measure that moved by
more than 3 SE, those `--keys` leaves out of the table too. It pairs the careers that both reached the
timeline (after `--stop-won` they are fewer each time: the `careers` row).

    -t A-B       only timelines A to B
    --mean A-B   one column: each career's mean over timelines A to B (`--mean 2-4` with `--keys strength`
                 is the sim tiers' measure, 433)
    --keys K,K   only the measures whose names hold K; also `paid:PROJECT` or `paid:PROJECT:GOOD` (what a
                 timeline paid into a project, credits unless GOOD is named), `excess:PROJECT:GOOD` (how much
                 of it was excess production, not a set rate), `day:PROJECT` and `quest:QUEST` (the
                 calendar day, counted from 2100, its first copy finished, over the pairs in which both sides finished
                 it) and `finished:ID` (a project or a quest: the share of careers that finished it)

`win` prints the first timeline won (the Resonator beaten): the median, the 10th to 90th percentile, how
many never won, the count by timeline, the first timelines whose waves 1 and 2 were won, and how many
careers first won both in one timeline (of those that won wave 1).

`act1` prints, for each player of the read, a row an Act 1 main quest: how many careers finished it on each
side and, over the pairs where both did, the career day; then the runs taken and the days a building was short.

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
CONTENT = Path(__file__).resolve().parent.parent / "content"
# What a `--lean` read leaves empty: blank in the table, never a false 0.
LEAN_EMPTY = ("market", "ship_funding", "projects_paid", "projects_excess")


def alert(f):
    """The percent of the shipyards' most that the alert level let them make, by wave 1."""
    levers = f["end"]["battles"][0].get("levers") if f["end"]["battles"] else None
    if not levers:
        return None
    full = float(levers["day"]["made_full"])
    return 100 * float(levers["day"]["made"]) / full if full else None


def ratio(wave):
    """The battle's ratio as its summary shows it (1 an even fight), None for a wave not fought."""
    return lambda f: next((float(b["ratio"]) for b in f["battles"] if b["wave"] == wave), None)


def even(f):
    r = ratio(1)(f)
    return None if r is None else r >= 1


def drydocks(f):
    """Orbital Drydocks finished before the arrival (`done` holds the year)."""
    arrival = f["battles"][0]["year"] if f["battles"] else 9999
    return sum(what == "project:orbital_drydock" and year < arrival for what, year in f["done"])


def introspecting(f):
    """Processors on Introspect, over the days it was open."""
    days = f["atlas"]["introspect_days"]
    return f["market"]["command_runs"].get("introspect", 0) / days if days else None


def played(f):
    """The timeline's runs (601; the last record is the next timeline's first day)."""
    return [r for r in f["market"]["runs"] if r["days"] > 2]


def days_a_run(f):
    """Over the runs boredom or the player ended: the last is cut by the arrival."""
    runs = played(f)
    return mean(r["days"] for r in runs[:-1] or runs) if runs else None


def last_run(f):
    """The days from the last run's start to the arrival, which cuts it (`days a run` leaves it out); None with no arrival fought."""
    runs = f["end"]["chronicle"]["runs"]
    if not runs or not f["battles"]:
        return None
    arrival = (f["battles"][0]["year"] - f["start_year"]) * f["days_per_year"]
    return max(0, arrival - runs[-1]["start"]["day"])


def a_day(*keys):
    """Runs of commands a day played: as a processor runs one a day, the processors on them."""
    return lambda f: sum(r.get(k, 0) for r in played(f) for k in keys) / sum(r["days"] for r in played(f)) if played(f) else None


def gardens(f):
    """The most Gardens owned at once, a mean over the runs; None for a read farmed before 657."""
    runs = [r["gardens"] for r in played(f) if "gardens" in r]
    return mean(runs) if runs else None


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
    # (657: the boredom tools, over the days played.)
    "days a run": days_a_run,
    "last run, days": last_run,
    "Dreams a day": a_day("dreams"),
    "Dream and Theorize processors": a_day("dreams", "theorizes"),
    "Gardens a run": gardens,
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
    # (659: what the alert bar took, and from what.)
    "year the alert bar filled": lambda f: f.get("alert_full"),
    "alert from Warn Earth": lambda f: f.get("warned"),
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
    # (`end.insight` is what the timeline made less what ATLAS took, without what it started with.)
    "Insight kept": lambda f: float(f["end"]["insight"]),
    "Insight made": lambda f: float(f["end"]["insight"]) + float(f["atlas"]["paid"]),
    "days a building was short": lambda f: f.get("short_days", {}).get("days"),
    "days a Data Center was short": lambda f: f.get("short_days", {}).get("processors"),
    "Insight to ATLAS": lambda f: f["atlas"]["paid"],
    "Introspect processors": introspecting,
    "talent points at the peak": lambda f: f["cortex"]["peak_spent"],
    "wave 1 ratio": ratio(1),
    "wave 2 ratio": ratio(2),
    "wave 3 ratio": ratio(3),
    "wave 1 at even or better": even,
    "waves won": lambda f: sum(b["outcome"] == "won" for b in f["end"]["battles"]),
    "timeline won": lambda f: f["end"]["outcome"] == "won",
}


KEYS = "paid:PROJECT[:GOOD], excess:PROJECT:GOOD, day:PROJECT, quest:QUEST, finished:ID"


def rows_of(file):
    return json.loads((CONTENT / file).read_text(encoding="utf-8"))


def key_measure(key):
    """A measure of one project or quest (`KEYS`); None for any other key."""
    kind, _, rest = key.partition(":")
    thing, _, good = rest.partition(":")
    files = {"paid": ["projects"], "excess": ["projects"], "day": ["projects"], "quest": ["events"], "finished": ["projects", "events"]}.get(kind)
    if not files:
        return None
    if all(row["id"] != thing for file in files for row in rows_of(f"{file}.json")):
        sys.exit(f"--keys: {key}: no {thing!r} in content/{' or '.join(files)}.json")
    if kind == "paid":
        return lambda f: f["projects_paid"].get(thing, {}).get(good or "credits", 0)
    if kind == "excess":
        if not good:
            sys.exit(f"--keys: {key}: name the good (excess:{thing}:energy)")
        return lambda f: float(f["projects_excess"].get(thing, {}).get(good, 0))

    def day(f):
        pins = {"day": ("project",), "quest": ("quest",), "finished": ("project", "quest")}[kind]
        return next((p["at"]["day"] for p in f["end"]["chronicle"]["pins"] if p["kind"] in pins and p["id"] == thing), None)

    return (lambda f: day(f) is not None) if kind == "finished" else day


def measures(keys):
    """The measures `keys` (comma-separated) name, all of them for None."""
    if keys is None:
        return MEASURES
    out = {}
    for key in keys.split(","):
        own = key_measure(key)
        found = {key: own} if own else {k: g for k, g in MEASURES.items() if key.lower() in k.lower()}
        if not found:
            sys.exit(f"--keys: no measure holds {key!r}; they are: {', '.join(MEASURES)}, {KEYS}")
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


def side(arg):
    """NAME=FILE: the name and the file."""
    name, eq, path = arg.partition("=")
    if not eq:
        sys.exit(f"{arg}: give NAME=FILE")
    return name, path


def load(arg):
    """NAME=FILE: the name, and each seed's timelines by number."""
    name, path = side(arg)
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


def act1(args):
    """Act 1's main quests by player, each arm against the first side."""
    reads = []
    for name, path in map(side, args):
        cs = careers(Path(path))
        if any("act1" not in r for r in cs.values()):
            sys.exit(f"{path}: no `act1`: not a farmed `generalist` read")
        reads.append((name, {s: {p[0]: c for p, c in zip(r["players"], r["act1"])} for s, r in cs.items()}))
    (base_name, xs), *arms = reads
    # (`done` has a slot an Act 1 quest: the chain's first ones, as content/events.json lists them.)
    titles = [e["title"] for e in rows_of("events.json") if e["category"] == "story"]
    for name, ys in arms:
        seeds = sorted(set(xs) & set(ys))
        if not seeds:
            sys.exit(f"{name} and {base_name} share no seed")
        print(f"\n{name} against {base_name}: {len(seeds)} seeds\n\n| Player | Act 1 | finished | career day |\n|---|---|---|---|")
        far = []

        def row(player, what, got, note=""):
            pairs = [(float(x), float(y)) for x, y in got if None not in (x, y)]
            print(f"| {player} | {what} | {note} | {cell(pairs)} |")
            if moved(pairs):
                far.append(f"{what} ({player})")

        for player in [p for p in xs[seeds[0]] if p in ys[seeds[0]]]:
            both = [(xs[s][player], ys[s][player]) for s in seeds]
            for i, title in enumerate(titles[:len(both[0][0]["done"])]):
                got = [[c["done"][i] and c["done"][i][2] for c in pair] for pair in both]
                counts = [sum(p[k] is not None for p in got) for k in (0, 1)]
                row(player, title, got, f"{counts[0]} → {counts[1]}")
            row(player, "runs taken", [(x["runs"], y["runs"]) for x, y in both])
            row(player, "days a building was short", [(x["short_days"]["days"], y["short_days"]["days"]) for x, y in both])
        print(f"\nMoved by more than {MOVED_SE} SE: {'; '.join(far) or 'nothing'}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("sides", nargs="+", metavar="NAME=FILE", help="or `win` or `act1`, then NAME=FILE ...")
    ap.add_argument("-t", type=span, metavar="A-B")
    ap.add_argument("--mean", type=span, metavar="A-B")
    ap.add_argument("--keys")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if args.sides[0] == "win":
        wins([load(s) for s in args.sides[1:]])
        print(*UNUSED, sep="\n", end="\n" if UNUSED else "")
        return
    if len(args.sides) < (3 if args.sides[0] == "act1" else 2):
        ap.error("give a base and at least one arm")
    if args.sides[0] == "act1":
        return act1(args.sides[1:])
    base, *arms = [load(s) for s in args.sides]
    for arm in arms:
        last = max(t for side in (base, arm) for c in side[1].values() for t in c)
        columns = [args.mean] if args.mean else [range(t, t + 1) for t in args.t or range(1, last + 1)]
        compare(base, arm, columns, measures(args.keys))
    print(*UNUSED, sep="\n", end="\n" if UNUSED else "")


if __name__ == "__main__":
    main()
