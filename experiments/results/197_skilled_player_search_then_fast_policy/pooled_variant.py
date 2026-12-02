"""197: the variant's sum paid and credits earned, seed by seed, over both held-out seed sets.

Reads reads/read_variant.txt and reads/confirm_variant.txt (the skilled player's first
table) and reads/old_player_variant.txt and reads/confirm_old_player_variant.txt (today's
player), pairs them by seed and prints each seed, the pooled medians and how many seeds
each side wins. usage: python pooled_variant.py   (from the repo root)
"""
import os
import statistics
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), "reads")


def rows(path, first_table_only=True):
    out, head = {}, None
    for line in open(os.path.join(R, path), encoding="utf-8"):
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| seed"):
            if head and first_table_only:
                break
            head = cells
        elif head and cells and cells[0].isdigit():
            out[int(cells[0])] = dict(zip(head, cells))
    return out


new = {**rows("read_variant.txt"), **rows("confirm_variant.txt")}
old = {**rows("old_player_variant.txt"), **rows("confirm_old_player_variant.txt")}
print("| seed | skilled (197): earned | paid, summed | today's skilled: earned | paid, summed | ahead on paid |")
print("|---|---|---|---|---|---|")
pairs = []
for seed in sorted(new):
    n, o = new[seed], old[seed]
    a = (int(n["earned"]), int(n["paid, summed"]), int(o["earned"]), int(o["paid, summed"]))
    pairs.append(a)
    print(f"| {seed} | {a[0]} | {a[1]} | {a[2]} | {a[3]} | {'197' if a[1] > a[3] else 'today' if a[1] < a[3] else 'tie'} |")
med = lambda i: int(statistics.median(p[i] for p in pairs))
wins = sum(p[1] > p[3] for p in pairs)
print(f"| median of {len(pairs)} | {med(0)} | {med(1)} | {med(2)} | {med(3)} | 197 on {wins} of {len(pairs)} seeds |")
