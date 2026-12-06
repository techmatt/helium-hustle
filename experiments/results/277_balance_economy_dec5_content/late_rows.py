"""277's late-row read: `hh-sim late-row` over seeds for each late row's building, buying
against barring from timeline 2's start (the row granted by the Earth Tech row cheat).

    python experiments/results/277_balance_economy_dec5_content/late_rows.py BIN TAG SEEDS [--days N] [--jobs J]

Rows: the Fusion Plant (Industry R11) and the Superconductive Data Center (Industry R7's
pick). Prints per row and seed the credits each side earned, copies bought, Earth Tech made
and fleet strength, and the mean credits change; writes out/277_balance_economy_dec5_content/late/TAG.md.
"""
import os
import re
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
OUT = os.path.join(ROOT, "out", "277_balance_economy_dec5_content", "late")
ROWS = [("fusion_plant_tech", "fusion_plant"), ("superconductive_data_center_tech", "superconductive_data_center")]
LINE = re.compile(r"\s*(buys|barred): (\d+) days, credits (-?\d+), \w+ x(\d+), earth tech made (-?\d+), fleet strength (-?\d+)")


def seeds_of(s):
    out = []
    for part in s.split(","):
        if "-" in part:
            a, b = part.split("-")
            out += list(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return out


def one(binary, row, building, seed, days):
    cmd = [binary, "late-row", "--row", row, "--building", building, "--seed", str(seed), "--days", str(days)]
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    sides = {}
    for line in r.stdout.splitlines():
        m = LINE.match(line)
        if m:
            sides[m.group(1)] = tuple(int(x) for x in m.groups()[1:])
    return row, seed, sides, r.stdout if len(sides) < 2 else ""


def main():
    a = sys.argv[1:]
    binary, tag, seeds = os.path.abspath(a[0]), a[1], seeds_of(a[2])
    days = int(a[a.index("--days") + 1]) if "--days" in a else 20000
    jobs = int(a[a.index("--jobs") + 1]) if "--jobs" in a else 4
    os.makedirs(OUT, exist_ok=True)
    tasks = [(binary, r, b, s, days) for r, b in ROWS for s in seeds]
    with ThreadPoolExecutor(jobs) as ex:
        res = list(ex.map(lambda t: one(*t), tasks))
    out = [f"## {tag}: late rows from timeline 2's start, {days} played days at most", ""]
    for row, building in ROWS:
        out += [f"### {row} ({building})", "",
                "| seed | days | credits buys | credits barred | change | copies | ET made buys | barred | fleet buys | barred |",
                "|---|---|---|---|---|---|---|---|---|---|"]
        ch = []
        for r, s, sides, err in res:
            if r != row:
                continue
            if err:
                out.append(f"| {s} | error | {err.strip()[:80]} |")
                continue
            b, n = sides["buys"], sides["barred"]
            c = 100.0 * (b[1] / n[1] - 1) if n[1] else 0.0
            ch.append(c)
            out.append(f"| {s} | {b[0]} | {b[1]:,} | {n[1]:,} | {c:+.1f}% | {b[2]} | {b[3]:,} | {n[3]:,} | {b[4]:,} | {n[4]:,} |")
        if ch:
            out += ["", f"mean credits change {statistics.mean(ch):+.1f}%, better on {sum(1 for x in ch if x > 0)} of {len(ch)}", ""]
    text = "\n".join(out)
    with open(os.path.join(OUT, f"{tag}.md"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
