"""330: first mothership fall per career, for `timelines --json` and `handsfree` farm records.

    python experiments/results/330_skilled_learns_from_handsfree/falls.py A.jsonl [B.jsonl ...] [--vs BASE.jsonl]

Each file: careers that fell the mothership, the median first fall (never = 9), the mean, and
with `--vs` the paired mean difference against BASE on shared seeds with its SE. A
`timelines` record's fall is a timeline ending `won`; a `handsfree` record's (text) a
timeline line with `w3 won`.
"""
import json
import math
import re
import statistics
import sys

NEVER = 9


def firsts(path):
    out = {}
    for line in open(path, encoding='utf-8'):
        if not line.strip():
            continue
        r = json.loads(line)
        first = None
        if 'career' in r:
            for f in r['career']['falls']:
                if f['end']['outcome'] == 'won':
                    first = f['end']['number']
                    break
        else:
            for tl in r['text'].splitlines():
                m = re.match(r'\s*t(\d+)\s', tl)
                if m and first is None and re.search(r'\bw3 won\b', tl):
                    first = int(m.group(1))
        out[r['seed']] = NEVER if first is None else first
    return out


def main():
    args = sys.argv[1:]
    base = None
    if '--vs' in args:
        i = args.index('--vs')
        base = firsts(args[i + 1])
        del args[i:i + 2]
    print('| Read | Fell | Median | Mean | vs base (SE) |')
    print('|---|---|---|---|---|')
    for p in args:
        d = firsts(p)
        xs = list(d.values())
        fell = sum(1 for x in xs if x < NEVER)
        vs = ''
        if base:
            diffs = [d[s] - base[s] for s in d if s in base]
            if len(diffs) > 1:
                se = statistics.stdev(diffs) / math.sqrt(len(diffs))
                vs = f'{statistics.mean(diffs):+.2f} ({se:.2f}), n={len(diffs)}'
        name = p.replace('\\', '/').split('/')[-1]
        print(f'| {name} | {fell}/{len(xs)} | {statistics.median(xs):.1f} | {statistics.mean(xs):.2f} | {vs} |')


if __name__ == '__main__':
    main()
