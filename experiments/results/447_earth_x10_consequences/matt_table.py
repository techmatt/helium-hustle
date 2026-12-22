"""447: `matt.py --json` files as one Markdown table, a line a rule set.

    python experiments/results/447_earth_x10_consequences/matt_table.py M1.json [M2.json ...]

Each cell: the rows Industry / Aerospace / Society / Fringe come to by the arrival; then what
Focus and what he sent are of the points of his most directed track, timelines 2 and 3; then
how far the rows of timelines 2 and 3 are from the old rules', summed over the tracks and
averaged over the timelines (`off`, Fringe included).
"""
import json
import sys

d = {}
for p in sys.argv[1:]:
    d.update(json.load(open(p, encoding="utf-8")))
logs = list(d)
names = [x.replace("\\", "/").split("/")[-1][:-4] for x in logs]
print("| Rules | " + " | ".join(f"{n} T{t}" for n in names for t in (1, 2, 3)) + " | Focus / sent, T2 | T3 | Off |")
print("|---" * (1 + 3 * len(logs) + 3) + "|")
for rule in d[logs[0]]:
    cells, off = [], 0
    share = {2: [], 3: []}
    for x in logs:
        for t in "123":
            r = d[x][rule][t]
            cells.append("/".join(str(n) for n in r["rows"]))
            if t != "1":
                off += sum(abs(a - b) for a, b in zip(r["rows"], d[x]["old rules"][t]["rows"]))
                k = max(range(4), key=lambda i: r["focus"][i] + r["sent"][i])
                share[int(t)].append(f"{r['focus'][k] / r['pts'][k]:.0%} / {r['sent'][k] / r['pts'][k]:.0%}")
    print(f"| {rule} | " + " | ".join(cells) + f" | {'; '.join(share[2])} | {'; '.join(share[3])} | {off / (2 * len(logs)):.1f} |")
