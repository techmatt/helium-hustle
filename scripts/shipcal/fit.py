"""Fit each ship type's worth, each wave's threat correction and the odds' steepness from
`hh-sim odds read` rows (CSV) on starts (JSON): won ~ logistic(k (ln sum_t w_t A_t - ln W - b_wave)),
A_t the type's summed unit strength at worth 1 (the config the read ran on), W the wave's
strength (the read's E / ratio). The fitted factors on the read's worths are normalized to
geometric mean 1. 319's fit.py (experiments/results/319_battle_overhaul/), unchanged but for
reading its files as UTF-8 and a usage line that names no option it lacks (319's named
`--norm` and `--fix`, which it never read).

usage: python scripts/shipcal/fit.py CONFIG.json STARTS.json ROWS.csv [ROWS2.csv ...] [--mixed]
prints: worths, b per wave (threat x e^b makes ratio 1 even), k (ratio_for_90 = 9^(1/k)),
and a calibration table of predicted vs measured by ratio bin and by dominant type.
--mixed: fit only fights whose fleet no type holds half of. Needs numpy and scipy.
"""
import csv, json, math, sys, collections

if len(sys.argv) < 4 or sys.argv[1] in ('-h', '--help'):
    print(__doc__)
    sys.exit(0 if len(sys.argv) > 1 else 1)

import numpy as np
from scipy.optimize import minimize

args = [a for a in sys.argv[1:] if not a.startswith('--')]
cfg = json.load(open(args[0], encoding='utf-8'))
starts = json.load(open(args[1], encoding='utf-8'))
TYPES = ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"]
scale = float(cfg['waves']['strength_scale'])
rowcfg = {r['id']: r for r in cfg['ships']}


def s0(t):
    r = rowcfg[t]
    fire = sum(float(a['strength']) for a in r['abilities'] if a['kind'] != 'repair')
    return math.sqrt(float(r['hull']) * fire) * scale * float(r.get('worth', '1'))


S = {t: s0(t) for t in TYPES}
X, LW, WAVE, Y, DOM = [], [], [], [], []
for path in args[2:]:
    for row in csv.DictReader(open(path, encoding='utf-8')):
        st = starts[int(row['start'])]['fight']['start']
        ships = st['ships']
        n = int(row['ships'])
        m = len(ships)
        pick = [ships[i * m // max(n, 1)] for i in range(n)]
        cs = float(st['combat_strength'])
        a = np.array([sum(S[t] for t in pick if t == u) * cs for u in TYPES])
        e = a.sum()
        ratio = float(row['ratio'])
        if e <= 0 or ratio <= 0:
            continue
        X.append(a)
        LW.append(math.log(e / ratio))
        WAVE.append(int(row['wave']) - 1)
        Y.append(1 if row['won'] in ('1', 'true', 'won') else 0)
        c = collections.Counter(pick)
        DOM.append(c.most_common(1)[0][0] if c.most_common(1)[0][1] / n >= 0.5 else 'mixed')
X = np.array(X); LW = np.array(LW); WAVE = np.array(WAVE); Y = np.array(Y)
if '--mixed' in sys.argv:
    keep = np.array([d == 'mixed' for d in DOM])
    X, LW, WAVE, Y = X[keep], LW[keep], WAVE[keep], Y[keep]
    DOM = [d for d in DOM if d == 'mixed']
# X holds A_t at the read's worths; refit relative worths on top.
print(f"{len(Y)} fights, won {Y.mean():.3f}")


def unpack(p):
    lw = np.concatenate([[0.0], p[:7]])  # picket's log-worth fixed at 0, renormalized after
    return lw, p[7:10], math.exp(p[10])


def nll(p):
    lw, b, k = unpack(p)
    z = k * (np.log(X @ np.exp(lw)) - LW - b[WAVE])
    return np.sum(np.logaddexp(0, -z) * Y + np.logaddexp(0, z) * (1 - Y))


res = minimize(nll, np.zeros(11) + np.array([0] * 10 + [math.log(10)]), method='L-BFGS-B')
lw, b, k = unpack(res.x)
g = lw.mean()
lw = lw - g
b = b - g
read_w = np.array([float(rowcfg[t].get('worth', '1')) for t in TYPES])
print("worth (relative to the read's, times the read's):")
for t, v, r0 in zip(TYPES, np.exp(lw), read_w):
    print(f"  {t:12s} {v * r0:.3f}")
print("threat x e^b per wave:", [f"{math.exp(x):.3f}" for x in b])
print(f"k = {k:.2f}, ratio_for_90 = {9 ** (1 / k):.3f}")
z = k * (np.log(X @ np.exp(lw)) - LW - b[WAVE])
p = 1 / (1 + np.exp(-z))
r = np.exp(np.log(X @ np.exp(lw)) - LW - b[WAVE])
print("by fitted ratio bin: measured / predicted / n")
edges = [0, 0.7, 0.8, 0.9, 0.95, 1.0, 1.05, 1.1, 1.2, 1.3, 1.5, 9]
for wv in range(3):
    line = []
    for lo, hi in zip(edges, edges[1:]):
        sel = (WAVE == wv) & (r >= lo) & (r < hi)
        if sel.sum():
            line.append(f"{lo:.2f}:{Y[sel].mean():.2f}/{p[sel].mean():.2f}/{sel.sum()}")
    print(f" wave {wv + 1}: " + "  ".join(line))
print("by dominant type: measured / predicted / n")
for t in TYPES + ['mixed']:
    sel = np.array([d == t for d in DOM])
    if sel.sum():
        print(f"  {t:12s} {Y[sel].mean():.3f} {p[sel].mean():.3f} {sel.sum()}")
