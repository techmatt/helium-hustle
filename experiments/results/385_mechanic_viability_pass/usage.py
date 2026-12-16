"""385: what a player uses, from farmed `timelines --json` careers.

    python usage.py ARM.jsonl [ARM2.jsonl ...] [--from 2]

Per arm, timelines `--from` (default 2) on: timelines won; then each building's copies the
player bought a timeline (`spent`, its own buys) and the share of timelines buying any; each
project's credits paid in a timeline (`ship_funding.credits_to`: every project the player
funded, but only on days a Ships-group class is open, so a project finished earlier, the
Telescope or Artificial Cognition, reads 0) and the share of timelines paying any; each ship class built a timeline
(`ship_funding.built`). Content order; rows nobody touched read 0. Standard library.
"""
import json
import os
import sys

ROOT = os.path.join(os.path.dirname(__file__), '..', '..', '..', 'content')


def load(path):
    out = []
    with open(path) as f:
        for line in f:
            if line.strip():
                out.append(json.loads(line))
    return out


def main():
    args = sys.argv[1:]
    first = 2
    if '--from' in args:
        i = args.index('--from')
        first = int(args[i + 1])
        del args[i:i + 2]
    buildings = [b['id'] for b in json.load(open(os.path.join(ROOT, 'buildings.json')))]
    projects = [p['id'] for p in json.load(open(os.path.join(ROOT, 'projects.json')))]
    for path in args:
        tls = [f for rec in load(path) for f in rec['career']['falls'][first - 1:]]
        n = max(len(tls), 1)
        won = sum(1 for f in tls if f['end']['outcome'] == 'won')
        print(f'## {os.path.basename(path)}: {len(tls)} timelines, {won} won\n')
        print('| building | copies/tl | tl buying |')
        print('|---|---|---|')
        for b in buildings:
            c = [f.get('spent', {}).get(b, {}).get('copies', 0) for f in tls]
            print(f'| {b} | {sum(c) / n:.2f} | {sum(1 for x in c if x) / n:.0%} |')
        print('\n| project | credits/tl | tl paying | built/tl |')
        print('|---|---|---|---|')
        for p in projects:
            c = [float(f.get('ship_funding', {}).get('credits_to', {}).get(p, 0)) for f in tls]
            built = [f.get('ship_funding', {}).get('built', {}).get(p, 0) for f in tls]
            print(f'| {p} | {sum(c) / n:.0f} | {sum(1 for x in c if x) / n:.0%} | {sum(built) / n:.2f} |')
        print()


if __name__ == '__main__':
    main()
