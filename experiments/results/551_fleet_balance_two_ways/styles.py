"""Amendment #20203's table: one run's credits by where its processors go, paired by seed.

    python styles.py DIR TR [TR...]      DIR/st.TR.STYLE.jsonl; TR = timeline T's run R; styles 0 skilled's own, 1 commands, 2 Loads
"""
import json
import sys
from pathlib import Path
from statistics import mean, stdev

NAMES = ("own mix", "commands", "Loads")


def runs(path, t, r):
    out = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        f = next((x for x in (row.get("career") or row)["falls"] if x["end"]["number"] == t), None)
        run = next((x for x in f["end"]["chronicle"]["runs"] if x["run"] == r), None) if f else None
        if run and run.get("end") and run["ended"] not in ("fell", "won"):
            out[row["seed"]] = (float(run["credits"]) / 1000, run["days"], run["shipments"], run["buildings"],
                                float(f["market"]["command_credits"] and sum(map(float, f["market"]["command_credits"].values()))
                                      if isinstance(f["market"]["command_credits"], dict) else f["market"]["command_credits"]) / 1000)
    return out


print("| Run | Processors on | n | Credits k | Days | Credits a day | Shipments | Buildings | Timeline's command credits k |\n|" + "---|" * 9)
for tr in sys.argv[2:]:
    got = [runs(f"{sys.argv[1]}/st.{tr}.{s}.jsonl", int(tr[0]), int(tr[1:])) for s in (0, 1, 2)]
    both = sorted(set(got[0]) & set(got[1]) & set(got[2]))
    for s in (0, 1, 2):
        m = [mean(got[s][k][i] for k in both) for i in range(5)]
        per = mean(1000 * got[s][k][0] / got[s][k][1] for k in both)
        print(f"| T{tr[0]} run {tr[1:]} | {NAMES[s]} | {len(both)} | {m[0]:.0f} | {m[1]:,.0f} | {per:.1f} | {m[2]:.0f} | {m[3]:.0f} | {m[4]:.0f} |")
    d = [got[1][k][0] - got[2][k][0] for k in both]
    print(f"| T{tr[0]} run {tr[1:]} | commands less Loads | {len(both)} | {mean(d):+.0f} (SE {stdev(d) / len(d) ** 0.5:.0f}) | | | | | |")
