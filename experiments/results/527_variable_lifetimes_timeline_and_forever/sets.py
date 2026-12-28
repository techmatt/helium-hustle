"""Plays every sim program set and saves each career's printout, or compares two such folders.

  sets.py play <root> <exe> <out>   every set of <root>, SEEDS x TIMELINES, 6 at once
  sets.py diff <a> <b>              the sets whose printouts differ, wall times left out
"""
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

SEEDS, TIMELINES, JOBS = "1,2", "2", 6


def play(root, exe, out):
    os.makedirs(out, exist_ok=True)
    base = os.path.join(root, "configs/sim/achievements")
    sets = ["configs/sim/handsfree"] + [f"configs/sim/achievements/{d}" for d in sorted(os.listdir(base)) if os.path.isdir(os.path.join(base, d))]

    def one(s):
        cmd = [os.path.abspath(exe), "handsfree", "--programs", s, "--seeds", SEEDS, "--timelines", TIMELINES, "--threads", "1", "--trace"]
        p = subprocess.run(cmd, cwd=root, capture_output=True, text=True, encoding="utf-8")
        name = s.split("/")[-1]
        with open(os.path.join(out, name + ".txt"), "w", encoding="utf-8", newline="\n") as f:
            f.write(p.stdout + "\n--- stderr\n" + p.stderr)
        return name, p.returncode, len(p.stdout)

    with ThreadPoolExecutor(JOBS) as ex:
        for r in ex.map(one, sets):
            print(*r)


def clean(path):
    # Wall times are the only thing that may differ between two plays of one career.
    keep = []
    for l in open(path, encoding="utf-8"):
        keep.append(re.sub(r"\b[\d.,]+ ?(ms|s|ticks/s|ticks a second)\b", "<t>", l))
    return keep


def diff(a, b):
    names = sorted(set(os.listdir(a)) | set(os.listdir(b)))
    bad = 0
    for n in names:
        x, y = clean(os.path.join(a, n)), clean(os.path.join(b, n))
        d = [(i, p, q) for i, (p, q) in enumerate(zip(x, y)) if p != q]
        same = not d and len(x) == len(y)
        bad += not same
        print("same" if same else "DIFF", n, len(x), "lines")
        for i, p, q in d[:4]:
            print("   ", i + 1, "\n      a", p.rstrip()[:200], "\n      b", q.rstrip()[:200])
    print(len(names), "sets,", bad, "differ")


if sys.argv[1] == "play":
    play(*sys.argv[2:5])
else:
    diff(*sys.argv[2:4])
