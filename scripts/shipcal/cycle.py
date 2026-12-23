"""One counter-table candidate end to end: the table, 319's worth fit on random mixes
(`hh-sim odds read` on mixes.py starts, fit.py), costs moved with the worths (refit.py), then
238's bar (bar238.py: calib singles and mixes and the margin line) at each `swarm_scale`.
342's cycle.py (experiments/results/342_counter_refit_for_swarm_headroom/), itself 337's
without the counters.py lean, which stays with 337.

    python scripts/shipcal/cycle.py BASE.json TABLE TAG [--tables FILE] [--scales S1,S2]
        [--seeds 16] [--first-seed 5027] [--starts F] [--out DIR]

TABLE: a file {ship: {drone, lancer, mothership, fast}} (fast: Scout and Surveyor), a name in
--tables (default 342's tables.json), or "-" for BASE's table (TAG "-" reads as `main`).
--scales: the swarm_scale values the bar runs at (default BASE's own).
--starts: the worth fit's start set. Without it the fit reads the pinned set, mixes.py's
`2800 342` at its default sizes, built once into DIR/mixes_starts_342.json: keep one start
set across the tables compared, and check a winner's worths on a second (`mixes.py N SEED`).
Writes to --out (default out/shipcal/): c_TAG_0.json (the table on BASE), c_TAG_w.csv (the
odds rows), c_TAG.json (worths and costs fitted, at BASE's swarm_scale), c_TAG_sS.json per
scale and c_TAG.txt (the fit, the refit and the margin lines). Needs a release hh-sim (HH_SIM,
env, names another build), numpy and scipy; THREADS (env, default 3; 342 ran 6) threads.
"""
import argparse
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
from bar238 import OUT, bar, sh  # noqa: E402
from battlecfg import write  # noqa: E402
import mixes  # noqa: E402

EXE = os.path.abspath(os.environ.get('HH_SIM') or os.path.join(ROOT, 'target', 'release', 'hh-sim.exe'))
TABLES = os.path.join(ROOT, 'experiments', 'results', '342_counter_refit_for_swarm_headroom', 'tables.json')
THREADS = os.environ.get('THREADS', '3')
PINNED = (2800, 342)  # mixes.py N SEED of the default start set (342's)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('base', metavar='BASE.json')
    ap.add_argument('table', metavar='TABLE')
    ap.add_argument('tag', metavar='TAG')
    ap.add_argument('--tables', default=TABLES, help="named tables (default 342's tables.json)")
    ap.add_argument('--scales', help="the swarm_scale values the bar runs at (default BASE's own)")
    ap.add_argument('--seeds', default='16')
    ap.add_argument('--first-seed', default='5027')
    ap.add_argument('--starts', help='the worth fit\'s start set (default: the pinned mixes.py 2800 342)')
    ap.add_argument('--out', default=OUT, help='output folder (default out/shipcal/)')
    a = ap.parse_args()
    out = a.out
    os.makedirs(out, exist_ok=True)
    tag = 'main' if a.tag == '-' else a.tag
    starts = a.starts
    if not starts:
        starts = os.path.join(out, f'mixes_starts_{PINNED[1]}.json')
        if not os.path.exists(starts):
            mixes.write(PINNED[0], PINNED[1], starts)
    log = []
    cfg = json.load(open(a.base, encoding='utf-8'))
    if a.table != '-':
        if a.table.endswith('.json'):
            t = json.load(open(a.table, encoding='utf-8'))
        else:
            t = json.load(open(a.tables, encoding='utf-8'))[a.table]
        cfg['counters']['table'] = {
            ship: {'drone': v['drone'], 'lancer': v['lancer'], 'mothership': v['mothership'],
                   'scout': v['fast'], 'surveyor': v['fast']}
            for ship, v in t.items()}
    c0 = os.path.join(out, f'c_{tag}_0.json')
    write(cfg, c0)
    rows = os.path.join(out, f'c_{tag}_w.csv')
    with open(rows, 'w', encoding='utf-8') as f:
        subprocess.run([EXE, 'odds', 'read', '--battle-config', c0, '--starts', starts, '--targets', '0.8,1,1.25',
                        '--battles', '1', '--waves', 'all', '--threads', THREADS], stdout=f, check=True,
                       cwd=os.environ.get('HH_SIM_CWD') or ROOT)
    fit = sh([sys.executable, os.path.join(HERE, 'fit.py'), c0, starts, rows])
    log.append(fit)
    worths = dict(re.findall(r'^  (\w+)\s+([\d.]+)$', fit, re.M))
    c1 = os.path.join(out, f'c_{tag}.json')
    log.append(sh([sys.executable, os.path.join(HERE, 'refit.py'), c0, c1,
                   ','.join(f'{k}={v}' for k, v in worths.items())]))
    lines = [f'{tag}: worths ' + ' '.join(f'{k} {float(v):.2f}' for k, v in worths.items())]
    for s in (a.scales or str(cfg['waves']['swarm_scale'])).split(','):
        cs = json.load(open(c1, encoding='utf-8'))
        cs['waves']['swarm_scale'] = s
        p = os.path.join(out, f'c_{tag}_s{s}.json')
        write(cs, p)
        lines.append(f'{tag} @ {s}: ' + bar(p, f'{tag}_s{s}', a.seeds, a.first_seed, '5', out))
    log += lines
    with open(os.path.join(out, f'c_{tag}.txt'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(log))
    print('\n'.join(lines))
    return 0


if __name__ == '__main__':
    sys.exit(main())
