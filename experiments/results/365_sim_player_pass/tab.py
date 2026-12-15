"""365: one markdown row per farmed `timelines --json` read, paired against the first.

    python tab.py BASE.jsonl [ARM.jsonl ...]

Per read, timelines 2-8 of each career: timelines won (the mothership felled: outcome `won`),
arrival waves won (summed), fleet strength as it met wave 1, Earth's ships and the player's own,
launches, Earth Tech made and credits into ships a timeline (means), and the mean Act 2 run
length in days (a timeline's runs but its last, cut short by the arrival). Each arm's paired
difference from the base on strength and waves won a career (mean, SE). Standard library only.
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


def per_seed(falls):
    ts = [t for t in falls if t['end']['number'] >= 2]
    if not ts:
        return None
    m = lambda f: st.mean(f(t) for t in ts)
    runs = [x['days'] for t in ts for x in t['end']['chronicle']['runs'][:-1]]
    return {
        'won': sum(1 for t in ts if t['end']['outcome'] == 'won'),
        'waves': sum(sum(1 for b in t['end']['battles'] if b['outcome'] == 'won') for t in ts),
        'strength': m(lambda t: float(t['end']['fleet_strength'])),
        'ships': m(lambda t: (t.get('fleet') or {}).get('ships') or 0),
        'own': m(lambda t: (t.get('fleet') or {}).get('own_ships') or 0),
        'launches': m(lambda t: float(t['end']['launches'])),
        'et': m(lambda t: float(t['end']['earth_tech_made'])),
        'ship_cr': m(lambda t: float(((t.get('ship_funding') or {}).get('paid') or {}).get('credits', 0))),
        'run_days': st.mean(runs) if runs else float('nan'),
    }


def paired(base, arm, key):
    seeds = sorted(s for s in set(base) & set(arm) if base[s] and arm[s])
    d = [arm[s][key] - base[s][key] for s in seeds]
    if len(d) < 2:
        return ''
    return f"{st.mean(d):+.1f} ({st.stdev(d) / math.sqrt(len(d)):.1f})"


def main():
    paths = sys.argv[1:]
    reads = [(p.replace('\\', '/').split('/')[-1].removesuffix('.jsonl'), {s: per_seed(f) for s, f in load(p).items()}) for p in paths]
    print('| read | careers | timelines won | waves won | strength | paired | waves paired | ships (own) | launches | Earth Tech | ship credits | run days |')
    print('|---|---|---|---|---|---|---|---|---|---|---|---|')
    base = reads[0][1]
    for name, r in reads:
        rs = [x for x in r.values() if x]
        m = lambda k: st.mean(x[k] for x in rs)
        print(f"| {name} | {len(rs)} | {sum(x['won'] for x in rs)} | {sum(x['waves'] for x in rs)} | {m('strength'):.1f} | "
              f"{paired(base, r, 'strength') if r is not base else '-'} | {paired(base, r, 'waves') if r is not base else '-'} | "
              f"{m('ships'):.1f} ({m('own'):.2f}) | {m('launches'):.0f} | {m('et') / 1000:.0f}k | {m('ship_cr') / 1000:.0f}k | {m('run_days'):.0f} |")


if __name__ == '__main__':
    main()
