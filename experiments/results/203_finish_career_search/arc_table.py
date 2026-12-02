"""203: the per-axis held-out table from `strategy read new` outputs.

usage: python arc_table.py DIR   (DIR holds <axis>_<side>.txt for axis nat, hum, rat and
side old (the entry stored before 203), new (what the search kept) and other (the career
its `learn` branch did not keep), each a 16-seed read).

Per read: the arc's steps (run 1's goals, run 2's rank 5, run 3's Telescope), each as seeds
that did the run's goal, and the median run-3 day of the Telescope (the day `done` rose in
run 3), with `learn` on or off in run 1 as stored.
"""
import re
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")


def arc(path):
    text = path.read_text(encoding="utf-8")
    learn = "buy research this run showed" in text.split("the skilled player, run 1")[0].split("run 1:")[1].split("\n")[0]
    steps, day = [], None
    # Seeds that did each run's goal; run 3's counts as the Telescope only on a seed whose
    # run 2 did rank 5 (else run 3's goal was the rank).
    did = {}
    for k, block in enumerate(text.split("the skilled player, run ")[1:4], 1):
        rows = [r for r in block.splitlines() if re.match(r"\| \d+ \|", r)]
        did[k] = {r.split("|")[1].strip(): int(m.group(1)) for r in rows if (m := re.search(r"\(day (\d+)\) \|$", r))}
        if k == 3:
            did[3] = {s: d for s, d in did[3].items() if s in did[2]}
        days = sorted(did[k].values())
        steps.append(f"{len(days)}/{len(rows)}")
        if k == 3 and days:
            n = len(days)
            day = days[n // 2] if n % 2 else (days[n // 2 - 1] + days[n // 2]) // 2
    return steps, day, learn


d = Path(sys.argv[1])
print("| Axis | Read | run 1 learn | Run 1 goals | Run 2 rank 5 | Run 3 Telescope | Median Telescope day |")
print("|---|---|---|---|---|---|---|")
for axis, name in [("nat", "Nationalist"), ("hum", "Humanist"), ("rat", "Rationalist")]:
    for side, what in [("old", "stored before"), ("new", "search kept"), ("other", "branch not kept")]:
        p = d / f"{axis}_{side}.txt"
        if not p.exists():
            continue
        steps, day, learn = arc(p)
        print(f"| {name} | {what} | {'on' if learn else 'off'} | {' | '.join(steps)} | {day if day is not None else '-'} |")
