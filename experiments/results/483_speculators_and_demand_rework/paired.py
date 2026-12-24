"""The generalist before and after 483, paired by seed, from farmed `timelines --json` reads.

usage: python paired.py OLD.jsonl NEW.jsonl

Per arm, over the timelines both arms played: launch credits, all credits, the share speculators
took (their take over what the launches would have paid), engines at most, Promotes run, the
player's own ships, and wins (a timeline whose outcome is `won`); then the paired difference of
each seed's launch credits a timeline, with its SE.
"""
import json
import math
import statistics as st
import sys


def load(path):
    out = {}
    for line in open(path):
        if line.strip():
            r = json.loads(line)
            out[r['seed']] = {x['end']['number']: x for x in r['career']['falls']}
    return out


old, new = (load(p) for p in sys.argv[1:3])
seeds = sorted(set(old) & set(new))
both = {s: sorted(set(old[s]) & set(new[s])) for s in seeds}


def rows(arm):
    return [(s, n, arm[s][n]) for s in seeds for n in both[s]]


print(f"{len(seeds)} seeds, {sum(len(v) for v in both.values())} timelines in both arms")
print(f"{'arm':4} {'launch/tl':>10} {'credits/tl':>10} {'share':>6} {'taken':>6} {'engines':>8} {'promotes':>9} {'own ships':>10} {'wins':>5}")
for name, arm in (('old', old), ('new', new)):
    r = [x for _, _, x in rows(arm)]
    n = len(r)
    launch = sum(float(x['market']['launch_credits']) for x in r)
    credits = sum(float(x['market']['credits']) for x in r)
    take = sum(float(x['market']['take']) for x in r)
    eng = sum(x['market']['engines_peak'] for x in r) / n
    pro = sum(x['market']['promotes'] for x in r) / n
    own = sum(float((x.get('fleet') or {}).get('own_ships') or 0) for x in r) / n
    wins = sum(x['end']['outcome'] == 'won' for x in r)
    print(f"{name:4} {launch / n:10,.0f} {credits / n:10,.0f} {launch / credits:6.0%} {take / (launch + take):6.1%} {eng:8.1f} {pro:9.0f} {own:10.1f} {wins:5}")

for key in ('launch_credits', 'credits'):
    ratio = []
    for s in seeds:
        a, b = (sum(float(arm[s][n]['market'][key]) for n in both[s]) for arm in (old, new))
        ratio.append(math.log(b / a))
    m, se = st.mean(ratio), st.stdev(ratio) / math.sqrt(len(ratio))
    print(f"{key}: new / old, paired by seed: x{math.exp(m):.3f} (SE {se:.1%})")
