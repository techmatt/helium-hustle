"""Summarize another build's `checkpoints vs ID_<seed> --every 10` printouts (old_runs.sh).

For each seed: the day the first run ended (the row where the run number first changes),
the credits earned and what was paid by then (the last row of the first run), and whether
the project was paid anything after (for a rank start: the Telescope opens only at rank 5).
usage: old_table.py DIR ID
"""
import glob
import os
import statistics
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
d, ident = sys.argv[1:3]
rows = []
for path in sorted(glob.glob(os.path.join(d, f"{ident}_*.txt"))):
    seed = os.path.basename(path)[len(ident) + 1:-4]
    head, table = None, []
    for line in open(path, encoding="utf-8"):
        if line.startswith("| days"):
            head = [c.strip() for c in line.strip().strip("|").split("|")]
        elif line.startswith("| ") and head and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if cells[0].isdigit():
                table.append(cells)
    if not table:
        print(f"{seed}: no table in {path}")
        continue
    run0 = table[0][-1].split("/")[0]
    first = [r for r in table if r[-1].split("/")[0] == run0]
    last = first[-1]
    ended = len(first) < len(table)
    paid = [int(x) for x in last[1:-2]]
    later_paid = sum(int(x) for x in table[-1][1:-2])
    done = any("done" in r[-1] for r in first)
    rows.append((seed, int(last[0]), int(last[-2]), paid, sum(paid), ended, later_paid, done))
names = head[1:-2] if rows else []
print(f"| seed | first run's last day | ended | earned | {' | '.join(n.replace('skilled: ', '') for n in names)} | paid, summed | project done | paid by the read's end |")
print("|---|---|---|---|" + "---|" * len(names) + "---|---|---|")
for seed, day, earned, paid, total, ended, later, done in rows:
    print(f"| {seed} | {day} | {'yes' if ended else 'no'} | {earned} | {' | '.join(map(str, paid))} | {total} | {'yes' if done else 'no'} | {later} |")
if rows:
    med = lambda xs: int(statistics.median(xs))
    print(f"| median | {med([r[1] for r in rows])} | | {med([r[2] for r in rows])} | {' | '.join(str(med([r[3][i] for r in rows])) for i in range(len(names)))} | {med([r[4] for r in rows])} | | {med([r[6] for r in rows])} |")
