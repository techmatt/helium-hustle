"""366: one markdown row per farmed read (`timelines --json` or `handsfree --json`), paired
against the first.

    python tab.py BASE.jsonl [ARM.jsonl ...]

Per read, timelines 2-8 of each career (timeline 1 is a certain loss): timelines won (the
mothership felled, outcome `won`), careers felling it at least once, arrival waves won
(summed), fleet strength as it met wave 1, ships and the player's own at the arrival,
launches, Earth Tech made and credits paid into ships a timeline (means). Each arm's paired
difference from the base, on the seeds both hold, in timelines won and fleet strength a
career (mean, SE). Standard library only; 365's `tab.py` with the hands-free shape and the
careers column.
"""
import json
import math
import statistics as st
import sys


def load(path):
    out = {}
    for ln in open(path, encoding='utf-8'):
        if not ln.strip():
            continue
        r = json.loads(ln)
        falls = r['career']['falls'] if 'career' in r else r.get('falls')
        out[r['seed']] = falls or []
    return out


def per_seed(falls):
    ts = [t for t in falls if t['end']['number'] >= 2]
    if not ts:
        return None
    m = lambda f: st.mean(f(t) for t in ts)
    won = sum(1 for t in ts if t['end']['outcome'] == 'won')
    first = next((t['end']['number'] for t in ts if t['end']['outcome'] == 'won'), None)
    return {
        'won': won,
        'felled': 1 if won else 0,
        'first': first,
        'waves': sum(sum(1 for b in t['end']['battles'] if b['outcome'] == 'won') for t in ts),
        'strength': m(lambda t: float((t.get('fleet') or {}).get('strength') or 0)),
        'ships': m(lambda t: (t.get('fleet') or {}).get('ships') or 0),
        'own': m(lambda t: (t.get('fleet') or {}).get('own_ships') or 0),
        'launches': m(lambda t: float(sum(n for _, n in t.get('launches', [])[-1:]) if t.get('launches') else 0)),
        'et': m(lambda t: float(t['end']['earth_tech_made'])),
        'ship_cr': m(lambda t: float(((t.get('ship_funding') or {}).get('paid') or {}).get('credits', 0))),
        'n': len(ts),
    }


def paired(base, arm, key):
    seeds = sorted(s for s in set(base) & set(arm) if base[s] and arm[s])
    d = [arm[s][key] - base[s][key] for s in seeds]
    if len(d) < 2:
        return ''
    return f"{st.mean(d):+.2f} ({st.stdev(d) / math.sqrt(len(d)):.2f})"


def main():
    paths = sys.argv[1:]
    reads = [(p.replace('\\', '/').split('/')[-1].removesuffix('.jsonl'),
              {s: per_seed(f) for s, f in load(p).items()}) for p in paths]
    print('| read | careers | timelines won | careers felling it | first fall (median) | waves won | strength '
          '| won paired | strength paired | ships (own) | launches | Earth Tech | ship credits |')
    print('|---|---|---|---|---|---|---|---|---|---|---|---|---|')
    base = reads[0][1]
    for name, r in reads:
        rs = [x for x in r.values() if x]
        m = lambda k: st.mean(x[k] for x in rs)
        firsts = sorted(x['first'] for x in rs if x['first'])
        med = f"t{st.median(firsts):g}" if firsts else '-'
        print(f"| {name} | {len(rs)} | {sum(x['won'] for x in rs)} of {sum(x['n'] for x in rs)} | "
              f"{sum(x['felled'] for x in rs)} | {med} | {sum(x['waves'] for x in rs)} | {m('strength'):.1f} | "
              f"{paired(base, r, 'won') if r is not base else '-'} | {paired(base, r, 'strength') if r is not base else '-'} | "
              f"{m('ships'):.1f} ({m('own'):.2f}) | {m('launches'):.0f} | {m('et') / 1000:.0f}k | {m('ship_cr') / 1000:.0f}k |")


if __name__ == '__main__':
    main()
