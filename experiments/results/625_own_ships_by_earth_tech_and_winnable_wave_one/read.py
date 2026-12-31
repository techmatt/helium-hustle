"""625's snapshot, from `farm-seeds ... timelines --timelines 2 --player TIER --ideology nationalist --json` records:

    python experiments/results/625_own_ships_by_earth_tech_and_winnable_wave_one/read.py TIER=FILE.jsonl ...

Per tier and timeline: the fleet's strength in its three parts and against wave 1, the waves won, and the year the
first ship class opened (the chronicle's first `earth_tech` pin that opens a class).
"""
import json
import os
import statistics as st
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..')
ROWS = json.load(open(os.path.join(ROOT, 'content', 'earth_tech.json'), encoding='utf-8'))
ROWS = ROWS if isinstance(ROWS, list) else ROWS['upgrades']
SHIPS = {r['id']: e['ship'] for r in ROWS for e in r['effects'] if e['type'] == 'ship'}


def careers(path):
    for line in open(path, encoding='utf-8'):
        if line.strip():
            yield json.loads(line)['career']


for arg in sys.argv[1:]:
    tier, path = arg.split('=', 1)
    cs = list(careers(path))
    for t in (0, 1):
        falls = [c['falls'][t] for c in cs if len(c['falls']) > t]
        f = lambda k: [float(x['fleet'][k]) for x in falls]
        strength = sorted(f('strength'))
        met = [float(x['battles'][0]['ratio']) for x in falls]
        won = [sum(1 for b in x['end']['battles'] if b['outcome'] == 'won') for x in falls]
        opened, first = [], {}
        for x in falls:
            pins = [p for p in x['end']['chronicle']['pins'] if p['kind'] == 'earth_tech' and p['id'] in SHIPS and not p['at'].get('act1')]
            if pins:
                p = min(pins, key=lambda p: p['at']['day'])
                opened.append(x['start_year'] + p['at']['day'] / x['days_per_year'])
                first[SHIPS[p['id']]] = first.get(SHIPS[p['id']], 0) + 1
        se = st.stdev(strength) / len(strength) ** 0.5
        waves = {k: won.count(k) for k in sorted(set(won))}
        print(f"{tier} T{t + 1} n={len(falls)}: strength {st.mean(strength):.1f} (SE {se:.1f}, {strength[0]:.0f}-{strength[-1]:.0f})"
              f" = own {st.mean(f('own_strength')):.1f} + yards {st.mean(f('yards_strength')):.1f} + added {st.mean(f('added_strength')):.1f};"
              f" own ships {st.mean(f('own_ships')):.1f}, careers with one {sum(1 for v in f('own_ships') if v > 0)};"
              f" against wave 1 mean {st.mean(met):.2f}, best {max(met):.2f}; careers by waves won {waves}")
        if opened:
            print(f"    first class opened: {len(opened)} of {len(falls)} careers, median {st.median(opened):.1f}, {min(opened):.1f}-{max(opened):.1f}; {first}")
