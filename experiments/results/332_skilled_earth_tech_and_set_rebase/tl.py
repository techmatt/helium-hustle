"""332: per-timeline medians for `timelines --json` records: Earth Tech made, Proving Grounds
bought and their peak, credits earned, Total Mobilization's day as a share of the timeline's
days (1.2 when not reached), fleet strength, ships, ship tech and shipyard levers and intel
rank at wave 1, and the careers that won each wave.

    python experiments/results/332_skilled_earth_tech_and_set_rebase/tl.py [--seeds=A-B] A.jsonl ...
"""
import json
import statistics
import sys


def med(xs):
    xs = [x for x in xs if x is not None]
    return statistics.median(xs) if xs else None


seeds = None
args = sys.argv[1:]
if args and args[0].startswith('--seeds='):
    a, b = args.pop(0)[8:].split('-')
    seeds = range(int(a), int(b) + 1)
for path in args:
    rows = {}
    text = open(path, encoding='utf-8').read()
    recs = [json.loads(text)] if text.startswith('{\n') else [json.loads(x) for x in text.splitlines() if x.strip()]
    for r in recs:
        if seeds is not None and r['seed'] not in seeds:
            continue
        c = r.get('career', r)
        for f in c['falls']:
            n = f['end']['number']
            d = rows.setdefault(n, {'et': [], 'pg': [], 'pgpk': [], 'cr': [], 'tm': [], 'str': [], 'w': [0, 0, 0], 'n': 0})
            d['n'] += 1
            d['et'].append(float(f['end']['earth_tech_made']))
            d['pg'].append(f['spent'].get('proving_grounds', {}).get('copies', 0))
            d['pgpk'].append(f['earth_tech'].get('proving_grounds_peak', 0) if isinstance(f['earth_tech'], dict) else 0)
            d['cr'].append(float(f['end']['credits_earned']))
            tm = [x['at']['day'] for x in f['end']['chronicle']['pins'] if x['kind'] == 'earth_tech' and x['id'] == 'total_mobilization']
            d['tm'].append(tm[0] / f['end']['days'] if tm else 1.2)
            d['str'].append(float(f['end']['fleet_strength']))
            d.setdefault('intel', []).append(f['end'].get('intel_rank'))
            bs = f['end']['battles']
            d.setdefault('ships', []).append(len(bs[0]['start']['ships']) if bs else None)
            d.setdefault('tech', []).append(float(bs[0]['levers']['ship_tech']) if bs else None)
            d.setdefault('yards', []).append(float(bs[0]['levers']['shipyard']) if bs else None)
            for b in f['end']['battles']:
                if b['outcome'] == 'won':
                    d['w'][b['wave'] - 1] += 1
    print(path)
    print(' tl  n    ET     PG  pgpk  credits   TM%   str  ships tech yards intel  w1 w2 w3')
    for n in sorted(rows):
        d = rows[n]
        f = lambda k, fmt: format(med(d[k]), fmt) if med(d[k]) is not None else '-'
        print(f" {n:2d} {d['n']:2d} {med(d['et']):7.0f} {med(d['pg']):4.0f} {med(d['pgpk']):4.0f} {med(d['cr']):8.0f} {med(d['tm'])*100:5.0f} {med(d['str']):5.0f} {f('ships','5.0f')} {f('tech','5.2f')} {f('yards','5.2f')} {f('intel','4.1f')}  {d['w'][0]:2d} {d['w'][1]:2d} {d['w'][2]:2d}")
