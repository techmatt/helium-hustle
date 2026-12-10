"""Each arrival wave fought in a timelines jsonl: its summary ratio (fleet over wave strength,
as scouts.rs computes them) and outcome; per wave, a table of ratio bins and win rates, and
per timeline the mean ratio of each wave.

usage: python ratios.py CONFIG.json FILE.jsonl [--odds R90]
"""
import json, math, sys, collections

cfg = json.load(open(sys.argv[1]))
path = sys.argv[2]
r90 = float(sys.argv[sys.argv.index('--odds') + 1]) if '--odds' in sys.argv else None
scale = float(cfg['waves']['strength_scale'])


def ustr(row):
    fire = sum(float(a['strength']) for a in row['abilities'] if a['kind'] != 'repair')
    return math.sqrt(float(row['hull']) * fire) * scale * float(row.get('worth', '1'))


U = {r['id']: ustr(r) for r in cfg['ships'] + cfg['enemies']}
fights = []
for line in open(path):
    if not line.strip():
        continue
    c = json.loads(line)['career']
    for f in c['falls']:
        e = f['end']
        for b in e['battles']:
            s = b['start']
            cs = float(s['combat_strength'])
            H = {r['id']: float(r['hull']) for r in cfg['ships']}
            hull = s.get('hull') or []
            E = sum(U[k] * (min(1.0, float(hull[i]) / (H[k] * cs)) ** 0.5 if hull else 1.0) for i, k in enumerate(s['ships'])) * cs
            w = cfg['waves']['list'][s['wave'] - 1]
            units = [(u['unit'], u['count']) for u in w['units']] + [(u['unit'], u['count']) for u in s.get('extra', [])]
            W = sum(U[u] * n for u, n in units) * float(w['threat']) * float(s['swarm_strength'])
            fights.append((e['number'], s['wave'], E / W if W else 0, b['outcome'] == 'won' and not s.get('endless'), E, W))

print(f"{len(fights)} fights")
for wave in (1, 2, 3):
    fw = [x for x in fights if x[1] == wave]
    if not fw:
        continue
    bins = collections.defaultdict(lambda: [0, 0])
    for x in fw:
        k = round(x[2] * 10) / 10
        bins[k][0] += 1
        bins[k][1] += x[3]
    print(f"wave {wave}: " + "  ".join(f"{k:.1f}:{v[1]}/{v[0]}" for k, v in sorted(bins.items())))
by = collections.defaultdict(list)
for x in fights:
    by[(x[0], x[1])].append(x)
print("tl wave  n  ratio(mean)  E(mean)  W(mean)  won")
for k in sorted(by):
    v = by[k]
    print(f"{k[0]:2d} {k[1]:4d} {len(v):3d}  {sum(x[2] for x in v)/len(v):10.2f}  {sum(x[4] for x in v)/len(v):7.1f}  {sum(x[5] for x in v)/len(v):7.1f}  {sum(x[3] for x in v)}")
