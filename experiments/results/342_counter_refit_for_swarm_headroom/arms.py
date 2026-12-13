"""342: `--battle-config` arms of one candidate, at each `swarm_scale`, with each wave's threat
times its played correction (319's fit_played.py; `ratio_for_90` is configs/baseline.json's,
moved there by hand).

    python arms.py CANDIDATE.json OUTDIR S1,S2,... [--threat c1,c2,c3]

Writes OUTDIR/s<S>.json per scale.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '337_fewer_stronger_ships_and_counters'))
from rescale import dump, fmt  # noqa: E402


def main():
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        return 1
    cfg = json.load(open(a[0], encoding='utf-8'))
    if '--threat' in a:
        cs = [float(x) for x in a[a.index('--threat') + 1].split(',')]
        for w, c in zip(cfg['waves']['list'], cs):
            w['threat'] = fmt(round(float(w['threat']) * c, 2))
    os.makedirs(a[1], exist_ok=True)
    for s in a[2].split(','):
        cfg['waves']['swarm_scale'] = s
        open(os.path.join(a[1], f's{s}.json'), 'w', encoding='utf-8', newline='\n').write(dump(cfg))
    print('threats', [w['threat'] for w in cfg['waves']['list']])
    return 0


if __name__ == '__main__':
    sys.exit(main())
