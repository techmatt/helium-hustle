"""366 part 2: the boredom tools from late, successful checkpoints, one table.

    python tools_tab.py DIR

DIR holds `<seed>_<ideology>_<arm>.json`, each one timeline played with `hh-sim timelines
--from <checkpoint> --timelines 1 --json` (pretty JSON). Per ideology and arm, over the
checkpoints: timelines won (the mothership felled), arrival waves won, fleet strength at the
arrival, Earth Tech made, credits earned, runs and their mean length (the last run, cut short
by the arrival, left out), the tool's buildings bought (Domes, Meditation Gardens) a timeline,
and each figure's paired difference from the same checkpoint's `base` arm. Standard library.
"""
import glob
import json
import os
import statistics as st
import sys


def read(path):
    c = json.load(open(path))
    t = c['falls'][-1]
    e = t['end']
    spent = t.get('spent', {})
    runs = [r['days'] for r in e['chronicle']['runs'][:-1]] if e.get('chronicle') else []
    return {
        'won': 1 if e['outcome'] == 'won' else 0,
        'waves': sum(1 for b in e['battles'] if b['outcome'] == 'won'),
        'strength': float((t.get('fleet') or {}).get('fleet_strength') or e.get('fleet_strength') or 0),
        'et': float(e['earth_tech_made']) / 1000,
        'credits': float(e['credits_earned']) / 1000,
        'runs': t['runs'],
        'run_days': st.mean(runs) if runs else float('nan'),
        'domes': spent.get('recreation_dome', {}).get('copies', 0),
        'gardens': spent.get('meditation_garden', {}).get('copies', 0),
    }


KEYS = ['won', 'waves', 'strength', 'et', 'credits', 'runs', 'run_days', 'domes', 'gardens']


def main():
    d = sys.argv[1]
    rows = {}
    for f in glob.glob(os.path.join(d, '*.json')):
        seed, ideo, arm = os.path.basename(f)[:-5].split('_', 2)
        rows[(ideo, arm, seed)] = read(f)
    print('| ideology | arm | n | won | waves won | strength | Earth Tech (k) | credits (k) | runs | run days | Domes | Gardens | waves vs base | ET vs base | run days vs base |')
    print('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
    for ideo in sorted({k[0] for k in rows}):
        for arm in ['base'] + sorted({k[1] for k in rows} - {'base'}):
            rs = [(s, r) for (i, a, s), r in rows.items() if i == ideo and a == arm]
            if not rs:
                continue
            m = lambda k: st.mean(r[k] for _, r in rs)
            def vs(k):
                d = [r[k] - rows[(ideo, 'base', s)][k] for s, r in rs if (ideo, 'base', s) in rows]
                return f"{st.mean(d):+.1f}" if d and arm != 'base' else '-'
            print(f"| {ideo} | {arm} | {len(rs)} | {sum(r['won'] for _, r in rs)} | {m('waves'):.1f} | {m('strength'):.0f} | "
                  f"{m('et'):.0f} | {m('credits'):.0f} | {m('runs'):.1f} | {m('run_days'):.0f} | {m('domes'):.0f} | {m('gardens'):.0f} | "
                  f"{vs('waves')} | {vs('et')} | {vs('run_days')} |")


if __name__ == '__main__':
    main()
