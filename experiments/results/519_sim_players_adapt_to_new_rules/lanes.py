"""lanes.py LINES [PROJECT] [BIN]: how full a project's funding is, a line every BIN days (4000), from a saved `trace --lines`:
the mean rate set of each of its goods as a percent of the most ever set, runs' ends and timelines marked."""
import re
import sys
from collections import defaultdict

proj = sys.argv[2] if len(sys.argv) > 2 else "ship_carrier"
bin_ = int(sys.argv[3]) if len(sys.argv) > 3 else 4000
rate, last = defaultdict(float), defaultdict(int)
got = defaultdict(lambda: defaultdict(float))
marks = defaultdict(list)
tick = 0


def pay(k, to):
    a = last[k]
    while a < to:
        b = min(to, (a // bin_ + 1) * bin_)
        got[a // bin_][k] += rate[k] * (b - a)
        a = b
    last[k] = to


for line in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r" *(\d+)  (.*)", line)
    if not m or int(m[1]) < tick:
        continue
    tick, rest = int(m[1]), m[2]
    r = re.match(r'\{"type":"set_project_rate","project":"(\w+)","resource":"(\w+)","rate":"([\d.]+)"', rest)
    if r and r[1] == proj:
        pay(r[2], tick)
        rate[r[2]] = float(r[3])
    elif re.match(r"run +\d+ day", rest):
        if "forced_retirement" in rest or "timeline_end" in rest:
            marks[tick // bin_].append(f"{'T' if 'timeline_end' in rest else 'run'}@{tick}")
            for k in list(rate):
                pay(k, tick)
                rate[k] = 0.0
most = defaultdict(float)
for k in list(rate):
    pay(k, tick)
for b in got.values():
    for k, x in b.items():
        most[k] = max(most[k], x)
for b in range(tick // bin_ + 1):
    print(f"{b * bin_:6d}", ", ".join(f"{k} {x / bin_:.1f}" for k, x in got[b].items()), " ".join(marks[b]))
