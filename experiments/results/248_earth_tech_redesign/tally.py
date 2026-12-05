"""Tallies a `hh-sim timelines` read directory: per file and timeline, Earth Tech points per
passive track at the arrival (share of the 84,000 track end), Earth Tech made, wave 1."""
import os, re, sys
END = 84000
d = sys.argv[1]
print('| read | seed | timeline | points a passive track | share | made (Active) | wave 1 | fleet |')
print('|---|---|---|---|---|---|---|---|')
for f in sorted(os.listdir(d)):
    cfg, seed = f[:-4].rsplit('_s', 1)
    tl = None
    rows = {}
    for line in open(os.path.join(d, f), encoding='utf-8'):
        m = re.match(r'timeline (\d+):', line)
        if m:
            tl = int(m.group(1)); rows[tl] = {}
        if tl is None:
            continue
        m = re.search(r'industry \d+/\d+ \((\d+) pts\)', line)
        if m:
            rows[tl]['pts'] = int(m.group(1))
        m = re.search(r'earth tech made (\d+)', line)
        if m:
            rows[tl]['made'] = int(m.group(1))
        m = re.search(r'arrival wave 1 \(\d+\): (\w+), (\d+) of (\d+)', line)
        if m:
            rows[tl]['w1'] = m.group(1); rows[tl]['fleet'] = m.group(3)
    for t, r in rows.items():
        p = r.get('pts', 0)
        print(f"| {cfg} | {seed} | {t} | {p:,} | {p / END:.1%} | {r.get('made', 0):,} | {r.get('w1', '-')} | {r.get('fleet', '-')} |")
