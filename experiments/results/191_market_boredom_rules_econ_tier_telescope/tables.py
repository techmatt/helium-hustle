"""The arc table of an `axes --last-run 3 --reference` read, one row a case:

    python tables.py fresh_off_3519.txt fresh_on_3519.txt

Rank 5 (run, day), the Telescope (run 3's day, or how much of each cost was paid), run 3's
days, credits earned and launch share, then a count line per axis.
"""
import re
import sys


def rows(text, title):
    part = text.split(title, 1)[1].split("\n## ", 1)[0]
    for line in part.splitlines():
        c = [x.strip() for x in line.strip("|").split("|")]
        if c and c[0] == "skilled":
            yield c


for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    first = text.split("\n## ", 1)[0]
    runs = {(c[1], c[2]): c for c in rows("## x\n" + first, "## x")}
    out3 = {(c[1], c[2]): c for c in rows(text, "## Run 3's output")}
    paid = {(c[1], c[2]): c for c in rows(text, "paid at the case's end")}
    print(f"\n`{path}`\n")
    print("| Axis | Seed | Rank 5 | Telescope | Run 1, 2, 3 days | Run 3 credits earned | from launches |")
    print("|---|---|---|---|---|---|---|")
    done = {}
    for key, c in runs.items():
        days = [re.match(r"(\d+)", r.strip()).group(1) for r in re.split(r"\),\s*", c[4]) if r.strip()]
        m = re.findall(r"dst@(\d+)", c[4])
        run_list = re.split(r"\),\s*", c[4])
        when = "-"
        for i, r in enumerate(run_list):
            d = re.search(r"dst@(\d+)", r)
            if d:
                when = f"run {i + 1} day {d.group(1)}"
        if when == "-":
            when = "no (paid " + paid[key][5] + ")"
        o = out3[key]
        if len(days) == 3:
            days[2] = o[3]  # the run's own length (the list gives the day rank 5 came when it came there)
        earned, launch = float(o[9]), float(o[10])
        share = f"{round(100 * launch / earned)}%" if earned else "-"
        print(f"| {key[0]} | {key[1]} | {c[3]} | {when} | {', '.join(days)} | {round(earned)} | {share} |")
        a = done.setdefault(key[0], [0, 0, 0])
        a[0] += 1
        a[1] += when.startswith("run 3")
        a[2] += when.startswith("run 1") or when.startswith("run 2")
    print()
    for axis, (n, r3, early) in done.items():
        print(f"- {axis}: the Telescope in run 3 on {r3} of {n} seeds; before run 3 on {early}.")
