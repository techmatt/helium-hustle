"""Every arrival wave fought in a farm's `timelines --json` records (a line a seed), as `hh-sim odds read` starts (what
`odds collect` keeps), timeline 1's endless wave and timelines after a career's first win left
out. 319's to_starts.py (experiments/results/319_battle_overhaul/), unchanged but for reading
and writing UTF-8.

usage: python scripts/shipcal/to_starts.py OUT.json FILE.jsonl [FILE.jsonl ...]
"""
import json, sys

if len(sys.argv) < 3 or sys.argv[1] in ('-h', '--help'):
    print(__doc__)
    sys.exit(0 if len(sys.argv) > 1 else 1)

out = []
for path in sys.argv[2:]:
    for line in open(path, encoding='utf-8'):
        if not line.strip():
            continue
        r = json.loads(line)
        c = r.get('career') or r
        for f in c['falls']:
            e = f['end']
            for b in e['battles']:
                if b['start'].get('endless'):
                    continue
                out.append({'seed': c['seed'], 'timeline': e['number'], 'fight': b})
            if e['outcome'] == 'won':
                break
json.dump(out, open(sys.argv[1], 'w', encoding='utf-8'))
print(len(out))
