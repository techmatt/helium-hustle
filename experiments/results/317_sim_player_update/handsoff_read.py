"""317: the hands-off player's read, one seed at a time (so the mean has an SE).

    python experiments/results/317_sim_player_update/handsoff_read.py EXE FIRST COUNT OUT.txt [LOADOUT]

Plays `experiments/handsoff.json` (its handsoff and author rows) on seeds FIRST ..
FIRST + COUNT - 1 with EXE, one seed a run, and writes a row a seed to OUT.txt (the
Hands-off table's credits a run from run 2, the handsoff player's and the author's), then
the means with their SE. LOADOUT, if given, plays that loadout file in place of the
built-in one. Run from the repo root.
"""
import math
import os
import re
import subprocess
import sys

AUTHOR = "author=author:econ=1,cond=0,commit=1,fund_procs=3,plan=econ_arc,strat=career,min_gap=15"


def mean_se(xs):
    mu = sum(xs) / len(xs)
    sd = math.sqrt(sum((x - mu) ** 2 for x in xs) / (len(xs) - 1)) if len(xs) > 1 else float("nan")
    return mu, sd / math.sqrt(len(xs))


def main():
    exe, first, count, out = os.path.abspath(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    loadout = sys.argv[5] if len(sys.argv) > 5 else None
    rows = []
    for seed in range(first, first + count):
        args = [exe, "experiment", "experiments/handsoff.json", "--seeds", "1", "--first-seed", str(seed), "--threads", "1"]
        if loadout:
            args += ["--agents", f"handsoff=handsoff:loadout={loadout},{AUTHOR}"]
        text = subprocess.run(args, capture_output=True, text=True).stdout
        m = re.search(r"^\| handsoff \| (\d+) \| (\d+) \|", text, re.M)
        if not m:
            print(f"seed {seed}: no Hands-off row", file=sys.stderr)
            continue
        rows.append((seed, int(m.group(1)), int(m.group(2))))
        print(seed, m.group(1), m.group(2), flush=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write("seed handsoff author\n")
        for r in rows:
            f.write(f"{r[0]} {r[1]} {r[2]}\n")
        h, a = mean_se([r[1] for r in rows]), mean_se([r[2] for r in rows])
        f.write(f"mean handsoff {h[0]:.0f} (SE {h[1]:.0f}); author {a[0]:.0f} (SE {a[1]:.0f}); n {len(rows)}\n")


if __name__ == "__main__":
    main()
