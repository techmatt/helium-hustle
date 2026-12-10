"""Progression summary of an hh-sim timelines jsonl: per timeline, waves won, fleet size/strength.

usage: python prog.py FILE [FILE...]
"""
import json, sys, collections

for path in sys.argv[1:]:
    rows = [json.loads(l) for l in open(path) if l.strip()]
    print(f"== {path}: {len(rows)} careers, agent {rows[0]['career']['agent'] if rows else '?'}")
    first_w1 = []
    first_w3 = []
    per_tl = collections.defaultdict(list)
    for r in rows:
        c = r['career']
        fw1 = fw3 = None
        for f in c['falls']:
            e = f['end']
            n = e['number']
            won = [b['wave'] for b in e['battles'] if b['outcome'] == 'won']
            best = max(won) if won else 0
            per_tl[n].append((best, len(e['fleet']), float(e['fleet_strength']), e['intel_rank'], e['outcome']))
            if best >= 1 and fw1 is None:
                fw1 = n
            if e['outcome'] == 'won' and fw3 is None:
                fw3 = n
        first_w1.append(fw1)
        first_w3.append(fw3)
    print("first wave-1 win timeline:", first_w1)
    print("first mothership timeline:", first_w3)
    print("tl  n  w1won w2won w3won  ships(mean)  strength(mean)  intel(mean)")
    for n in sorted(per_tl):
        v = per_tl[n]
        k = len(v)
        w = [sum(1 for x in v if x[0] >= i) for i in (1, 2, 3)]
        print(f"{n:2d} {k:2d}  {w[0]:4d} {w[1]:5d} {w[2]:5d}  {sum(x[1] for x in v)/k:10.1f}  {sum(x[2] for x in v)/k:13.1f}  {sum(x[3] for x in v)/k:8.2f}")
