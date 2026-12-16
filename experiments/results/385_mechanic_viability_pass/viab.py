"""385: the viability table, one line an arm, against a base arm paired on seed.

    python viab.py BASE.jsonl ARM.jsonl [ARM2.jsonl ...] [--from 2]

Per arm (timelines `--from` on, default 2): careers, timelines won, the ratio to the base's
(viable at >= 0.5), the paired difference a career and its SE, and what the arm used of
the mechanics 385 tests, a timeline: rank-5 projects completed (the fall's `done`), Fuel
Cells and other lean buildings bought (`spent`), and Ships-group classes built
(`ship_funding.built`), each named only when nonzero. Standard library.
"""
import json
import math
import os
import sys
from collections import Counter

RANK5 = ['power_exchange', 'ai_consciousness', 'research_archive']


def load(path):
    out = {}
    with open(path) as f:
        for line in f:
            if line.strip():
                r = json.loads(line)
                out[r['seed']] = r['career']
    return out


def tls(career, first):
    return career['falls'][first - 1:]


def main():
    args = sys.argv[1:]
    first = 2
    if '--from' in args:
        i = args.index('--from')
        first = int(args[i + 1])
        del args[i:i + 2]
    base = load(args[0])
    bwon = {s: sum(f['end']['outcome'] == 'won' for f in tls(c, first)) for s, c in base.items()}
    btot = sum(bwon.values())
    print('| arm | careers | timelines won | vs base | diff a career (SE) | used a timeline |')
    print('|---|---|---|---|---|---|')
    for path in args:
        arm = load(path)
        won = {s: sum(f['end']['outcome'] == 'won' for f in tls(c, first)) for s, c in arm.items()}
        common = sorted(set(won) & set(bwon))
        if len(common) != len(won) or len(common) != len(bwon):
            print(f'| {os.path.basename(path)} | seeds differ from the base: {len(won)} vs {len(bwon)}, {len(common)} shared |')
        # Every column reads the seeds both arms played.
        arm = {s: arm[s] for s in common}
        won = {s: won[s] for s in common}
        n_tl = sum(len(tls(c, first)) for c in arm.values())
        tot = sum(won.values())
        d = [won[s] - bwon[s] for s in common]
        m = sum(d) / max(len(d), 1)
        se = math.sqrt(sum((x - m) ** 2 for x in d) / max(len(d) - 1, 1) / max(len(d), 1)) if len(d) > 1 else 0
        bt = sum(bwon[s] for s in common)
        use = Counter()
        for c in arm.values():
            for f in tls(c, first):
                for name, _ in f.get('done', []):
                    if name.startswith('project:') and name[8:] in RANK5:
                        use[name[8:]] += 1
                for b, x in f.get('spent', {}).items():
                    use['b:' + b] += x.get('copies', 0)
                for p, x in f.get('ship_funding', {}).get('built', {}).items():
                    use[p] += x
        keep = [k for k in use if k in RANK5 or k.startswith('ship_') or k in (
            'b:fuel_cell', 'b:arbitrage_engine', 'b:electrolysis', 'b:mass_driver',
            'b:regolith_electrolysis', 'b:meditation_garden', 'b:microwave_receiver')]
        used = ', '.join(f'{k.removeprefix("b:")} {use[k] / max(n_tl, 1):.2f}' for k in sorted(keep)) or '-'
        ratio = tot / bt if bt else float('nan')
        print(f'| {os.path.basename(path)[:-6]} | {len(arm)} | {tot} of {n_tl} | {ratio:.2f} | {m:+.2f} ({se:.2f}) | {used} |')


if __name__ == '__main__':
    main()
