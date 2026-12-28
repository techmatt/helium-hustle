"""when.py play NAME=ROOT:EXE ... : timelines 1-2 of each tier on FIRST..FIRST+N-1, one file a side and tier (538).
when.py table NAME ... : the year and run each tier finishes the Foundation Grant and Lunar Cartography in, a side a row.

Sides are paired by seed. Files: out/538_project_costs_round_2/when/. Run from the repo root.
"""
import json
import os
import subprocess
import sys
from pathlib import Path
from statistics import mean, median, stdev

FIRST, N = 7157, 12
OUT = Path("out/538_project_costs_round_2/when").resolve()
TIERS = ("skilled", "medium", "casual")
PROJECTS = ("foundation_grant", "lunar_cartography")
LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS if os.name == "nt" else 0


def play(sides):
    OUT.mkdir(parents=True, exist_ok=True)
    for side in sides:
        name, where = side.split("=", 1)
        root, exe = where.rsplit("::", 1)
        for tier in TIERS:
            cmd = [str(Path(root, exe).resolve()), "farm", "--threads", "6", "timelines", "--timelines", "2", "--player", tier, "--ideology", "nationalist", "--json",
                   "--seed", str(FIRST), "--games", str(N), "--out", str(OUT / f"{name}.{tier}.jsonl")]
            r = subprocess.run(cmd, cwd=root, capture_output=True, text=True, creationflags=LOW)
            print(name, tier, r.returncode, r.stderr[-300:] if r.returncode else "", flush=True)


def careers(name, tier):
    rows = [json.loads(x) for x in (OUT / f"{name}.{tier}.jsonl").read_text(encoding="utf-8").splitlines() if x.strip()]
    return {r.get("seed", i): r.get("career", r) for i, r in enumerate(rows)}


def done(fall, project):
    """(years into the timeline, run) of its completion, None when never."""
    chron = fall["end"]["chronicle"]
    for p in chron["pins"]:
        if p["kind"] == "project" and p["id"] == project:
            day = p["at"]["day"]
            return day / 365, sum(1 for r in chron["runs"] if r["start"]["day"] <= day)
    return None


def table(names):
    for tier in TIERS:
        cs = {n: careers(n, tier) for n in names}
        for t in (0, 1):
            start = 2120 if t == 0 else 2100
            for name in names:
                falls = [c["falls"][t] for c in cs[name].values()]
                cells = []
                for p in PROJECTS:
                    at = [x for x in (done(f, p) for f in falls) if x]
                    if at:
                        years = sorted(y for y, _ in at)
                        cells.append(f"{len(at)}/{len(falls)}, {start + median(years):.0f} ({start + years[0]:.0f}-{start + years[-1]:.0f}), run {median(r for _, r in at):g}")
                    else:
                        cells.append("never")
                credits = [float(f["end"]["credits_earned"]) / 1000 for f in falls]
                base = [float(c["falls"][t]["end"]["credits_earned"]) / 1000 for c in cs[names[0]].values()]
                d = [a - b for a, b in zip(credits, base)]
                gain = f"{mean(d):+.0f}k (SE {stdev(d) / len(d) ** 0.5:.0f})" if name != names[0] else ""
                print(f"| {tier} | {t + 1} | {name} | {' | '.join(cells)} | {mean(credits):.0f}k {gain} |")


{"play": play, "table": table}[sys.argv[1]](sys.argv[2:])
