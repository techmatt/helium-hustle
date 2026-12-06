"""Counts building purchases in `hh-sim trace --economy` output, per career block.

    python experiments/results/272_sim_players_major_update/buys.py TRACE.txt

A block starts where the run numbering restarts at Run 1 (Act 1 + timeline 1, then each
later timeline). Prints each building's copies bought per block and the notes that bought them.
"""
import re
import sys
from collections import Counter, defaultdict

blocks = []
cur = None
notes = defaultdict(Counter)
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    m = re.match(r"## Run (\d+)", line)
    if m:
        if m.group(1) == "1":
            cur = Counter()
            blocks.append(cur)
        continue
    m = re.match(r"day\s+\d+\s+bought (.*?)(?:\s+#\s*(.*))?$", line.rstrip())
    if m and cur is not None:
        for part in m.group(1).split(", "):
            mm = re.match(r"(\w+) x(\d+)", part)
            if mm:
                cur[mm.group(1)] += int(mm.group(2))
for i, b in enumerate(blocks):
    print(f"block {i + 1}: " + ", ".join(f"{k} {v}" for k, v in sorted(b.items(), key=lambda x: -x[1])))
