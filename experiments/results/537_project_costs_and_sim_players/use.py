"""use.py FILE ...: who pays for which project (537), off full `timelines --json` records, farm lines or one career.

For each file and project: the share of careers that finish it in timelines 1 to 4 (once each), the median year
and run it is finished in, and its share of the timeline's credits (its whole credit cost, unfinished
payments in `projects_paid` counted where the record has them).
--sum prints instead, per timeline, credits earned, projects finished and the share all of them would take.
"""
import json
import sys
from collections import defaultdict
from statistics import mean, median

PROJECTS = {p["id"]: p for p in json.load(open("content/projects.json", encoding="utf-8"))}
OWN = [i for i, p in PROJECTS.items() if p.get("group") != "ships" and i != "dyson_sphere"]


def careers(path):
    text = open(path, encoding="utf-8").read()
    try:
        yield json.loads(text)
    except json.JSONDecodeError:
        for line in text.splitlines():
            if line.strip():
                r = json.loads(line)
                yield r.get("career", r)


def run_of(fall, day):
    runs = fall["end"].get("chronicle", {}).get("runs", [])
    n = 0
    for i, r in enumerate(runs):
        if r["start"]["day"] <= day:
            n = i + 1
    return n


def pins(fall):
    out = defaultdict(list)
    for p in fall["end"].get("chronicle", {}).get("pins", []):
        if p["kind"] == "project":
            out[p["id"]].append(p["at"]["day"])
    return out


def main():
    files = [a for a in sys.argv[1:] if a != "--sum"]
    for path in files:
        cs = list(careers(path))
        print(f"\n{path.replace(chr(92), '/').split('/')[-1]} ({len(cs)} careers)")
        n = max(len(c["falls"]) for c in cs)
        if "--sum" in sys.argv:
            whole = sum(float(PROJECTS[i]["costs"].get("credits", 0)) for i in OWN)
            for t in range(n):
                fs = [c["falls"][t] for c in cs if len(c["falls"]) > t]
                cr = mean(float(f["end"]["credits_earned"]) for f in fs)
                done = mean(sum(1 for i in pins(f) if i in OWN) for f in fs)
                print(f"  timeline {t + 1}: {cr / 1000:7.0f}k credits, {done:4.1f} projects finished of {len(OWN)}, one of each {100 * whole / cr:.0f}% of it")
            continue
        for i in OWN:
            cells = []
            for t in range(n):
                fs = [c["falls"][t] for c in cs if len(c["falls"]) > t]
                at = [(f, pins(f)[i]) for f in fs if pins(f)[i]]
                if not at:
                    part = sum(1 for f in fs if f.get("projects_paid", {}).get(i))
                    cells.append(f"begun {100 * part / len(fs):.0f}%" if part else "-")
                    continue
                years = median(d[0] / 365 for _, d in at)
                run = median(run_of(f, d[0]) for f, d in at)
                cost = float(PROJECTS[i]["costs"].get("credits", 0))
                share = mean(cost * len(d) / float(f["end"]["credits_earned"]) for f, d in at)
                many = f" x{mean(len(d) for _, d in at):.1f}" if PROJECTS[i].get("repeat") else ""
                cells.append(f"{100 * len(at) / len(fs):.0f}%{many} y{years:.0f} r{run:.0f} {100 * share:.1f}%")
            print(f"  {i:24} " + " | ".join(f"{c:20}" for c in cells))


main()
