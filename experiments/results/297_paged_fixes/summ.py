"""summ.py TIMELINES LOG...: a Markdown row per `hh-sim handsfree` log (297).

Columns: the score (mean timeline of the win, a seed with none counting TIMELINES + 1), the
timeline of the win per seed, the mean wave-1 ratio (all timelines), the mean fleet at the
arrival and the mean credits a run (timelines 2 on), and waves won of fought. 296's summ.py
read the cap from a "none won in N timelines" line, so a log where every seed won got cap 0.
"""
import re
import sys

cap = int(sys.argv[1]) + 1
print("| Log | Score | Win (timeline, per seed) | Wave-1 ratio | Fleet at the arrival (t2 on) | Credits a run (t2 on) | Waves won |")
print("|---|---|---|---|---|---|---|")
for path in sys.argv[2:]:
    text = open(path, encoding="utf-8", errors="replace").read()
    mean = lambda v: sum(v) / len(v) if v else 0
    w1 = [float(x) for x in re.findall(r"mean wave-1 ratio x([\d.]+)", text)]
    fleet = [int(x) for x in re.findall(r"mean fleet \(t2 on\) (\d+)", text)]
    cred = [int(x) for x in re.findall(r"mean credits a run \(t2 on\) (\d+)", text)]
    won = re.findall(r"waves won (\d+) of (\d+)", text)
    seeds = re.findall(r"^seed (\d+) score: (won in timeline (\d+)|none won)", text, re.M)
    wins = [int(t) if t else cap for _, _, t in seeds]
    per = " ".join(t if t else "-" for _, _, t in seeds)
    print(
        f"| {path.split('/')[-1]} | {mean(wins):.2f} | {per} | {mean(w1):.2f} | {mean(fleet):.0f} | "
        f"{mean(cred):,.0f} | {sum(int(a) for a, _ in won)} of {sum(int(b) for _, b in won)} |"
    )
