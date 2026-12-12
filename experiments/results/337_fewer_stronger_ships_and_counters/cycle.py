"""337: one counter-table candidate end to end: counters.py at a lean, 319's worth fit on
random mixes (gen_mixes.py starts, `hh-sim odds read`, 319's fit.py), costs moved with the
worths (refit.py), then 238's mix bar on scripts/shipcal/calib.py (singles and mixes, rank 5,
16 seeds): the best mix's B50 against the best single's.

    python cycle.py BASE.json LEAN TAG [--table FILE.json]   # in out/337_fewer_stronger_ships_and_counters/

--table: a counter table (JSON {ship: {enemy: factor}}) in place of counters.py's.
Writes OUT/c_TAG.json (the candidate, worths and costs fitted) and OUT/c_TAG.txt.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(ROOT, 'out', '337_fewer_stronger_ships_and_counters')
EXE = os.path.join(ROOT, 'target', 'release', 'hh-sim.exe')
FIT = os.path.join(ROOT, 'experiments', 'results', '319_battle_overhaul', 'fit.py')
CALIB = os.path.join(ROOT, 'scripts', 'shipcal', 'calib.py')
STARTS = os.path.join(OUT, 'mixes_starts.json')
# Small ships with capitals, beside calib's built-in mixes (budget shares).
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


def main():
    base, lean, tag = sys.argv[1], sys.argv[2], sys.argv[3]
    log = []
    c0 = os.path.join(OUT, f'c_{tag}_0.json')
    sh([sys.executable, os.path.join(HERE, 'counters.py'), base, c0, '--lean', lean])
    if '--table' in sys.argv:
        cfg = json.load(open(c0, encoding='utf-8'))
        cfg['counters']['table'] = json.load(open(sys.argv[sys.argv.index('--table') + 1], encoding='utf-8'))
        sys.path.insert(0, HERE)
        from rescale import dump
        open(c0, 'w', encoding='utf-8', newline='\n').write(dump(cfg))
    rows = os.path.join(OUT, f'c_{tag}_w.csv')
    with open(rows, 'w') as f:
        subprocess.run([EXE, 'odds', 'read', '--battle-config', c0, '--starts', STARTS, '--targets', '0.8,1,1.25',
                        '--battles', '1', '--waves', 'all', '--threads', '3'], stdout=f, check=True, cwd=ROOT)
    fit = sh([sys.executable, FIT, c0, STARTS, rows])
    log.append(fit)
    worths = dict(re.findall(r'^  (\w+)\s+([\d.]+)$', fit, re.M))
    c1 = os.path.join(OUT, f'c_{tag}.json')
    log.append(sh([sys.executable, os.path.join(HERE, 'refit.py'), c0, c1, ','.join(f'{k}={v}' for k, v in worths.items())]))
    env = dict(os.environ, THREADS='3')
    s = sh([sys.executable, CALIB, 'singles', '--config', c1, '--out', os.path.join(OUT, 'cal'), '--tag', tag], env=env)
    extra = []
    for name, spec in EXTRA_MIXES.items():
        extra += ['--mix', f'{name}={spec}']
    m = sh([sys.executable, CALIB, 'mixes', '--config', c1, '--out', os.path.join(OUT, 'cal'), '--tag', tag, '--no-loo',
            '--budgets', '200,1200,18'] + extra, env=env)
    log += [s, m]
    sj = json.loads(s.split('JSON ', 1)[1])
    mj = json.loads(m.split('JSON ', 1)[1])
    singles = sorted((r['B50'], r['type']) for r in sj if r['B50'])
    mixes = sorted((r['B50'], r['mix']) for r in mj if r['B50'])
    bs, bm = singles[0], mixes[0]
    line = (f'{tag}: lean {lean}; best single {bs[1]} {bs[0] / 1000:.0f}k, best mix {bm[1]} {bm[0] / 1000:.0f}k, '
            f'margin {1 - bm[0] / bs[0]:+.1%}; singles ' + ' '.join(f'{t} {b / 1000:.0f}k' for b, t in singles))
    log.append(line)
    open(os.path.join(OUT, f'c_{tag}.txt'), 'w', encoding='utf-8').write('\n'.join(log))
    print(line)


if __name__ == '__main__':
    main()
