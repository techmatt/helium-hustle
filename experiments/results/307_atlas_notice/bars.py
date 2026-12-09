"""307's bars: the player's fleet (player_made) per timeline, ignore / pay / inert, over
timelines from the first one he noticed the player in (per seed, the earliest across the
ATLAS arms), and the Insight paid.

usage: python bars.py IGN_TAG PAY_TAG INERT_TAG [--arms ign,pay,inert] [--md]
Each TAG is a runs file prefix: out/307_atlas_notice/runs/<TAG>_<seed>.json
"""
import glob, json, re, sys, statistics as st, math

md = '--md' in sys.argv
args = [a for a in sys.argv[1:] if not a.startswith('--')]
tags = dict(zip(['ign', 'pay', 'inert'], args[:3]))


def load(tag):
    out = {}
    for f in glob.glob(f'out/307_atlas_notice/runs/{tag}_*.json'):
        seed = int(re.search(r'_(\d+)\.json$', f).group(1))
        c = json.load(open(f))
        out[seed] = {fl['end']['number']: fl for fl in c['falls']}
    return out


data = {k: load(v) for k, v in tags.items()}
seeds = sorted(set.intersection(*[set(d) for d in data.values()]))
rows = []  # (seed, tl, ign, pay, inert, paid, gained_pay, outcome...)
by_tl = {}
first = {}
for s in seeds:
    t0 = None
    for arm in ('ign', 'pay'):
        for n, fl in sorted(data[arm][s].items()):
            if fl['atlas']['noticed'] is not None:
                t0 = n if t0 is None else min(t0, n)
                break
    first[s] = t0
    if t0 is None:
        continue
    # The first timeline any arm won (a win ends the timeline and the next ones play apart).
    won = [n for a in data for n, fl in data[a][s].items() if fl['end']['outcome'] == 'won']
    first_win = min(won) if won else 10**9
    for n in sorted(data['inert'][s]):
        if n < t0 or any(n not in data[a][s] for a in data):
            continue
        v = {a: float(data[a][s][n]['fleet']['player_made']) for a in data}
        whole = {a: float(data[a][s][n]['fleet']['strength']) for a in data}
        pa = data['pay'][s][n]['atlas']
        ia = data['ign'][s][n]['atlas']
        rows.append(dict(seed=s, tl=n, prewin=n <= first_win, **v, **{a + '_whole': whole[a] for a in whole},
                         paid=float(pa['paid']), asked=float(pa['asked']), gained=float(pa['insight_gained']),
                         ign_gained=float(ia['insight_gained']),
                         noticed_pay=pa['noticed'] is not None, noticed_ign=ia['noticed'] is not None,
                         acted_ign=ia['acted'], acted_pay=pa['acted'],
                         out={a: data[a][s][n]['end']['outcome'] for a in data}))
        by_tl.setdefault(n, []).append(rows[-1])


def mean(xs):
    return sum(xs) / len(xs) if xs else float('nan')


def se_ratio(a, b):
    # SE of mean(a)/mean(b) - 1 by the delta method over paired rows
    n = len(a)
    if n < 2:
        return float('nan')
    ma, mb = mean(a), mean(b)
    d = [x / mb - ma * y / mb ** 2 for x, y in zip(a, b)]
    return st.stdev(d) / math.sqrt(n)


print('first notice timeline by seed:', first)
print(f"{'tl':>3} {'n':>2} {'ignore':>8} {'pay':>8} {'inert':>8} {'ign%':>7} {'pay%':>7} {'paid':>7} {'gained':>8} notice(ign/pay) acted(ign/pay)")
for n in sorted(by_tl):
    r = by_tl[n]
    i, p, z = mean([x['ign'] for x in r]), mean([x['pay'] for x in r]), mean([x['inert'] for x in r])
    print(f"{n:>3} {len(r):>2} {i:8.1f} {p:8.1f} {z:8.1f} {100*(i/z-1):7.1f} {100*(p/z-1):7.1f} "
          f"{mean([x['paid'] for x in r]):7.0f} {mean([x['gained'] for x in r]):8.0f} "
          f"{sum(x['noticed_ign'] for x in r)}/{sum(x['noticed_pay'] for x in r)} "
          f"{mean([x['acted_ign'] for x in r]):.1f}/{mean([x['acted_pay'] for x in r]):.1f}")
I = [x['ign'] for x in rows]; P = [x['pay'] for x in rows]; Z = [x['inert'] for x in rows]
print(f"all {len(rows)} timelines: ignore {mean(I):.1f}, pay {mean(P):.1f}, inert {mean(Z):.1f}")
print(f"  ignore vs inert {100*(mean(I)/mean(Z)-1):+.1f}% (SE {100*se_ratio(I, Z):.1f})")
print(f"  pay vs inert    {100*(mean(P)/mean(Z)-1):+.1f}% (SE {100*se_ratio(P, Z):.1f})")
print(f"  pay vs ignore   {100*(mean(P)/mean(I)-1):+.1f}% (SE {100*se_ratio(P, I):.1f})")
paid = mean([x['paid'] for x in rows]); gained = mean([x['gained'] for x in rows])
print(f"  Insight paid a timeline {paid:.0f} of {gained:.0f} gained ({100*paid/max(gained,1e-9):.1f}%)")
W = lambda a: [x[a + '_whole'] for x in rows]
print(f"  Earth's whole fleet: ignore {100*(mean(W('ign'))/mean(W('inert'))-1):+.1f}%, pay {100*(mean(W('pay'))/mean(W('inert'))-1):+.1f}%")
wins = {a: sum(1 for x in rows if x['out'][a] == 'won') for a in ('ign', 'pay', 'inert')}
print('  timelines won:', wins)
pre = [x for x in rows if x['prewin']]
I = [x['ign'] for x in pre]; P = [x['pay'] for x in pre]; Z = [x['inert'] for x in pre]
print(f"up to each seed's first win in any arm ({len(pre)} timelines):")
print(f"  ignore vs inert {100*(mean(I)/mean(Z)-1):+.1f}% (SE {100*se_ratio(I, Z):.1f})")
print(f"  pay vs inert    {100*(mean(P)/mean(Z)-1):+.1f}% (SE {100*se_ratio(P, Z):.1f})")
print(f"  pay vs ignore   {100*(mean(P)/mean(I)-1):+.1f}% (SE {100*se_ratio(P, I):.1f})")
paid = mean([x['paid'] for x in pre]); gained = mean([x['gained'] for x in pre])
print(f"  Insight paid a timeline {paid:.0f} of {gained:.0f} gained ({100*paid/max(gained,1e-9):.1f}%)")
