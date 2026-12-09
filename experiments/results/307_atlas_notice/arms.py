"""307: play generalist careers in arms (ignore / pay / inert, or any config+knobs) and
save each career's `timelines --json` to out/307_atlas_notice/runs/<tag>_<arm>_<seed>.json.

usage: python arms.py TAG SEEDS(a-b or a,b,c) TIMELINES ARM[,ARM...] [--exe PATH] [--jobs N]
ARM: name=config_path:knobs   (knobs may be empty), e.g. pay=configs/baseline.json:
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
OUT = os.path.join(ROOT, 'out', '307_atlas_notice', 'runs')


def seeds_of(s):
    if '-' in s:
        a, b = s.split('-')
        return list(range(int(a), int(b) + 1))
    return [int(x) for x in s.split(',')]


def main():
    args = sys.argv[1:]
    exe = os.path.join(ROOT, 'target', 'release', 'hh-sim.exe')
    jobs = 6
    if '--exe' in args:
        i = args.index('--exe'); exe = args[i + 1]; del args[i:i + 2]
    if '--jobs' in args:
        i = args.index('--jobs'); jobs = int(args[i + 1]); del args[i:i + 2]
    tag, seeds, want, arms = args[0], seeds_of(args[1]), args[2], args[3].split(',')
    os.makedirs(OUT, exist_ok=True)
    tasks = []
    for arm in arms:
        name, rest = arm.split('=', 1)
        cfg, knobs = rest.split(':', 1) if ':' in rest else (rest, '')
        for s in seeds:
            tasks.append((name, cfg, knobs, s))

    def one(t):
        name, cfg, knobs, s = t
        path = os.path.join(OUT, f'{tag}_{name}_{s}.json')
        if os.path.exists(path):
            return path, 'cached'
        cmd = [exe, 'timelines', '--seed', str(s), '--timelines', want, '--json', '--config', cfg]
        if knobs:
            cmd += ['--knobs', knobs]
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True,
                           creationflags=getattr(subprocess, 'BELOW_NORMAL_PRIORITY_CLASS', 0))
        if r.returncode != 0:
            return path, 'FAIL ' + r.stderr[-500:] + r.stdout[-500:]
        json.loads(r.stdout)
        with open(path, 'w') as f:
            f.write(r.stdout)
        return path, 'ok'

    with ThreadPoolExecutor(jobs) as ex:
        for path, st in ex.map(one, tasks):
            print(st, os.path.basename(path), flush=True)
    print('ALL DONE', flush=True)


if __name__ == '__main__':
    main()
