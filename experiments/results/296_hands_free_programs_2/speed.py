"""speed.py: per-career wall time from every read log in runs/ (the 'seed N: T ticks, Xs' lines),
with the timelines each career played (its growth-table rows). Prints totals and rates,
programs and the generalist apart, traced logs apart."""
import glob
import os
import re

here = os.path.dirname(os.path.abspath(__file__))
rows = []
for path in glob.glob(os.path.join(here, "runs", "*.log")):
    text = open(path, encoding="utf-8", errors="replace").read()
    traced = "day 300 research" in text
    for m in re.finditer(r"^seed (\d+): (\d+) ticks, ([\d.]+)s; (.*)$", text, re.M):
        seed, ticks, secs, rest = int(m.group(1)), int(m.group(2)), float(m.group(3)), m.group(4)
        tls = len(re.findall(rf"^seed {seed} t\d+ ", text, re.M))
        kind = "generalist" if "no hand-over" in rest or "granted" not in rest and "hand-over" not in rest else "programs"
        if "the generalist plays on" in rest:
            kind = "generalist"
        rows.append((os.path.basename(path), seed, ticks, secs, tls, traced, kind))

def show(label, sel):
    if not sel:
        return
    n = len(sel)
    secs = sum(r[3] for r in sel)
    ticks = sum(r[2] for r in sel)
    tls = sum(r[4] for r in sel)
    print(f"{label}: {n} careers, {tls} timelines, {secs:.0f} thread-s, {secs / max(tls, 1):.1f} s a timeline, "
          f"{ticks / max(secs, 1e-9):.0f} ticks a second, {secs / n:.1f} s a career")

show("all", rows)
show("programs, untraced", [r for r in rows if r[6] == "programs" and not r[5]])
show("generalist (ref logs), untraced", [r for r in rows if "ref" in r[0] and not r[5]])
show("traced", [r for r in rows if r[5]])
by_tl = {}
for r in rows:
    if not r[5] and r[4]:
        by_tl.setdefault(r[4], []).append(r[3] / r[4])
for k in sorted(by_tl):
    v = by_tl[k]
    print(f"  careers of {k} timelines: {len(v)}, {sum(v) / len(v):.1f} s a timeline")
