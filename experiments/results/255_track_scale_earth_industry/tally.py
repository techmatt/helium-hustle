"""Tallies a 255 read directory (248's tally.py at the 50,000 track end): per file and
timeline, Earth Tech points per passive track at the arrival, Earth Tech made, wave 1 and
the fleet, then wave-1 wins per read and timeline."""
import os
import re
import sys
from collections import defaultdict

END = 50000
d = sys.argv[1]
print('| read | seed | timeline | points a passive track | share | made (Active) | wave 1 | waves won | fleet |')
print('|---|---|---|---|---|---|---|---|---|')
wins = defaultdict(lambda: [0, 0])
fleets = defaultdict(list)
for f in sorted(os.listdir(d)):
    if not f.endswith('.txt'):
        continue
    cfg, seed = f[:-4].rsplit('_s', 1)
    tl = None
    rows = {}
    for line in open(os.path.join(d, f), encoding='utf-8'):
        m = re.match(r'timeline (\d+):', line)
        if m:
            tl = int(m.group(1))
            rows[tl] = {'won': 0}
        if tl is None:
            continue
        m = re.search(r'industry \d+/\d+ \((\d+) pts\)', line)
        if m:
            rows[tl]['pts'] = int(m.group(1))
        m = re.search(r'earth tech made (\d+)', line)
        if m:
            rows[tl]['made'] = int(m.group(1))
        for m in re.finditer(r'arrival wave (\d) \(\d+\): (\w+), (\d+) of (\d+)', line):
            if m.group(1) == '1':
                rows[tl]['w1'] = m.group(2)
                rows[tl]['fleet'] = m.group(4)
            if m.group(2) == 'won':
                rows[tl]['won'] += 1
    for t, r in rows.items():
        p = r.get('pts', 0)
        print(f"| {cfg} | {seed} | {t} | {p:,} | {p / END:.1%} | {r.get('made', 0):,} | {r.get('w1', '-')} | {r['won']} | {r.get('fleet', '-')} |")
        wins[(cfg, t)][1] += 1
        if r.get('w1') == 'won':
            wins[(cfg, t)][0] += 1
        if 'fleet' in r:
            fleets[(cfg, t)].append(int(r['fleet']))
print()
print('| read | timeline | wave 1 won | mean fleet |')
print('|---|---|---|---|')
for k in sorted(wins):
    fl = fleets[k]
    print(f"| {k[0]} | {k[1]} | {wins[k][0]} of {wins[k][1]} | {sum(fl) / max(1, len(fl)):.1f} |")
