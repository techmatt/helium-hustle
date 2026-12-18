"""Times builds and knob sets back to back, one career at a time (394).

    python timing.py --timelines 8 --seeds 5711,5712 NAME=EXE[:KNOBS] ...

Each seed plays `timelines --seed S --timelines N --player strong --ideology nationalist --json`
once per entry, in turn, on one thread; prints each entry's total wall seconds, its ratio to
the first entry, its ticks and its timelines won. A timing read: a loaded box makes it an
upper bound.
"""
import json
import os
import subprocess
import sys
import time


def main():
    a = sys.argv[1:]
    opt = {}
    while a and a[0].startswith('--'):
        opt[a[0]] = a[1]
        a = a[2:]
    n = opt.get('--timelines', '8')
    seeds = opt.get('--seeds', '5711,5712').split(',')
    entries = []
    for e in a:
        name, rest = e.split('=', 1)
        exe, _, knobs = rest.partition(':')
        entries.append((name, os.path.abspath(exe), knobs))
    wall = {name: 0.0 for name, _, _ in entries}
    won = {name: 0 for name, _, _ in entries}
    ticks = {name: 0 for name, _, _ in entries}
    for s in seeds:
        for name, exe, knobs in entries:
            cmd = [exe, 'timelines', '--seed', s, '--timelines', n, '--player', 'strong',
                   '--ideology', 'nationalist', '--json']
            if knobs:
                cmd += ['--knobs', knobs]
            t0 = time.perf_counter()
            out = subprocess.run(cmd, capture_output=True, text=True, encoding='utf-8')
            dt = time.perf_counter() - t0
            if out.returncode != 0:
                sys.exit(f'{name} seed {s}: {out.stderr[-400:]}')
            career = json.loads(out.stdout)
            wall[name] += dt
            won[name] += sum(1 for f in career['falls'] if f['end']['outcome'] == 'won')
            ticks[name] += career.get('ticks', 0)
            print(f'  seed {s} {name}: {dt:.1f} s', flush=True)
    base = wall[entries[0][0]]
    for name, _, _ in entries:
        print(f'{name}: {wall[name]:.1f} s, x{wall[name] / base:.3f} of {entries[0][0]}, '
              f'{ticks[name]} ticks, won {won[name]}')


main()
