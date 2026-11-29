"""Matt's logged pacing (`gap_min`, `look_min` on action lines, 147) beside casual's looks.

Reads every play log under the playlogs folder that carries `gap_min`, groups its actions
into "visits" (a run of actions with no real-time gap over VISIT_MIN minutes between them),
and prints per run: actions, visits, game days between visits, and the real-minute gaps.
Usage: python pacing.py [PLAYLOG_DIR]
"""
import json
import statistics
import sys
from pathlib import Path

VISIT_MIN = 1.0  # real minutes of no action that end a visit (reading choice, not a rule)

DIR = Path(sys.argv[1] if len(sys.argv) > 1 else r"C:\Code\gdrive-sync\helium-hustle\playlogs")


def pct(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else None


def main():
    for f in sorted(DIR.glob("*.jsonl")):
        acts = []
        for line in f.open(encoding="utf-8"):
            if '"gap_min"' not in line:
                continue
            d = json.loads(line)
            if d.get("kind") == "action":
                acts.append(d)
        if not acts:
            continue
        print(f"## {f.stem}: {len(acts)} actions")
        runs = sorted({a["run"] for a in acts})
        for r in runs:
            ra = [a for a in acts if a["run"] == r]
            gaps = [a["gap_min"] for a in ra if a["gap_min"] is not None]
            looks = [a["look_min"] for a in ra if a["look_min"] is not None]
            visits = []
            for a in ra:
                if not visits or (a["gap_min"] or 0) > VISIT_MIN:
                    visits.append(a)
            days = [b["day"] - a["day"] for a, b in zip(visits, visits[1:])]
            last = max(a["day"] for a in ra)
            act_days = sorted({a["day"] for a in ra})
            step = [b - a for a, b in zip(act_days, act_days[1:])]
            print(
                f"run {r}: {len(act_days)} distinct game days with an action; days between them "
                f"median {statistics.median(step) if step else '-'}, p90 {pct(step, 0.9)}, max {max(step) if step else '-'}"
            )
            print(
                f"run {r}: actions {len(ra)}, visits (gap > {VISIT_MIN} min) {len(visits)}, last action day {last}; "
                f"game days between visits median {statistics.median(days) if days else '-'}, max {max(days) if days else '-'}; "
                f"gap_min median {statistics.median(gaps) if gaps else '-'}, p90 {pct(gaps, 0.9)}, max {max(gaps) if gaps else '-'}; "
                f"look_min median {statistics.median(looks) if looks else '-'}, p90 {pct(looks, 0.9)}"
            )


if __name__ == "__main__":
    main()
