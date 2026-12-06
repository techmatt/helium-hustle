"""Win rate against the battle summary's strength ratio, from `hh-sim odds read` CSV (278).

    python experiments/results/278_balance_battle_spread/odds_table.py ROWS.csv [--by wave|timeline] [--md]

Prints, per ratio bin, fights, wins and the win rate with its standard error, then a
logistic fit of P(win) = 1 / (1 + (r / r50)^-k) by maximum likelihood: r50 (the even
ratio), k and r90 (the ratio winning 9 in 10). The bars' two bins are 0.95-1.05 and
1.20-1.30.
"""
import csv
import math
import sys

EDGES = [0, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5, 0.55, 0.6, 0.7, 0.8, 0.875, 0.95, 1.05, 1.125, 1.2, 1.3, 1.4, 1.6, 2.0, 1e9]


def load(path):
    with open(path, newline="") as f:
        return [r for r in csv.DictReader(f)]


def fit(rows):
    xs = [(math.log(float(r["ratio"])), int(r["won"])) for r in rows if float(r["ratio"]) > 0]
    if not xs:
        return None
    # Newton on (a, b): P = sigmoid(a + b x), x = ln r.
    a, b = 0.0, 5.0
    for _ in range(400):
        ga = gb = haa = hab = hbb = 0.0
        for x, y in xs:
            z = max(-40.0, min(40.0, a + b * x))
            p = 1 / (1 + math.exp(-z))
            ga += y - p
            gb += (y - p) * x
            w = p * (1 - p)
            haa += w
            hab += w * x
            hbb += w * x * x
        det = haa * hbb - hab * hab
        if det <= 1e-12:
            break
        da = (hbb * ga - hab * gb) / det
        db = (haa * gb - hab * ga) / det
        # Damped: a step at most this big, so a near-separated read still settles.
        scale = max(1.0, abs(da) / 1.0, abs(db) / 3.0)
        da /= scale
        db /= scale
        a += da
        b += db
        if abs(da) + abs(db) < 1e-9:
            break
    if b <= 0:
        return None
    mu = -a / b
    return math.exp(mu), b, math.exp(mu + math.log(9) / b)


def table(rows, md):
    out = []
    head = ("ratio", "fights", "wins", "win rate", "SE")
    if md:
        out.append("| " + " | ".join(head) + " |")
        out.append("|" + "---|" * len(head))
    else:
        out.append("%-12s %7s %6s %9s %6s" % head)
    for lo, hi in zip(EDGES, EDGES[1:]):
        b = [r for r in rows if lo <= float(r["ratio"]) < hi]
        if not b:
            continue
        n = len(b)
        w = sum(int(r["won"]) for r in b)
        p = w / n
        se = math.sqrt(p * (1 - p) / n)
        label = "%g-%g" % (lo, hi) if hi < 1e8 else "%g+" % lo
        if md:
            out.append("| %s | %d | %d | %.0f%% | %.1f |" % (label, n, w, 100 * p, 100 * se))
        else:
            out.append("%-12s %7d %6d %8.1f%% %5.1f" % (label, n, w, 100 * p, 100 * se))
    f = fit(rows)
    if f:
        out.append("fit: r50 %.3f  k %.2f  r90 %.3f  (n %d)" % (f[0], f[1], f[2], len(rows)))
    return "\n".join(out)


def main():
    args = sys.argv[1:]
    md = "--md" in args
    by = None
    if "--by" in args:
        by = args[args.index("--by") + 1]
    paths = [a for a in args if a.endswith(".csv")]
    rows = [r for p in paths for r in load(p)]
    print(table(rows, md))
    if by:
        for key in sorted({r[by] for r in rows}, key=lambda x: int(x)):
            print("\n%s %s" % (by, key))
            print(table([r for r in rows if r[by] == key], md))


if __name__ == "__main__":
    main()
