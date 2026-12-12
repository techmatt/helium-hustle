"""340: one row per farmed `timelines --json` read (skilled, medium or casual), paired against a base.

    python summ.py BASE.jsonl [ARM.jsonl ...]

Per read: careers that fell the mothership (a timeline won) within its timelines, the first
fall's timeline (median and mean; a career with none counts as timeline 9), own ships a
timeline (the fleet's `own_ships` as it met wave 1), fleet strength at the arrival (mean over
timelines 2 on), launches and Earth Tech made a timeline, and the ship-funding read's credits
into ships, at the cap's days and left unbuilt at the fall (timelines 2 on). Each arm's paired
first fall against the base (same seeds): mean difference and its SE.
"""
import json
import math
import statistics as st
import sys


def load(path):
    out = {}
    for ln in open(path, encoding='utf-8'):
        r = json.loads(ln)
        out[r['seed']] = r['career']['falls']
    return out


def first_fall(falls):
    for t in falls:
        if t['end']['outcome'] != 'fell':
            return t['end']['number']
    return 9


def row(name, rs):
    ff = [first_fall(f) for f in rs.values()]
    own, strength, launches, et, ships, capped, left = [], [], [], [], [], [], []
    for falls in rs.values():
        for t in falls:
            e = t['end']
            own.append((t.get('fleet') or {}).get('own_ships') or 0)
            if e['number'] >= 2:
                strength.append(float(e['fleet_strength']))
                launches.append(float(e['launches']))
                et.append(float(e['earth_tech_made']))
                sf = t.get('ship_funding') or {}
                paid = sf.get('paid') or {}
                ships.append(float(paid.get('credits', 0)))
                capped.append(sf.get('capped_days', 0))
                left.append(sum(float(x) for x in (sf.get('left') or {}).values()))
    m = lambda xs: st.mean(xs) if xs else float('nan')
    print(f"{name}: fell {sum(1 for x in ff if x < 9)}/{len(ff)}, first fall median t{st.median(ff)} mean {m(ff):.2f}; "
          f"own {m(own):.2f}/timeline; strength {m(strength):.0f}; launches {m(launches):.0f}; ET {m(et):.0f}; "
          f"ship credits {m(ships):.0f} (capped {m(capped):.0f}d, left {m(left):.0f})")
    return {s: first_fall(f) for s, f in rs.items()}, {s: m([float(t['end']['fleet_strength']) for t in f if t['end']['number'] >= 2]) for s, f in rs.items()}


def paired(a, b, label):
    # (A career with no timeline past the first has no strength: left out.)
    seeds = sorted(s for s in set(a) & set(b) if not (math.isnan(a[s]) or math.isnan(b[s])))
    d = [b[s] - a[s] for s in seeds]
    if len(d) < 2:
        return ''
    return f"{label} {st.mean(d):+.2f} (SE {st.stdev(d) / math.sqrt(len(d)):.2f}, n {len(d)})"


def main():
    paths = sys.argv[1:]
    base_ff, base_str = row(paths[0].split('/')[-1], load(paths[0]))
    for p in paths[1:]:
        ff, strength = row(p.split('/')[-1], load(p))
        print('   paired vs base: ' + paired(base_ff, ff, 'first fall') + '; ' + paired(base_str, strength, 'strength'))


if __name__ == '__main__':
    main()
