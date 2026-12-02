"""197: the write-up's numbers from the read files, in one printout (reads/summary.txt).

For each `strategy read` printout under reads/: the median row of every table, and for the
skilled player's tables how many seeds did the run's last goal and that day's median. For
today's player's `axes` printouts: per axis, the medians of the day both run-1 projects
were done, the rank-5 day, the Telescope's day, the career days to the Telescope and run
1's credits, with how many seeds reached each.
usage: python summary.py   (from anywhere)
"""
import os
import re
import statistics
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), "reads")
med = lambda xs: statistics.median(xs) if xs else None


def read_tables(path):
    name, tables = None, []
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line and not line.startswith("|") and ("read" in line or "start" in line) and not line.startswith("read from") and not line.startswith(" "):
            name = line
        if line.startswith("| seed"):
            tables.append((name, [c.strip() for c in line.strip("|").split("|")], []))
        elif line.startswith("|") and tables and not line.startswith("|---"):
            tables[-1][2].append([c.strip() for c in line.strip("|").split("|")])
    return tables


for f in sorted(os.listdir(R)):
    if not (f.startswith("read_") or f.startswith("confirm_")) or "old_player" in f or not f.endswith(".txt"):
        continue
    print(f"== {f}")
    for name, head, rows in read_tables(os.path.join(R, f)):
        seeds = [r for r in rows if r[0].isdigit()]
        m = next((r for r in rows if r[0] == "median"), None)
        days = [int(x.group(1)) for r in seeds for x in [re.search(r"\(day (\d+)\)", r[-1])] if x]
        done = [int(r[-1].split()[0]) for r in seeds]
        top = max(done) if done else 0
        cells = dict(zip(head, m)) if m else {}
        print(f"  {name}: days {cells.get('days')}, earned {cells.get('earned')}, paid summed {cells.get('paid, summed')}, goal paid {cells.get('goal paid')}; done {med(done)} (most {top} on {done.count(top)} of {len(done)}); last goal's day median {med(days)} on {len(days)} of {len(seeds)} seeds")

for f in sorted(os.listdir(R)):
    if "career_axes" not in f:
        continue
    print(f"== {f}")
    by_axis = {}
    credits = {}
    section = ""
    for line in open(os.path.join(R, f), encoding="utf-8"):
        if line.startswith("## "):
            section = line
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 6 and cells[0] == "skilled" and "(" in cells[4]:
            runs = re.findall(r"(\d+)(f?) \(([^)]*)\)", cells[4])
            row = {"run1": int(runs[0][0]) if runs else None}
            lc = re.search(r"lc@(\d+)", runs[0][2]) if runs else None
            ba = re.search(r"ba@(\d+)", runs[0][2]) if runs else None
            row["projects"] = max(int(lc.group(1)), int(ba.group(1))) if lc and ba else None
            rank = re.match(r"run (\d+) day (\d+)", cells[3])
            row["rank"] = (int(rank.group(1)), int(rank.group(2))) if rank else None
            dst = [(i + 1, int(m.group(1))) for i, r in enumerate(runs) for m in [re.search(r"dst@(\d+)", r[2])] if m]
            row["dst"] = dst[0] if dst else None
            row["career"] = sum(int(r[0]) for r in runs[: dst[0][0] - 1]) + dst[0][1] if dst else None
            by_axis.setdefault(cells[1], []).append(row)
        if section.startswith("## Against the reference") and len(cells) >= 6 and cells[0] == "skilled" and cells[3].isdigit() and re.fullmatch(r"[\d.]+", cells[4] or ""):
            credits.setdefault(cells[1], []).append(int(cells[3]) * float(cells[4]))
    for axis, rows in by_axis.items():
        n = len(rows)
        pr = [r["projects"] for r in rows if r["projects"]]
        r2 = [r["rank"][1] for r in rows if r["rank"] and r["rank"][0] == 2]
        d3 = [r["dst"][1] for r in rows if r["dst"] and r["dst"][0] == 3]
        ca = [r["career"] for r in rows if r["career"] and r["dst"][0] == 3]
        cr = credits.get(axis, [])
        print(f"  {axis}: run-1 projects both done, median day {med(pr)} ({len(pr)} of {n}); rank 5 in run 2, median day {med(r2)} ({len(r2)} of {n}); Telescope in run 3, median day {med(d3)} ({len(d3)} of {n}); career days to it, median {med(ca)}; run 1 days median {med([r['run1'] for r in rows])}" + (f"; run 1 credits median {med(cr):.0f}" if cr else ""))
