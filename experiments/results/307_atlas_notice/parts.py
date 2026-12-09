"""What moved: per arm, over timelines >= the first notice (per seed), the means of ships
built, launches, ship tech, the yards' multiplier (points/points_base), units, credits.
usage: python parts.py TAG_A TAG_B ... (first one with ATLAS noticing sets the start)"""
import glob, json, re, sys
tags = sys.argv[1:]


def load(tag):
    out = {}
    for f in glob.glob(f'out/307_atlas_notice/runs/{tag}_*.json'):
        seed = int(re.search(r'_(\d+)\.json$', f).group(1))
        out[seed] = {fl['end']['number']: fl for fl in json.load(open(f))['falls']}
    return out


data = [load(t) for t in tags]
seeds = sorted(set.intersection(*[set(d) for d in data]))
t0 = {}
for s in seeds:
    for d in data:
        for n, fl in sorted(d[s].items()):
            if fl['atlas']['noticed'] is not None:
                t0[s] = min(t0.get(s, 99), n)
                break
for tag, d in zip(tags, data):
    acc = {}
    for s in seeds:
        if s not in t0:
            continue
        for n, fl in d[s].items():
            if n < t0[s]:
                continue
            fr = fl['fleet']
            vals = dict(ships=fl['ships_built'], launches=dict(fl['launches']).get('end', 0),
                        tech=float(fr['ship_tech']), mult=float(fr['points']) / max(1e-9, float(fr['points_base'])),
                        u_player=float(fr['units_player']), u_yard=float(fr['units_yard']),
                        credits=float(fl['end']['credits_earned']), player=float(fr['player_made']),
                        et_made=float(fl['earth_tech']['made']), runs=fl['runs'])
            for k, v in vals.items():
                acc.setdefault(k, []).append(v)
    print(tag, ' '.join(f"{k} {sum(v)/len(v):.2f}" for k, v in acc.items()), f"(n {len(acc['ships'])})")
