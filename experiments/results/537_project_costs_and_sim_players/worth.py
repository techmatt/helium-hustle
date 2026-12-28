"""Every Act 2 project's worth: funded from a timeline's start, from a third and from two thirds of it, against never (537).

worth.py play EXE PLAYER AXIS TL FIRST N [PROJECT ...]   plays the arms with arms.py (states first), skipping files there
worth.py given EXE PLAYER AXIS TL FIRST N [PROJECT ...]  the same arms with the project's Earth Tech row given at the timeline's start
worth.py table PLAYER AXIS TL FIRST [PROJECT ...]        the table, off those files (`PROJECT@` for the given arms)

An arm names its project by its place in content/projects.json (`want_project=N`, `no_project=N`). One behind an
Earth Tech row has the row's track ticked until it is reached (`want_row=1`) in its funded arms, and one behind a
rank plays the timeline for rank 5 (`act2_rank=5`) in all of its arms, `never` included.
"""
import json
import os
import sys
from statistics import mean, median, stdev

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms  # noqa: E402

ROWS = json.load(open("content/projects.json", encoding="utf-8"))
OWN = {p["id"]: i + 1 for i, p in enumerate(ROWS) if p.get("group") != "ships" and p["id"] != "dyson_sphere"}
YEARS = {"start": 0, "third": 33, "late": 67}
# What launching a unit of each good earned the players: base value, what a load of it fetches before demand.
SHIP = json.load(open("configs/baseline.json", encoding="utf-8"))


def ranked(p):
    return ROWS[OWN[p] - 1]["unlock"]["type"] == "ideology_rank"


def rowed(p):
    return ROWS[OWN[p] - 1]["unlock"]["type"] == "earth_tech"


def knobs(p, arm):
    given, p = p.endswith("@"), p.rstrip("@")
    n = OWN[p]
    out = [f"no_project={n}"] if arm == "never" else [f"want_project={n}", f"want_year={YEARS[arm]}"]
    if arm != "never" and rowed(p) and not given:
        out.append("want_row=1")
    if ranked(p):
        out.append("act2_rank=5")
    return "+".join(out)


def path(player, axis, tl, p, arm, first):
    return f"{arms.OUT}/arms/{player}.{axis}.t{tl}.{p}-{arm}.{first}.jsonl"


def paid_year(fall, p):
    at = [q["at"]["day"] for q in fall["end"]["chronicle"]["pins"] if q["kind"] == "project" and q["id"] == p]
    return min(at) / 365 if at else None


def values():
    found = {}

    def walk(x):
        if isinstance(x, dict):
            if "base_values" in x:
                found.update({k: float(v) for k, v in x["base_values"].items()})
            for v in x.values():
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(SHIP)
    return found


def se(d):
    return stdev(d) / len(d) ** 0.5 if len(d) > 1 else 0.0


def table(player, axis, tl, first, projects):
    base = values()
    print(f"{player} {axis} timeline {tl}, seeds from {first}: arm minus never (SE)")
    for name in projects:
        p = name.rstrip("@")
        f = path(player, axis, tl, name, "never", first)
        if not os.path.exists(f):
            continue
        never = arms.load(f)
        print(f"{name}: never {mean(arms.of(x, 'credits') for x in never.values()) / 1000:.0f}k, fleet {mean(arms.of(x, 'fleet') for x in never.values()):.0f}")
        for arm in YEARS:
            f = path(player, axis, tl, name, arm, first)
            if not os.path.exists(f):
                continue
            a = arms.load(f)
            seeds = sorted(set(a) & set(never))
            years = [y for y in (paid_year(a[s], p) for s in seeds) if y is not None]
            cost = mean(arms.paid(a[s], p).get("credits", 0) for s in seeds)
            goods = mean(sum(n * base[r] for r, n in arms.paid(a[s], p).items() if r in base) for s in seeds)
            cells = []
            for k in ("credits", "fleet", "insight", "tech"):
                d = [arms.of(a[s], k) - arms.of(never[s], k) for s in seeds]
                scale = 1000 if k == "credits" else 1
                cells.append(f"{k} {mean(d) / scale:+.0f} ({se(d) / scale:.0f})")
            gain = mean(arms.of(a[s], "credits") - arms.of(never[s], "credits") for s in seeds)
            print(f"  {arm:5} done {len(years):2}/{len(seeds)} year {median(years) if years else 0:3.0f} | {' | '.join(cells)} | paid {cost / 1000:.1f}k + goods {goods / 1000:.1f}k | net {(gain - cost) / 1000:+.0f}k")


def main():
    a = sys.argv[1:]
    if a[0] in ("play", "given"):
        exe, player, axis, tl, first, n = os.path.abspath(a[1]), a[2], a[3], int(a[4]), int(a[5]), int(a[6])
        arms.states(exe, player, axis, tl, first, n)
        if a[0] == "given":
            for p in a[7:] or [p for p in OWN if rowed(p)]:
                row = ["--row", ROWS[OWN[p] - 1]["unlock"]["tech"]]
                arms.run(exe, player, axis, tl, first, n, [f"{p}@-{arm}={knobs(p + '@', arm)}" for arm in ("never", *YEARS)], row)
            print("PLAYED given", player, axis, tl, flush=True)
            return
        todo = [f"{p}-{arm}={knobs(p, arm)}" for p in (a[7:] or OWN) for arm in ("never", *YEARS)]
        arms.run(exe, player, axis, tl, first, n, todo)
        print("PLAYED", player, axis, tl, flush=True)
    else:
        table(a[1], a[2], int(a[3]), int(a[4]), a[5:] or list(OWN))


if __name__ == "__main__":
    main()
