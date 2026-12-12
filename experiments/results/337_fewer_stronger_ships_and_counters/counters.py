"""337: a counter table along Matt's guidance (Dec 11) into a battle config: capital ships
(Dreadnought, Carrier, Ark, Tender) lean toward the mothership and Lancers, small ships
(Picket, Cutter, Hornet, Ranger) toward Drones; loosely, each type its own values, not one
codified rule. `--lean L` scales every lean from 1 (0: no counters, 1: the table below).

    python counters.py IN.json OUT.json [--lean L]

Columns: drone, lancer, mothership, and the fast pair (Scout and Surveyor, weaponless).
"""
import json
import sys

sys.path.insert(0, __file__.rsplit('\\', 1)[0].rsplit('/', 1)[0])
from rescale import dump  # noqa: E402

LEANS = {
    # small: toward Drones
    'picket': (1.45, 0.80, 0.70, 1.00),
    'cutter': (1.25, 1.05, 0.75, 1.00),
    'hornet': (1.30, 0.90, 0.75, 1.25),
    'ranger': (1.20, 0.85, 0.95, 1.30),
    # capital: toward the mothership and Lancers
    'tender': (0.85, 1.15, 1.25, 0.80),
    'carrier': (0.90, 1.25, 1.25, 0.80),
    'dreadnought': (0.70, 1.30, 1.45, 0.75),
    'ark': (0.80, 1.20, 1.30, 0.80),
    # AEGIS (248's capstone, never drawn): a capital's lean, even on the rest
    'aegis': (1.00, 1.30, 1.40, 1.00),
}


def fmt(x):
    return f'{x:.2f}'.rstrip('0').rstrip('.')


def table(lean):
    out = {}
    for t, (d, l, m, f) in LEANS.items():
        g = lambda v: fmt(1 + lean * (v - 1))
        out[t] = {'drone': g(d), 'lancer': g(l), 'mothership': g(m), 'scout': g(f), 'surveyor': g(f)}
    return out


def main():
    a = sys.argv[1:]
    if len(a) < 2:
        print(__doc__)
        return 1
    lean = float(a[a.index('--lean') + 1]) if '--lean' in a else 1.0
    cfg = json.load(open(a[0], encoding='utf-8'))
    cfg['counters']['table'] = table(lean)
    open(a[1], 'w', encoding='utf-8', newline='\n').write(dump(cfg))
    return 0


if __name__ == '__main__':
    sys.exit(main())
