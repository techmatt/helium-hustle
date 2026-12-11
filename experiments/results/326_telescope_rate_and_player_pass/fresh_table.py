"""326's fresh-read table: each player on this branch against main on seeds 4843-4866, and its
gap to skilled. First fall = the timeline whose arrival felled the mothership; mean counts
never as 9. Paired differences carry their SE.

usage: python fresh_table.py DIR   (DIR holds {branch,main}_{player}.jsonl)
"""
import json
import math
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ana import read  # noqa: E402

PLAYERS = ["skilled", "medium", "casual", "expert", "handsoff", "handsfree"]


def firsts(path):
    if path.name.endswith("handsfree.jsonl"):
        rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
        return {r["seed"]: (r["score"] if r["score"] < r["cap"] else None) for r in rows}
    rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
    out = {}
    for r in rows:
        fb = None
        for f in r["career"]["falls"]:
            if f["end"]["outcome"] == "won":
                fb = f["end"]["number"]
                break
        out[r["seed"]] = fb
    return out


def nine(x):
    return 9 if x is None else x


def paired(a, b):
    seeds = sorted(set(a) & set(b))
    d = [nine(a[s]) - nine(b[s]) for s in seeds]
    m = sum(d) / len(d)
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(len(d) - 1, 1))
    return m, sd / math.sqrt(len(d))


def summary(f):
    xs = list(f.values())
    fell = [x for x in xs if x is not None]
    med = statistics.median(fell) if fell else None
    return len(fell), len(xs), med, sum(nine(x) for x in xs) / len(xs)


def credits_t2(path):
    """Mean credits earned in timeline 2 (thousands), or None for the hands-free text."""
    if path.name.endswith("handsfree.jsonl"):
        return None
    v = read(str(path))["per_tl"].get(2, [])
    return sum(x[4] for x in v) / len(v) / 1000 if v else None


d = Path(sys.argv[1])
sk = firsts(d / "branch_skilled.jsonl")
skm = firsts(d / "main_skilled.jsonl")
print("| Player | Branch: fell | median (fallers) | mean | Main: fell | median | mean | vs main | gap to skilled | main's gap | t2 credits (branch / main) |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for p in PLAYERS:
    b, m = d / f"branch_{p}.jsonl", d / f"main_{p}.jsonl"
    if not b.exists():
        continue
    fb = firsts(b)
    nb, n, medb, meanb = summary(fb)
    row = f"| {p} | {nb}/{n} | {medb} | {meanb:.2f} |"
    if m.exists():
        fm = firsts(m)
        nm, n2, medm, meanm = summary(fm)
        dm, se = paired(fb, fm)
        row += f" {nm}/{n2} | {medm} | {meanm:.2f} | {dm:+.2f} ({se:.2f}) |"
    else:
        row += " - | - | - | - |"
    g, gse = paired(fb, sk)
    row += f" {g:+.2f} ({gse:.2f}) |"
    if m.exists():
        gm, gmse = paired(firsts(m), skm)
        cb, cm = credits_t2(b), credits_t2(m)
        cr = f"{cb:.0f}k / {cm:.0f}k" if cb is not None else "-"
        row += f" {gm:+.2f} ({gmse:.2f}) | {cr} |"
    print(row)

# Skilled: the Telescope's rebuild and the fleet mix (branch).
o = read(str(d / "branch_skilled.jsonl"))
print()
print("Skilled (branch): Telescope rebuilt, by timeline (rebuilt/n, median year), and its fleet mix:")
for n in sorted(o["tel"]):
    ys = [y for y in o["tel"][n] if y is not None]
    print(f"  t{n}: {len(ys)}/{len(o['tel'][n])}, {round(statistics.median(ys)) if ys else '-'}; ships {dict(o['mix_tl'][n].most_common())}")
print("  all:", dict(o["mix"].most_common()))
print("  achievements:", dict(sorted(o["ach"].items())))
