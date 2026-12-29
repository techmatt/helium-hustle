"""545's tables from farms of `timelines --json --stop-won` (a line a seed, the career under `career`).

    python read.py first NAME=FILE [NAME=FILE ...]    the timeline of the first win, and of the first win over waves 1 and 2
    python read.py by NAME=FILE [...]                 each timeline's fleet, over the careers not yet won before it
    python read.py pair [-t N] BASE=FILE ARM=FILE ... each arm's paired difference in fleet strength, timeline by timeline
    python read.py rows NAME=FILE [...]               Earth Tech rows reached a track, by timeline (medians)

A career with no win counts as later than every timeline played ("never"), so a median is exact while fewer
than half are never. Strength is wave 1's own record of the fleet, the mix included.
"""
import json
import sys
from statistics import mean, median, stdev

TRACKS = ("industry", "space", "society", "fringe")
HEAVY = ("dreadnought", "ranger", "carrier")
FULL = 10000  # the alert bar (scouts.concern_max)
NEVER = 99


def careers(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.strip():
                r = json.loads(line)
                out[r["seed"]] = r.get("career") or r
    return out


def won(f, wave):
    return any(b["wave"] == wave and b["outcome"] == "won" for b in f["end"]["battles"])


def first(c, test):
    return next((f["end"]["number"] for f in c["falls"] if test(f)), NEVER)


def first_win(c):
    return first(c, lambda f: f["end"]["outcome"] == "won")


def pin(f, name):
    """The year (from 2100) of the timeline's first chronicle pin `name`; none in timeline 1's Act 1."""
    days = [p["at"]["day"] for p in f["end"]["chronicle"]["pins"] if p["id"] == name and not p["at"].get("act1")]
    return min(days) / 365 if days else None


def rank3(f):
    """The year the Nationalist score first stood at rank 3 (180) in the yearly samples."""
    s = f["end"]["chronicle"]["samples"]
    return next((x["day"] / 365 for x in s if float(x.get("ideology", {}).get("nationalist", 0)) >= 180), None)


def read(f):
    b, fl = f["battles"], f["fleet"]
    lv = f["end"]["battles"][0]["levers"] if f["end"]["battles"] else {}
    ships = f["end"]["battles"][0]["start"]["ships"] if f["end"]["battles"] else []
    built = f.get("ship_funding", {}).get("built", {})
    left = f.get("ship_funding", {}).get("left", {})
    made = float(lv.get("day", {}).get("made", 0))
    full = float(lv.get("day", {}).get("made_full", 0)) or 1
    t = f["timeline_rows"]
    return {
        "strength": float(b[0]["strength"]) if b else float(fl["strength"]),
        "waves": sum(x["outcome"] == "won" for x in b),
        "won": f["end"]["outcome"] == "won",
        "ships": fl["ships"],
        "own": sum(n for k, n in built.items() if k.startswith("ship_")),
        "own hv": sum(n for k, n in built.items() if k[5:] in HEAVY),
        "heavies": sum(s in HEAVY for s in ships),
        "hv left": sum(float(n) > 0 for k, n in left.items() if k[5:] in HEAVY),
        "mix": 100 * float(fl["mix"]),
        "launches": float(f["end"]["launches"]),
        "bonus": float(fl["launch_bonus"]),
        "credits k": float(f["end"]["credits_earned"]) / 1000,
        "alert %": 100 * made / full,
        "tele yr": pin(f, "deep_space_telescope"),
        "rank3 yr": rank3(f),
        "intel": f["end"]["intel_rank"],
        "control %": 100 * float(f["earth_tech"]["control"]),
        **{k[:3]: n for k, n in t.items()},
    }


def rows_of(f):
    return {t[0]: t[1] for t in f["earth_tech"]["tracks"]}


def load(path):
    cs = careers(path)
    for c in cs.values():
        for f in c["falls"]:
            f["timeline_rows"] = rows_of(f)
    return cs


def show(n):
    return "never" if n >= NEVER else f"{n:g}"


def spread(xs):
    xs = sorted(xs)
    n = len(xs)
    q = lambda p: xs[min(n - 1, int(p * n))]
    return f"{show(median(xs))} | {show(q(.1))} to {show(q(.9))} | {show(q(.25))} to {show(q(.75))}"


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("first", "by", "pair", "rows"):
        sys.exit(__doc__)
    cmd, args, top = sys.argv[1], sys.argv[2:], None
    if args[0] == "-t":
        top, args = int(args[1]), args[2:]
    sides = [(a.split("=", 1)[0], load(a.split("=", 1)[1])) for a in args]
    if cmd == "first":
        print("| Player | Careers | First win: median | 10th to 90th | Middle half | Never | First wave 1 won | First wave 2 won | Wins by timeline |")
        print("|---|---|---|---|---|---|---|---|---|")
        for name, cs in sides:
            w = [first_win(c) for c in cs.values()]
            one, two = ([first(c, lambda f: won(f, i)) for c in cs.values()] for i in (1, 2))
            by = " ".join(f"{t}:{w.count(t)}" for t in sorted(set(w)) if t < NEVER)
            print(f"| {name} | {len(w)} | {spread(w)} | {w.count(NEVER)} | {show(median(one))} | {show(median(two))} | {by} |")
    elif cmd == "by":
        for name, cs in sides:
            print(f"\n**{name}**\n")
            head = None
            for t in range(1, 1 + max(len(c["falls"]) for c in cs.values())):
                fs = [read(f) for c in cs.values() if first_win(c) >= t for f in c["falls"] if f["end"]["number"] == t]
                if not fs:
                    continue
                if not head:
                    head = list(fs[0])
                    print("| T | n | " + " | ".join(head) + " |\n|" + "---|" * (len(head) + 2))
                cells = []
                for k in head:
                    v = [float(x[k]) for x in fs if x[k] is not None]
                    cells.append("" if not v else f"{mean(v):,.0f}" if max(map(abs, v)) >= 20 else f"{mean(v):.2f}")
                print(f"| {t} | {len(fs)} | " + " | ".join(cells) + " |")
    elif cmd == "pair":
        (bn, base), arms = sides[0], sides[1:]
        most = top or 4
        print(f"| Arm (against {bn}) | " + " | ".join(f"Timeline {t}" for t in range(2, most + 1)) + " | First win |")
        print("|---|" + "---|" * most)
        means = lambda cs, t: [read(c["falls"][t - 1])["strength"] for c in cs.values() if len(c["falls"]) >= t]
        print(f"| {bn} | " + " | ".join(f"{mean(means(base, t)):.0f}" if means(base, t) else "" for t in range(2, most + 1)) + f" | {spread([first_win(c) for c in base.values()])} |")
        for name, cs in arms:
            cells = []
            for t in range(2, most + 1):
                d = [read(cs[s]["falls"][t - 1])["strength"] - read(base[s]["falls"][t - 1])["strength"]
                     for s in cs if s in base and len(cs[s]["falls"]) >= t and len(base[s]["falls"]) >= t]
                cells.append(f"{mean(d):+.0f} ({stdev(d) / len(d) ** .5:.0f}; {len(d)})" if len(d) > 1 else "")
            print(f"| {name} | " + " | ".join(cells) + f" | {spread([first_win(c) for c in cs.values()])} |")
    else:
        print("| Player | Timeline | Careers | " + " | ".join(t.title() for t in TRACKS) + " | Most of any career |\n|---|---|---|---|---|---|---|---|")
        for name, cs in sides:
            for t in range(1, 1 + max(len(c["falls"]) for c in cs.values())):
                fs = [f["timeline_rows"] for c in cs.values() if first_win(c) >= t for f in c["falls"] if f["end"]["number"] == t]
                if fs:
                    print(f"| {name} | {t} | {len(fs)} | " + " | ".join(show(median(r.get(k, 0) for r in fs)) for k in TRACKS)
                          + " | " + ", ".join(str(max(r.get(k, 0) for r in fs)) for k in TRACKS) + " |")


if __name__ == "__main__":
    main()
