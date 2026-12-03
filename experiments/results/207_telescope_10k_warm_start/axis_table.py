"""The per-axis table of 207's report, from `hh-sim strategy read new` outputs.

    python experiments/results/207_telescope_10k_warm_start/axis_table.py NAME=READ.txt [...]

Per read: the run (and seeds) in which the goal project's every cost filled, with its
median run day; the `arc:` line; the cost that filled last; the median credits paid into the
goal project at each run's end (the read's `credits` column, which after the project is done
reads its full cost). Outcomes only: the read names no content here beyond its column heads.
"""

import re
import sys


def parse(path):
    text = open(path, encoding="utf-8").read()
    runs = []
    for block in re.split(r"\nthe skilled player, run (\d+) of the read\n", text)[1:]:
        runs.append(block)
    # re.split with a group alternates [num, body, num, body...]
    out = []
    for i in range(0, len(runs), 2):
        n, body = int(runs[i]), runs[i + 1]
        lines = body.splitlines()
        head = [c.strip() for c in lines[0].strip("|").split("|")]
        med = next((l for l in lines if l.startswith("| median")), None)
        cells = [c.strip() for c in med.strip("|").split("|")] if med else []
        credits = cells[head.index("credits")] if "credits" in head and cells else "0"
        fill = next((l for l in lines if l.startswith("goal costs filled")), "")
        m = re.search(r"every cost on (\d+) seeds \(median day (\d+)\)", fill)
        last = re.search(r"the last to fill \(seeds\): (.*)$", fill)
        out.append({"run": n, "credits": credits, "done": (int(m.group(1)), int(m.group(2))) if m else None, "last": last.group(1) if last else "-"})
    arc = re.search(r"^arc: (.*)$", text, re.M)
    seeds = re.search(r"on seeds (\d+)\.\.(\d+)", text)
    return out, arc.group(1) if arc else "-", seeds.group(0) if seeds else "?"


def main():
    if not sys.argv[1:] or sys.argv[1] in ("-h", "--help"):
        print(__doc__)
        return
    print("| Axis | Run and day the Telescope finishes (median, held-out) | Steps reached | Last cost to fill | Credits paid by run |")
    print("|---|---|---|---|---|")
    for arg in sys.argv[1:]:
        name, path = arg.split("=", 1)
        runs, arc, seeds = parse(path)
        fin = [r for r in runs if r["done"]]
        when = "; ".join(f"run {r['run']} on {r['done'][0]} seeds, day {r['done'][1]}" for r in fin) or "not within the read"
        last = "; ".join(f"run {r['run']}: {r['last']}" for r in fin) or "-"
        paid = ", ".join(f"run {r['run']} {r['credits']}" for r in runs)
        print(f"| {name} | {when} | {arc} | {last} | {paid} |")


if __name__ == "__main__":
    main()
