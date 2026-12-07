"""282: the calibration table from `hh-sim timelines` careers (out/282_achievements_grid/reads/,
written by out/282_achievements_grid/read.py: TAG the generalist's, TAG + "h" the hands-off
player's, `--spec handsoff`). For each entry: its condition (content/achievements.json), on
how many careers the generalist earned it and when (median), and the median best per timeline
(t0 = Act 1); a fixed entry's best is the hands-off player's in a fixed run.

    python experiments/results/282_achievements_grid/summarize.py f > table.md
"""
import json
import re
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
READS = ROOT / "out" / "282_achievements_grid" / "reads"
tag = sys.argv[1] if len(sys.argv) > 1 else "f"
entries = [json.loads(l.strip().rstrip(",")) for l in (ROOT / "content" / "achievements.json").read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]


def parse(path):
    earned, bests = {}, {}
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith("achievements:"):
            for item in line[len("achievements:"):].split(","):
                parts = item.split()
                if parts:
                    earned[parts[0]] = " ".join(parts[1:])
        m = re.match(r"\s+best (\S+): (.*)", line)
        if m:
            bests[m.group(1)] = {k: float(v) for k, v in re.findall(r"(t\d) ([-\d.]+)", m.group(2))}
    return earned, bests


gen = [parse(p) for p in sorted(READS.glob(f"{tag}_*.txt"))]
hands = [parse(p) for p in sorted(READS.glob(f"{tag}h_*.txt"))]


def when(s):
    """'act1 r1 d599' -> (0, 1, 599, 'Act 1 run 1'), 't2 r3 2132' -> (2, 3, 2132, 't2 run 3, 2132')."""
    p = s.split()
    t = 0 if p[0] == "act1" else int(p[0][1:])
    run, at = int(p[1][1:]), int(p[2].lstrip("d"))
    return t, run, at, (f"Act 1 run {run}" if t == 0 else f"t{t} run {run}, {at}")


def med_bests(runs, key):
    by = {}
    for _, b in runs:
        for t, v in b.get(key, {}).items():
            by.setdefault(t, []).append(v)
    return " / ".join(f"{t} {statistics.median(v):g}" for t, v in sorted(by.items()) if t != "t4")


def cond(c):
    return ", ".join(f"{k} {v}" for k, v in c.items() if k != "type")


print(f"Careers: {len(gen)} generalist, {len(hands)} hands-off ({tag}).\n")
print("| Row | Entry | Condition | Generalist earned | Median when | Median best by timeline |")
print("|---|---|---|---|---|---|")
for e in entries:
    whens = [when(x[0][e["id"]]) for x in gen if e["id"] in x[0]]
    k = len(whens)
    med = sorted(whens)[k // 2][3] if k else "-"
    if e.get("fixed_program"):
        hk = sum(1 for x in hands if e["id"] in x[0])
        best = "hands-off, fixed: " + med_bests(hands, e["id"] + "(fixed)")
        earned = f"{k}/{len(gen)}; hands-off {hk}/{len(hands)}"
    else:
        best = med_bests(gen, e["id"])
        earned = f"{k}/{len(gen)}"
    print(f"| {e['row'][-1]} | {e['name']}{' (fixed)' if e.get('fixed_program') else ''} | {e['condition']['type']}: {cond(e['condition'])} | {earned} | {med} | {best} |")

print("\n| Row | Paid on | Median 5th entry |")
print("|---|---|---|")
for row in sorted({e["row"] for e in entries}):
    ids = [e["id"] for e in entries if e["row"] == row]
    fifth = []
    for earned, _ in gen:
        ws = sorted(when(earned[i]) for i in ids if i in earned)
        if len(ws) >= 5:
            fifth.append(ws[4])
    print(f"| {row[-1]} | {len(fifth)}/{len(gen)} | {sorted(fifth)[len(fifth) // 2][3] if fifth else '-'} |")
