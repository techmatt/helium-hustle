"""New worths into a battle config, each ship's cost moved with its worth (319's rule: cost
tracks worth x sqrt(hull x fire), so at an unchanged hull and fire the cost goes as the worth;
the start's pair keeps its 1.15 because it moves in proportion), rounded to 50. 337's refit.py
(experiments/results/337_fewer_stronger_ships_and_counters/, with 342's stored-worth fix),
importing battlecfg.py beside it.

    python scripts/shipcal/refit.py IN.json OUT.json picket=0.6,cutter=1.2,...
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from battlecfg import fmt, write  # noqa: E402


def refit(cfg, new):
    """Set each named ship's worth (rounded to 0.01) and move its cost with it."""
    for s in cfg['ships']:
        if s['id'] in new:
            # 342: the stored (rounded) worth, so cost over shown strength stays equal across types.
            w0, w1 = float(s['worth']), round(new[s['id']], 2)
            s['cost'] = fmt(round(float(s['cost']) * w1 / w0 / 50) * 50)
            s['worth'] = fmt(round(w1, 2))


def main():
    a = sys.argv[1:]
    if len(a) != 3 or a[0] in ('-h', '--help'):
        print(__doc__)
        return 0 if a else 1
    cfg = json.load(open(a[0], encoding='utf-8'))
    refit(cfg, {k: float(v) for k, v in (kv.split('=') for kv in a[2].split(','))})
    write(cfg, a[1])
    for s in cfg['ships']:
        print(f"{s['id']:12s} worth {s['worth']:>5} cost {s['cost']:>7}")
    return 0


if __name__ == '__main__':
    sys.exit(main())
