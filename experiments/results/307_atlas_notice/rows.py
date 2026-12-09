"""307: one CSV row per seed and timeline of a read's three arms: the player's fleet
(`player_made`), Earth's whole fleet, the outcome, and ATLAS's notice, actions and Insight.

usage: python rows.py IGN_TAG PAY_TAG INERT_TAG OUT.csv   (runs from out/307_atlas_notice/runs/)
"""
import csv, glob, json, re, sys

tags = dict(zip(['ign', 'pay', 'inert'], sys.argv[1:4]))


def load(tag):
    out = {}
    for f in glob.glob(f'out/307_atlas_notice/runs/{tag}_*.json'):
        seed = int(re.search(r'_(\d+)\.json$', f).group(1))
        out[seed] = {fl['end']['number']: fl for fl in json.load(open(f))['falls']}
    return out


data = {k: load(v) for k, v in tags.items()}
seeds = sorted(set.intersection(*[set(d) for d in data.values()]))
with open(sys.argv[4], 'w', newline='') as f:
    w = csv.writer(f)
    w.writerow(['seed', 'timeline'] + [f'{a}_{k}' for a in tags for k in
               ('player_made', 'whole', 'outcome', 'noticed', 'acted', 'paid', 'insight_gained')])
    for s in seeds:
        for n in sorted(data['inert'][s]):
            if any(n not in data[a][s] for a in tags):
                continue
            row = [s, n]
            for a in tags:
                fl = data[a][s][n]
                at = fl['atlas']
                row += [fl['fleet']['player_made'], fl['fleet']['strength'], fl['end']['outcome'],
                        at['noticed'], at['acted'], at['paid'], at['insight_gained']]
            w.writerow(row)
print('wrote', sys.argv[4])
