"""Per-wave threat correction c_w and one slope k from `hh-sim odds read` rows:
won ~ logistic(k (ln ratio - ln c_w)). New threat = threat x c_w makes ratio 1 even;
ratio_for_90 = 9^(1/k). Also a per-wave k, for information. 319's fit_played.py
(experiments/results/319_battle_overhaul/), unchanged but for reading UTF-8. Needs numpy and
scipy.

usage: python scripts/shipcal/fit_played.py ROWS.csv [ROWS2.csv ...]
"""
import csv, math, sys

if len(sys.argv) < 2 or sys.argv[1] in ('-h', '--help'):
    print(__doc__)
    sys.exit(0 if len(sys.argv) > 1 else 1)

import numpy as np
from scipy.optimize import minimize

R, W, Y = [], [], []
for path in sys.argv[1:]:
    for r in csv.DictReader(open(path, encoding='utf-8')):
        x = float(r['ratio'])
        if x <= 0:
            continue
        R.append(math.log(x)); W.append(int(r['wave']) - 1); Y.append(1 if r['won'] in ('1', 'true', 'won') else 0)
R, W, Y = np.array(R), np.array(W), np.array(Y)


def nll(p, sel=None, one=None):
    k = math.exp(p[0])
    if one is None:
        z = k * (R - p[1:4][W])
        y = Y
    else:
        z = k * (R[sel] - p[1])
        y = Y[sel]
    return np.sum(np.logaddexp(0, -z) * y + np.logaddexp(0, z) * (1 - y))


res = minimize(nll, np.array([math.log(10), 0, 0, 0]), method='L-BFGS-B')
k = math.exp(res.x[0])
print(f"{len(Y)} fights; common k = {k:.2f}, ratio_for_90 = {9 ** (1 / k):.3f}")
print("threat x c per wave:", [f"{math.exp(c):.3f}" for c in res.x[1:4]])
for w in range(3):
    sel = W == w
    r = minimize(lambda p: nll(p, sel, True), np.array([math.log(10), 0]), method='L-BFGS-B')
    kw = math.exp(r.x[0])
    print(f"  wave {w + 1} alone: k = {kw:.2f} (ratio_for_90 {9 ** (1 / kw):.3f}), c = {math.exp(r.x[1]):.3f}, n = {sel.sum()}")
