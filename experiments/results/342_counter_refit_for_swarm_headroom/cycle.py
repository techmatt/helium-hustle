"""342: one counter-table candidate end to end (337's cycle.py, with 238's bar read at several
`swarm_scale` values on 337's battle seeds 5027-5042): the table, 319's worth fit on random
mixes (`hh-sim odds read`, 319's fit.py), costs moved with the worths (337's refit.py), then
calib singles and mixes at each scale and the margin line (best mix's B50 against the best
single's; 238's bar: at least 10%).

    python cycle.py BASE.json TABLE.json TAG [--scales 3.4,3.6] [--seeds 16 --first-seed 5027]

TABLE: a file {ship: {drone, lancer, mothership, fast}} (fast: Scout and Surveyor), a name in
this folder's tables.json, or "-" for BASE's table. Writes out/342_.../c_TAG.json (the candidate at BASE's swarm_scale, worths and
costs fitted), c_TAG_sS.json per scale, and c_TAG.txt.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
R337 = os.path.join(ROOT, 'experiments', 'results', '337_fewer_stronger_ships_and_counters')
sys.path.insert(0, R337)
from rescale import dump  # noqa: E402

OUT = os.path.join(ROOT, 'out', '342_counter_refit_for_swarm_headroom')
EXE = os.path.join(ROOT, 'target', 'release', 'hh-sim.exe')
FIT = os.path.join(ROOT, 'experiments', 'results', '319_battle_overhaul', 'fit.py')
CALIB = os.path.join(ROOT, 'scripts', 'shipcal', 'calib.py')
STARTS = os.path.join(OUT, 'mixes_starts.json')
THREADS = os.environ.get('THREADS', '6')
EXTRA_MIXES = {
    'ranger_dread': 'ranger=2,dreadnought=1',
    'ranger_tender': 'ranger=2,tender=1',
    'ranger_capitals': 'ranger=2,tender=1,dreadnought=1',
    'ranger_carrier': 'ranger=2,carrier=1',
    'small_capital': 'picket=1,ranger=1,dreadnought=1,tender=1',
    'hornet_ranger_tender': 'hornet=1,ranger=1,tender=1',
}


def sh(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, cwd=ROOT, **kw).stdout


def opt(a, name, default):
    return a[a.index(name) + 1] if name in a else default


def write(cfg, path):
    open(path, 'w', encoding='utf-8', newline='\n').write(dump(cfg))


def bar(cfg_path, tag, seeds, first):
    env = dict(os.environ, THREADS=THREADS)
    c = ['--config', cfg_path, '--rank', '5', '--seeds', seeds, '--first-seed', first,
         '--out', os.path.join(OUT, 'cal'), '--tag', tag]
    s = sh([sys.executable, CALIB, 'singles'] + c, env=env)
    extra = []
    for name, spec in EXTRA_MIXES.items():
        extra += ['--mix', f'{name}={spec}']
    m = sh([sys.executable, CALIB, 'mixes'] + c + ['--no-loo', '--budgets', '200,1200,18'] + extra, env=env)
    sj = json.loads(s.split('JSON ', 1)[1])
    mj = json.loads(m.split('JSON ', 1)[1])
    singles = sorted((r['B50'], r['type']) for r in sj if r['B50'])
    mixes = sorted((r['B50'], r['mix']) for r in mj if r['B50'])
    bs, bm = singles[0], mixes[0]
    return (f'best single {bs[1]} {bs[0] / 1000:.0f}k, best mix {bm[1]} {bm[0] / 1000:.0f}k, '
            f'margin {1 - bm[0] / bs[0]:+.1%}; singles ' + ' '.join(f'{t} {b / 1000:.0f}k' for b, t in singles)
            + '; mixes ' + ' '.join(f'{t} {b / 1000:.0f}k' for b, t in mixes[:4]))


def main():
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        return 1
    base, table, tag = a[0], a[1], a[2]
    tag = 'main' if tag == '-' else tag  # argparse reads a leading '-' as a flag
    scales = opt(a, '--scales', '3.4,3.6').split(',')
    seeds, first = opt(a, '--seeds', '16'), opt(a, '--first-seed', '5027')
    log = []
    cfg = json.load(open(base, encoding='utf-8'))
    if table != '-':
        if table.endswith('.json'):
            t = json.load(open(table, encoding='utf-8'))
        else:
            t = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'tables.json'),
                               encoding='utf-8'))[table]
        out = {}
        for ship, v in t.items():
            out[ship] = {'drone': v['drone'], 'lancer': v['lancer'], 'mothership': v['mothership'],
                         'scout': v['fast'], 'surveyor': v['fast']}
        cfg['counters']['table'] = out
    c0 = os.path.join(OUT, f'c_{tag}_0.json')
    write(cfg, c0)
    rows = os.path.join(OUT, f'c_{tag}_w.csv')
    with open(rows, 'w') as f:
        subprocess.run([EXE, 'odds', 'read', '--battle-config', c0, '--starts', STARTS, '--targets', '0.8,1,1.25',
                        '--battles', '1', '--waves', 'all', '--threads', THREADS], stdout=f, check=True, cwd=ROOT)
    fit = sh([sys.executable, FIT, c0, STARTS, rows])
    log.append(fit)
    worths = dict(re.findall(r'^  (\w+)\s+([\d.]+)$', fit, re.M))
    c1 = os.path.join(OUT, f'c_{tag}.json')
    log.append(sh([sys.executable, os.path.join(R337, 'refit.py'), c0, c1,
                   ','.join(f'{k}={v}' for k, v in worths.items())]))
    lines = [f'{tag}: worths ' + ' '.join(f'{k} {float(v):.2f}' for k, v in worths.items())]
    for s in scales:
        cs = json.load(open(c1, encoding='utf-8'))
        cs['waves']['swarm_scale'] = s
        p = os.path.join(OUT, f'c_{tag}_s{s}.json')
        write(cs, p)
        lines.append(f'{tag} @ {s}: ' + bar(p, f'{tag}_s{s}', seeds, first))
    log += lines
    open(os.path.join(OUT, f'c_{tag}.txt'), 'w', encoding='utf-8').write('\n'.join(log))
    print('\n'.join(lines))
    return 0


if __name__ == '__main__':
    sys.exit(main())
