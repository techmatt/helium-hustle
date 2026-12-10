"""Every arrival wave fought in timelines jsonl files, as `hh-sim odds read` starts (what
`odds collect` keeps), timeline 1's endless wave and timelines after a career's first win left
out.

usage: python to_starts.py OUT.json FILE.jsonl [FILE.jsonl ...]
"""
import json, sys

out = []
for path in sys.argv[2:]:
    for line in open(path):
        if not line.strip():
            continue
        c = json.loads(line)['career']
        for f in c['falls']:
            e = f['end']
            for b in e['battles']:
                if b['start'].get('endless'):
                    continue
                out.append({'seed': c['seed'], 'timeline': e['number'], 'fight': b})
            if e['outcome'] == 'won':
                break
json.dump(out, open(sys.argv[1], 'w'))
print(len(out))
