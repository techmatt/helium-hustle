"""tables.py science,items,credits,launches FILE...: the read's tables in Markdown, one row a file and timeline
(farm reads of `timelines --timelines 4 --json` without --lean)."""
import json
import sys
from collections import defaultdict


def num(x):
    return float(x) if x not in (None, "") else 0.0


def kilo(x):
    return f"{x / 1000:,.0f}k"


def careers(p):
    rows = [json.loads(line) for line in open(p, encoding="utf-8") if line.strip()]
    return [r.get("career", r) for r in rows]


def label(p):
    n = p.replace("\\", "/").split("/")[-1].split(".")
    return n[1] + (f" ({n[2]})" if n[2] != "n" else "")


def table(head, rows):
    print("| " + " | ".join(head) + " |\n|" + "---|" * len(head))
    for r in rows:
        print("| " + " | ".join(str(c) for c in r) + " |")
    print()


def groups(files):
    for p in files:
        cs = careers(p)
        for t in (2, 3, 4):
            fs = [x for c in cs for x in c["falls"] if x["end"]["number"] == t]
            yield p, t, fs, sum(x["runs"] for x in fs)


def science(files):
    rows = []
    for p, t, fs, runs in groups(files):
        s = lambda k: sum(num(x["science"].get(k)) for x in fs) / runs
        rows.append([label(p), t, f"{runs / len(fs):.1f}"]
                    + [f"{s(k):,.0f}" for k in ("labs", "theorized", "bought", "researched", "sent")]
                    + [f"{sum(x['science']['labs_peak'] for x in fs) / len(fs):.1f}"])
    table(["Player", "Timeline", "Runs", "Labs", "Theorize", "Bought", "Paid for research", "Sent to Earth Tech",
           "Most labs"], rows)


def items(files):
    got, share, heads = {}, defaultdict(float), []
    for p in files:
        fs = [x for c in careers(p) for x in c["falls"] if 2 <= x["end"]["number"] <= 4]
        runs = sum(x["runs"] for x in fs)
        heads.append(label(p))
        for x in fs:
            for i, (n, d) in x["science"]["items"].items():
                e = got.setdefault((label(p), i), [0, 0, runs])
                e[0] += n
                e[1] += d
    for (_, i), (n, _, r) in got.items():
        share[i] += n / r
    cost = {x["id"]: (x["name"], float(x["cost"])) for x in json.load(open("content/research.json", encoding="utf-8"))}

    def cell(h, i):
        e = got.get((h, i))
        return f"{100 * e[0] / e[2]:.0f}%, day {e[1] / e[0]:,.0f}" if e else "never"

    order = sorted(cost, key=lambda i: -share.get(i, 0))
    table(["Research", "Science"] + heads,
          [[cost[i][0], f"{cost[i][1]:,.0f}"] + [cell(h, i) for h in heads] for i in order if share.get(i)])
    print("Never bought in timelines 2-4: " + ", ".join(cost[i][0] for i in order if not share.get(i)) + ".\n")


def credits(files):
    rows = []
    for p, t, fs, runs in groups(files):
        mean = lambda f: sum(f(x) for x in fs) / runs
        paid = lambda x, on: sum(num(v) for k, v in x["ship_funding"]["credits_to"].items() if on(k))
        earned = mean(lambda x: num(x["end"]["credits_earned"]))
        ships = mean(lambda x: paid(x, lambda k: k.startswith("ship_")))
        rest = mean(lambda x: paid(x, lambda k: not k.startswith("ship_")))
        build = mean(lambda x: sum(num(s["credits"]) for s in x["spent"].values()))
        commands = mean(lambda x: num(x["ship_funding"]["command_spend"]))
        sci = mean(lambda x: num(x["science"]["bought"])) * 20
        left = earned - ships - rest - build - commands
        rows.append([label(p), t, kilo(earned)]
                    + [f"{kilo(v)} ({100 * v / earned:.0f}%)" for v in (ships, rest, build, sci, commands - sci, left)])
    table(["Player", "Timeline", "Earned a run", "Ships", "Other projects", "Buildings", "Buy Science (at 20)",
           "Other commands", "Land and unspent"], rows)


def launches(files):
    rows = []
    for p, t, fs, runs in groups(files):
        days = [d["days"] for x in fs for d in x["end"]["chronicle"]["runs"][:-1]]
        total = lambda f: sum(f(x) for x in fs)
        rows.append([label(p), t, f"{sum(days) / max(len(days), 1):,.0f}",
                     f"{total(lambda x: num(x['end']['launches'])) / runs:,.0f}",
                     f"{total(lambda x: num(x['science']['eased'])) / runs:,.0f}",
                     f"{total(lambda x: num(x['science']['eased_boredom'])) / runs:,.0f}",
                     f"{total(lambda x: num(x['fleet']['own_ships'])) / len(fs):.1f}",
                     f"{total(lambda x: num(x['end']['fleet_strength'])) / len(fs):,.0f}",
                     f"{total(lambda x: x['cortex']['peak_spent']) / len(fs):.1f}"])
    table(["Player", "Timeline", "Run days", "Launches a run", "Launches the pick eased", "Boredom it removed",
           "Ships built", "Fleet at the arrival", "Talent points"], rows)


for what in sys.argv[1].split(","):
    globals()[what](sys.argv[2:])
