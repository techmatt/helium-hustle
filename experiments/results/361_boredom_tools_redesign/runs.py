"""The strong player's runs per timeline, from `timelines --json` reads (farm-seeds output).

Usage: python experiments/results/361_boredom_tools_redesign/runs.py LABEL=FILE [LABEL=FILE ...]

Per read and timeline: careers, mean runs (Act 2's, as the read counts them), mean and longest
run in years (each timeline's last run, cut short by its end, left out), and the mean final
ranks.
"""

import json
import statistics as st
import sys


def load(path):
    out = {}
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if not line.startswith("{"):
            continue
        rec = json.loads(line)
        car = rec.get("career") or {}
        for i, f in enumerate(car.get("falls", [])):
            runs = [r for r in f["end"]["chronicle"]["runs"] if not r["start"].get("act1")]
            # The timeline's last run is cut short by its end: left out of the lengths.
            lengths = [r["days"] for r in runs[:-1] if r["days"] > 0]
            out.setdefault(i + 1, []).append(dict(runs=f["runs"], lengths=lengths, ranks=f["ranks"]))
    return out


def main():
    print("| read | timeline | careers | runs (mean) | run length, mean (years) | longest run (years) | ranks H/N/R (mean) |")
    print("|---|---|---|---|---|---|---|")
    for arg in sys.argv[1:]:
        label, path = arg.split("=", 1)
        data = load(path)
        for t in sorted(data):
            rows = data[t]
            lens = [d for r in rows for d in r["lengths"]]
            longest = max(lens) if lens else 0
            ranks = "/".join(
                f"{st.mean(r['ranks'].get(a, 0) for r in rows):.1f}" for a in ("humanist", "nationalist", "rationalist")
            )
            print(
                f"| {label} | {t} | {len(rows)} | {st.mean(r['runs'] for r in rows):.2f} | "
                f"{st.mean(lens) / 365:.2f} | {longest / 365:.1f} | {ranks} |"
            )


if __name__ == "__main__":
    main()
