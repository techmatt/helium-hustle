"""The win rate in narrow bins around given ratios, all waves and by wave (281).

    python experiments/results/281_battle_fortune_removal_and_fixes/at_ratio.py ROWS.csv [R ...]

ROWS.csv is `hh-sim odds read` output. Default ratios: 1.0 and 1.2 (`ratio_for_90`).
Each ratio gets two bins, +-0.025 and +-0.05; SE is the binomial standard error.
"""
import csv
import math
import sys


def main():
    path = sys.argv[1]
    targets = [float(x) for x in sys.argv[2:]] or [1.0, 1.2]
    rows = list(csv.DictReader(open(path, newline="")))
    print(f"{'bin':<22}{'fights':>8}{'wins':>7}{'rate':>8}{'SE':>6}")
    for t in targets:
        for h in (0.025, 0.05):
            lo, hi = t - h, t + h
            sel = [r for r in rows if lo <= float(r["ratio"]) < hi]
            line(f"{lo:.3f}-{hi:.3f}", sel)
            if h == 0.025:
                for w in ("1", "2", "3"):
                    line(f"  wave {w}", [r for r in sel if r["wave"] == w])


def line(label, sel):
    n = len(sel)
    if n == 0:
        print(f"{label:<22}{0:>8}")
        return
    k = sum(int(r["won"]) for r in sel)
    p = k / n
    se = math.sqrt(p * (1 - p) / n)
    print(f"{label:<22}{n:>8}{k:>7}{100 * p:>7.1f}%{100 * se:>6.1f}")


if __name__ == "__main__":
    main()
