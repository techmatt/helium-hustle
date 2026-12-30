"""576's look at what counts on Promote's numbers, from the same farms as read.py.

    python marks.py FILE.jsonl [...]    2.h Big Launch and Squeeze Play, a row a file
"""
import json
import sys
from collections import Counter
from pathlib import Path
from statistics import mean

sys.stdout.reconfigure(encoding="utf-8")
print("| Read | Big Launch done, by timeline | Squeeze Play earned, by timeline | Most Promotes in a run, timelines 1 / 2 / 3 | Runs that launch, a timeline |")
print("|---|---|---|---|---|")
for p in sys.argv[1:]:
    rows = [json.loads(l) for l in Path(p).read_text(encoding="utf-8").splitlines()]
    rows = [r.get("career") or r for r in rows]
    quest, squeeze = Counter(), Counter()
    for r in rows:
        t = next((f["end"]["number"] for f in r["falls"] if any(d[0] == "qbig_launch" for d in f["done"])), "never")
        quest[t] += 1
        squeeze[next((a["timeline"] for a in r["achievements"] if a["id"] == "squeeze_play"), "never")] += 1
    best = [mean(max((float(b[2]) for b in r["bests"] if b[0] == "squeeze_play" and b[1] == t), default=0) for r in rows) for t in (1, 2, 3)]
    runs = [mean(sum(x["shipments"] > 0 for x in f["end"]["chronicle"]["runs"]) for r in rows for f in r["falls"] if f["end"]["number"] == t) for t in (1, 2, 3)]
    say = lambda c: ", ".join(f"{k}: {c[k]}" for k in sorted(c, key=str))
    print(f"| {Path(p).name[:-6]} | {say(quest)} | {say(squeeze)} | " + " / ".join(f"{b:,.0f}" for b in best) + " | " + " / ".join(f"{x:.1f}" for x in runs) + " |")
