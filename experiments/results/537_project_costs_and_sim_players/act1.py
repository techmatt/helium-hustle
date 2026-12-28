"""act1.py EXE PLAYER FIRST N: Lunar Cartography paid for first in Act 1 against never, paired by seed (537).

Act 1 is one run and ends with the Deep Space Telescope, so its length is what a purchase in it costs or saves.
"""
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from statistics import mean, stdev

exe, player, first, n = os.path.abspath(sys.argv[1]), sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS if os.name == "nt" else 0


def run1(seed, knob):
    cmd = [exe, "trace", "--player", player, "--seed", str(seed), "--max-ticks", "9000", "--knobs", knob]
    t = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", creationflags=LOW).stdout
    m = re.search(r"^ +1 +(\d+) +(\d+) +(\d+) +(\d+) .*$", t, re.M)
    return int(m[1]), int(m[2]), int(m[3]), int(m[4]), "lunar_cartography" in m[0], "deep_space_telescope" in m[0]


def both(seed):
    return run1(seed, "no_project=3"), run1(seed, "want_project=3")


with ThreadPoolExecutor(3) as ex:
    rows = list(ex.map(both, range(first, first + n)))
for i, name in enumerate(("days", "credits", "launches", "buildings")):
    d = [b[i] - a[i] for a, b in rows]
    print(f"{player} Act 1 {name}: never {mean(a[i] for a, _ in rows):.0f}, bought {mean(b[i] for _, b in rows):.0f}, {mean(d):+.0f} (SE {stdev(d) / len(d) ** 0.5:.0f})")
print("bought in", sum(b[4] for _, b in rows), "of", n, "| Telescope done:", sum(a[5] for a, _ in rows), "and", sum(b[5] for _, b in rows))
