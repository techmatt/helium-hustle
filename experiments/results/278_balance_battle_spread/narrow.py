"""Win rate in narrow bins around the two bar ratios (278), from `hh-sim odds read` CSV.

    python experiments/results/278_balance_battle_spread/narrow.py ROWS.csv

Prints fights, wins and the win rate with its standard error in 0.975-1.025 and 1.225-1.275
(the bars' own ratios, 1.0 and 1.25, give or take 2.5%), overall and by wave.
"""
import csv
import math
import sys

BINS = [(0.975, 1.025), (1.225, 1.275)]


def line(label, rows):
    n = len(rows)
    w = sum(int(r["won"]) for r in rows)
    p = w / n if n else 0.0
    se = math.sqrt(p * (1 - p) / n) * 100 if n else 0.0
    print(f"{label:<22} {n:>6} {w:>6} {p * 100:6.1f}% {se:5.1f}")


def main():
    rows = list(csv.DictReader(open(sys.argv[1], newline="")))
    waves = sorted({r["wave"] for r in rows})
    print(f"{'bin':<22} {'fights':>6} {'wins':>6} {'rate':>7} {'SE':>5}")
    for lo, hi in BINS:
        inside = [r for r in rows if lo <= float(r["ratio"]) < hi]
        line(f"{lo}-{hi}", inside)
        for w in waves:
            line(f"  wave {w}", [r for r in inside if r["wave"] == w])


if __name__ == "__main__":
    main()
