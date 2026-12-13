"""`hh-sim odds read` rows tabled: per target ratio (and per wave), the measured win rate
with its SE, against the mean of each fight's shown odds over the bin (r^k/(1+r^k) at
each fight's own ratio, k = ln 9 / ln R90; not the odds at the bin's mean ratio). Also the
max |measured - shown| over bins with 100+ fights. 319's odds_table.py
(experiments/results/319_battle_overhaul/), unchanged but for reading UTF-8.

usage: python scripts/shipcal/odds_table.py ROWS.csv R90 [--markdown] [--scale a,b,c]
--scale: preview new threats (each wave's ratio divided by its factor).
"""
import csv, math, sys, collections

if len(sys.argv) < 3 or sys.argv[1] in ('-h', '--help'):
    print(__doc__)
    sys.exit(0 if len(sys.argv) > 1 else 1)

rows = list(csv.DictReader(open(sys.argv[1], encoding='utf-8')))
r90 = float(sys.argv[2])
if '--scale' in sys.argv:
    f = [float(x) for x in sys.argv[sys.argv.index('--scale') + 1].split(',')]
    for r in rows:
        r['ratio'] = str(float(r['ratio']) / f[int(r['wave']) - 1])
k = math.log(9) / math.log(r90)
odds = lambda r: r ** k / (1 + r ** k) if r > 0 else 0.0
md = '--markdown' in sys.argv


def table(sel, label):
    by = collections.defaultdict(list)
    for r in sel:
        by[float(r['target'])].append(r)
    worst = 0
    lines = []
    for t in sorted(by):
        v = by[t]
        n = len(v)
        won = sum(1 for r in v if r['won'] in ('1', 'true', 'won'))
        p = won / n
        se = math.sqrt(max(p * (1 - p), 1e-9) / n)
        mr = sum(float(r['ratio']) for r in v) / n
        shown = sum(odds(float(r['ratio'])) for r in v) / n
        if n >= 100:
            worst = max(worst, abs(p - shown))
        lines.append((t, n, mr, p, se, shown))
    if md:
        print(f"\n**{label}** (worst gap {worst*100:.1f} points)\n")
        print("| Target | Fights | Mean ratio | Won | SE | Shown odds |\n|---|---|---|---|---|---|")
        for t, n, mr, p, se, shown in lines:
            print(f"| {t:.2f} | {n} | {mr:.3f} | {p*100:.1f}% | {se*100:.1f} | {shown*100:.1f}% |")
    else:
        print(f"{label}: worst gap {worst*100:.1f} points")
        for t, n, mr, p, se, shown in lines:
            print(f"  {t:.2f} n={n:5d} ratio={mr:.3f} won={p*100:5.1f}% ±{se*100:.1f}  shown={shown*100:5.1f}%")


if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')
table(rows, 'all waves')
for w in ('1', '2', '3'):
    table([r for r in rows if r['wave'] == w], f'wave {w}')
