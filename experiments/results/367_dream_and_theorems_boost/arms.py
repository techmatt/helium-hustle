"""Run arms from 366's frozen checkpoints: one timeline each.

    python arms.py EXE OUTDIR ARMSPEC [ARMSPEC ...] [--ideo nationalist,rationalist] [-j 6]

ARMSPEC is name=knobs (knobs may be empty: base=). Writes OUTDIR/<seed>_<ideo>_<arm>.json,
skipping files already there.
"""
import concurrent.futures as cf
import os
import subprocess
import sys

CK = 'C:/Code/helium-hustle-control/.conductor/kept/helium-hustle/366_winning_generalist/checkpoints'
SEEDS = [5474, 5475, 5477, 5478, 5479, 5482, 5484, 5485, 5487, 5488, 5489, 5490, 5491]


def main():
    a = sys.argv[1:]
    exe, out = a[0], a[1]
    ideos = ['nationalist', 'rationalist']
    jobs = 6
    cfg = 'configs/baseline.json'
    arms = []
    i = 2
    while i < len(a):
        if a[i] == '--ideo':
            ideos = a[i + 1].split(',')
            i += 2
        elif a[i] == '--ck':
            global CK
            CK = a[i + 1]
            i += 2
        elif a[i] == '--config':
            cfg = a[i + 1]
            i += 2
        elif a[i] == '-j':
            jobs = int(a[i + 1])
            i += 2
        else:
            arms.append(a[i].split('=', 1))
            i += 1
    os.makedirs(out, exist_ok=True)
    tasks = []
    for name, knobs in arms:
        for ideo in ideos:
            for s in SEEDS:
                path = os.path.join(out, f'{s}_{ideo}_{name}.json')
                if os.path.exists(path):
                    continue
                cmd = [exe, 'timelines', '--from', f'{CK}/{s}_g.json', '--timelines', '1', '--json',
                       '--player', 'strong', '--ideology', ideo, '--config', cfg]
                if knobs:
                    cmd += ['--knobs', knobs]
                tasks.append((path, cmd))

    def run(t):
        path, cmd = t
        r = subprocess.run(cmd, capture_output=True, text=True,
                           creationflags=0x00004000)  # BELOW_NORMAL_PRIORITY_CLASS
        if r.returncode != 0:
            return f'FAIL {path}: {r.stderr[-400:]}'
        with open(path + '.tmp', 'w') as f:
            f.write(r.stdout)
        os.replace(path + '.tmp', path)
        return f'ok {path}'

    with cf.ThreadPoolExecutor(jobs) as ex:
        for msg in ex.map(run, tasks):
            print(msg, flush=True)
    print('ALL DONE', flush=True)


if __name__ == '__main__':
    main()
