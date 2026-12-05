"""Tallies 258's read directory (255's tally.py at the 100,000 track end): per seed and
timeline, Earth Tech points on Industry and Space at the arrival against half a track,
wave 1, the fleet's ships and strength, and the years Act 2's quests and the Artificial
Cognition project were done (`done:` line)."""
import os
import re
import sys

END = 100000
SHORT = {"qexperiments_service": "2.1", "qartificial_cognition": "2.2", "qearths_armada": "2.3",
         "qfirst_encounter": "2.4", "qsilenced": "2.5", "project:artificial_cognition": "AC"}
d = sys.argv[1]
print("| seed | timeline | industry pts | space pts | of half a track | wave 1 | ships | strength | done (year) |")
print("|---|---|---|---|---|---|---|---|---|")
for f in sorted(os.listdir(d)):
    if not f.endswith(".txt"):
        continue
    seed = f[:-4].rsplit("_s", 1)[1]
    tl = None
    rows = {}
    for line in open(os.path.join(d, f), encoding="utf-8"):
        m = re.match(r"timeline (\d+):", line)
        if m:
            tl = int(m.group(1))
            rows[tl] = {}
        if tl is None:
            continue
        r = rows[tl]
        for track in ("industry", "space"):
            m = re.search(track + r" \d+/\d+ \((\d+) pts\)", line)
            if m:
                r[track] = int(m.group(1))
        m = re.search(r"arrival wave 1 \(\d+\): (\w+)", line)
        if m:
            r["w1"] = m.group(1)
        m = re.search(r"fleet (\d+) ships at the arrival, strength (\d+)", line)
        if m:
            r["ships"], r["strength"] = m.group(1), m.group(2)
        m = re.match(r"  done: (.*)", line)
        if m and m.group(1) != "none":
            r["done"] = ", ".join(f"{SHORT.get(x.split()[0], x.split()[0])} {x.split()[1]}" for x in m.group(1).split(", "))
    for t, r in rows.items():
        i, s = r.get("industry", 0), r.get("space", 0)
        print(f"| {seed} | {t} | {i:,} | {s:,} | {i / (END / 2):.0%} / {s / (END / 2):.0%} | {r.get('w1', '-')} | "
              f"{r.get('ships', '-')} | {r.get('strength', '-')} | {r.get('done', '-')} |")
