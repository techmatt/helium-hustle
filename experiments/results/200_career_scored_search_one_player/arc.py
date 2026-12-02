"""Arc counts from a `strategy read new` output: per run, seeds that retired (run 1),
reached the goal (done rises), and the median days of the run's last goal."""
import re
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    runs = text.split("the skilled player, run ")[1:]
    out = []
    for k, block in enumerate(runs, 1):
        rows = [r for r in block.splitlines() if re.match(r"\| \d+ \|", r)]
        n = len(rows)
        retired = sum(1 for r in rows if "| retired |" in r)
        fin = []
        full = 0
        for r in rows:
            m = re.search(r"\(day (\d+)\) \|$", r)
            if m:
                fin.append(int(m.group(1)))
            if "| 100.0% |" in r:
                full += 1
        fin.sort()
        med = fin[len(fin) // 2] if fin else None
        out.append(f"run {k}: {retired}/{n} retired, goal day on {len(fin)}/{n} (median day {med}), goal paid in full {full}/{n}")
    print(path.split("/")[-1], "|", "; ".join(out))
