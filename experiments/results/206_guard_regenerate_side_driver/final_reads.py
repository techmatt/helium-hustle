"""206: the per-axis held-out table on fresh seeds (203's table, kept).

    python final_reads.py HH_SIM OUT_DIR [FIRST_SEED] [SEEDS]

Per axis, `strategy read new` of: the entries stored before 206 (main's file at d258759,
given as OUT_DIR/main_strategies.json), the entries stored now (configs/sim/strategies.json),
what 206's regenerate found where the guard refused it (`*_found_206.json` here, as --try),
and the stored entry with run 1's `learn` flipped (with learn and without). Each read's text
goes to OUT_DIR/<axis>_<side>.txt; the table, from each read's `arc:` line, to stdout.
"""
import json
import os
import re
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
exe, out = sys.argv[1], sys.argv[2]
first = sys.argv[3] if len(sys.argv) > 3 else "3583"
seeds = sys.argv[4] if len(sys.argv) > 4 else "16"
AXES = [("nat", "Nationalist", 1, "career"), ("hum", "Humanist", 2, "career_humanist"), ("rat", "Rationalist", 3, "career_rationalist")]
now = json.load(open("configs/sim/strategies.json", encoding="utf-8"))["starts"]
before = json.load(open(os.path.join(out, "main_strategies.json"), encoding="utf-8"))["starts"]


def tries(runs):
    return [x for r, s in sorted(runs.items()) for x in ("--try", f"{r}={json.dumps(s)}")]


def read(axis, side, extra):
    path = os.path.join(out, f"{axis}_{side}.txt")
    cmd = [exe, "strategy", "read", "new", "--axis", str(k), "--seeds", seeds, "--first-seed", first, "--threads", "6"] + extra
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
    open(path, "w", encoding="utf-8", newline="\n").write(r.stdout + r.stderr)
    m = re.search(r"^arc: (.*)$", r.stdout, re.M)
    return m.group(1) if m else f"(no arc line: exit {r.returncode})"


print(f"Seeds {first}..{int(first) + int(seeds) - 1}.\n")
print("| Axis | Read | run 1 learn | arc (seeds that did each run's goal; median day of run 3's) |")
print("|---|---|---|---|")
for axis, name, k, key in AXES:
    rows = [("stored before 206", before[key]["runs"], ["--file", os.path.join(out, "main_strategies.json")])]
    rows.append(("stored now", now[key]["runs"], []))
    found = os.path.join(HERE, f"{axis}_found_206.json")
    if os.path.exists(found):
        f = json.load(open(found, encoding="utf-8"))
        rows.append(("206's find, refused by the guard", f, tries(f)))
    flipped = {r: dict(s) for r, s in now[key]["runs"].items()}
    flipped["1"]["learn"] = not flipped["1"].get("learn", False)
    if not flipped["1"]["learn"]:
        flipped["1"].pop("learn")
    rows.append(("stored now, run 1's learn flipped", flipped, tries(flipped)))
    for side, (what, runs, extra) in zip(["before", "now", "found", "flipped"] if len(rows) == 4 else ["before", "now", "flipped"], rows):
        arc = read(axis, side, extra)
        print(f"| {name} | {what} | {'on' if runs['1'].get('learn') else 'off'} | {arc} |")
