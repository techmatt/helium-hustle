"""238's mix bar on battle configs as they stand, no worth fit: calib.py singles and mixes (the
built-in mixes plus EXTRA_MIXES, no leave-one-out, budgets 200-1200 in 18 steps) and the margin
line, the best mix's B50 against the best single's (238's bar: at least 10% fewer points).
Merges 339's bar238.sh and 342's bar.py / cycle.py `bar()`
(experiments/results/339_player_ship_price_and_battle_achievements/,
experiments/results/342_counter_refit_for_swarm_headroom/); cycle.py imports `bar` from here.

    python scripts/shipcal/bar238.py CONFIG.json [CONFIG2.json ...] [--rank 5] [--seeds 16]
        [--first-seed 5027] [--scales S1,S2] [--tag T] [--out DIR]

--first-seed defaults to 5027, the battle seeds 337-342 tuned on (calib.py's own default is 1):
read a winner again on fresh battle seeds. --scales: the bar on a copy of each config at each
`waves.swarm_scale` (written to --out) in place of the config as it stands. --tag: the rows'
tag (default: `bar_<the config's file stem>`; each row adds `_<first seed>x<seeds>`). One margin line per config and scale, printed and
appended to DIR/bars.txt; calib's rows go to DIR/cal/. --out defaults to out/shipcal/.
Needs a release hh-sim (calib.py's HH_SIM and THREADS, env, apply).
"""
import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
from battlecfg import write  # noqa: E402

CALIB = os.path.join(HERE, 'calib.py')
OUT = os.path.join(ROOT, 'out', 'shipcal')
# Small ships with capitals, beside calib's built-in mixes (budget shares; 337).
EXTRA_MIXES = {
    'ranger_dread': 'ranger=2,dreadnought=1',
    'ranger_tender': 'ranger=2,tender=1',
    'ranger_capitals': 'ranger=2,tender=1,dreadnought=1',
    'ranger_carrier': 'ranger=2,carrier=1',
    'small_capital': 'picket=1,ranger=1,dreadnought=1,tender=1',
    'hornet_ranger_tender': 'hornet=1,ranger=1,tender=1',
}


def sh(cmd):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, cwd=ROOT).stdout


def bar(cfg_path, tag, seeds='16', first='5027', rank='5', out=OUT):
    """The margin line for one config: best single, best mix, margin, the singles, the top mixes."""
    c = ['--config', cfg_path, '--rank', str(rank), '--seeds', str(seeds), '--first-seed', str(first),
         '--out', os.path.join(out, 'cal'), '--tag', tag]
    s = sh([sys.executable, CALIB, 'singles'] + c)
    extra = []
    for name, spec in EXTRA_MIXES.items():
        extra += ['--mix', f'{name}={spec}']
    m = sh([sys.executable, CALIB, 'mixes'] + c + ['--no-loo', '--budgets', '200,1200,18'] + extra)
    sj = json.loads(s.split('JSON ', 1)[1])
    mj = json.loads(m.split('JSON ', 1)[1])
    singles = sorted((r['B50'], r['type']) for r in sj if r['B50'])
    mixes = sorted((r['B50'], r['mix']) for r in mj if r['B50'])
    bs, bm = singles[0], mixes[0]
    return (f'best single {bs[1]} {bs[0] / 1000:.0f}k, best mix {bm[1]} {bm[0] / 1000:.0f}k, '
            f'margin {1 - bm[0] / bs[0]:+.1%}; singles ' + ' '.join(f'{t} {b / 1000:.0f}k' for b, t in singles)
            + '; mixes ' + ' '.join(f'{t} {b / 1000:.0f}k' for b, t in mixes[:4]))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('configs', nargs='+', metavar='CONFIG.json')
    ap.add_argument('--rank', default='5')
    ap.add_argument('--seeds', default='16')
    ap.add_argument('--first-seed', default='5027')
    ap.add_argument('--scales', help='S1,S2: the bar at each swarm_scale')
    ap.add_argument('--tag', help="the rows' tag (default: the config's file name)")
    ap.add_argument('--out', default=OUT, help='output folder (default out/shipcal/)')
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    for path in a.configs:
        tag = a.tag or 'bar_' + os.path.splitext(os.path.basename(path))[0]
        runs = [(os.path.abspath(path), f'{tag}_{a.first_seed}x{a.seeds}', path)]
        if a.scales:
            runs = []
            for s in a.scales.split(','):
                cfg = json.load(open(path, encoding='utf-8'))
                cfg['waves']['swarm_scale'] = s
                p = os.path.join(a.out, f'{tag}_s{s}.json')
                write(cfg, p)
                runs.append((p, f'{tag}_s{s}_{a.first_seed}x{a.seeds}', f'{path} @ {s}'))
        for cfg_path, t, label in runs:
            line = f'{label} (rank {a.rank}, seeds {a.first_seed}+{a.seeds}): ' + bar(
                cfg_path, t, a.seeds, a.first_seed, a.rank, a.out)
            print(line, flush=True)
            with open(os.path.join(a.out, 'bars.txt'), 'a', encoding='utf-8') as f:
                f.write(line + '\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
