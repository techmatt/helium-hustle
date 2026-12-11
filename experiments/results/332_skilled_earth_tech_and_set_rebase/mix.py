"""332: the fleet as it met wave 1, per timeline, in `timelines --json` records: median ship
count, summed battle cost (configs/battle.json's `cost`, Lean Fleet's measure) and worth, and
the mean count of each type. Run from the repo root.

    python experiments/results/332_skilled_earth_tech_and_set_rebase/mix.py [--seeds=A-B] A.jsonl ...
"""
import collections
import json
import statistics
import sys

ships = {s['id']: s for s in json.load(open('configs/battle.json'))['ships']}
args = sys.argv[1:]
seeds = range(0, 10**9)
if args and args[0].startswith('--seeds='):
    a, b = args.pop(0)[8:].split('-')
    seeds = range(int(a), int(b) + 1)
for path in args:
    rows = {}
    for line in open(path, encoding='utf-8'):
        r = json.loads(line)
        if r['seed'] not in seeds:
            continue
        for f in r['career']['falls']:
            bs = f['end']['battles']
            if not bs:
                continue
            s = bs[0]['start']['ships']
            d = rows.setdefault(f['end']['number'], {'n': [], 'cost': [], 'worth': [], 'types': collections.Counter(), 'k': 0})
            d['n'].append(len(s))
            d['cost'].append(sum(float(ships[x]['cost']) for x in s))
            d['worth'].append(sum(float(ships[x]['worth']) for x in s))
            d['types'].update(s)
            d['k'] += 1
    print(path)
    for n in sorted(rows):
        d = rows[n]
        t = ' '.join(f"{k}:{v / d['k']:.1f}" for k, v in sorted(d['types'].items()))
        print(f" t{n} ships {statistics.median(d['n']):.0f} cost {statistics.median(d['cost']):.0f} worth {statistics.median(d['worth']):.1f} | {t}")
