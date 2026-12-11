"""332: per timeline medians of the fleet's sources in `timelines --json` records: units_player,
units_yard, player_made, earth_own (the record's `fleet`), ships the player built.

    python experiments/results/332_skilled_earth_tech_and_set_rebase/fleetsrc.py [--seeds=A-B] A.jsonl ...
"""
import json
import statistics
import sys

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
            n = f['end']['number']
            d = rows.setdefault(n, {k: [] for k in ('up', 'uy', 'pm', 'eo', 'sb', 'la')})
            fl = f['fleet']
            d['up'].append(float(fl['units_player']))
            d['uy'].append(float(fl['units_yard']))
            d['pm'].append(float(fl['player_made']))
            d['eo'].append(float(fl['earth_own']))
            sb = f.get('ships_built')
            d['sb'].append(sum(sb.values()) if isinstance(sb, dict) else (sb if isinstance(sb, (int, float)) else 0))
            la = f['launches']
            d['la'].append(float(la[-1][1]) if isinstance(la, list) and la else 0.0)
    print(path)
    print(' tl units_player units_yard player_made earth_own ships_built launches')
    for n in sorted(rows):
        m = {k: statistics.median(v) for k, v in rows[n].items()}
        print(f" {n:2d} {m['up']:8.1f} {m['uy']:10.1f} {m['pm']:10.1f} {m['eo']:9.1f} {m['sb']:8.1f} {m['la']:8.1f}")
