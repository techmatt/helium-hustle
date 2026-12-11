"""330: the battle entries' bars against a `timelines --json` read (321's targets, as 327 re-set them).

    python experiments/results/330_skilled_learns_from_handsfree/battle_bars.py A.jsonl [--upto 6]

Per career over timelines 1..upto: Iron Wall's best share of ships kept winning wave 2, the best
ratio of a won wave (Overwhelming Force), and the cheapest fleet (ship points as it met wave 1,
`configs/battle.json` costs) that won wave 3 (Lean Fleet). Prints the careers past the shipped
bars (95%, 2.45, 220,000) and the quantiles 321's targets read (Iron Wall p75 by t6, Overwhelming
Force ~p75-p80, Lean Fleet's bar near p15 of the winners' cheapest fleets).
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CFG = json.loads((ROOT / 'configs' / 'battle.json').read_text(encoding='utf-8'))
COST = {s['id']: float(s['cost']) for s in CFG['ships']}


def q(xs, p):
    xs = sorted(xs)
    if not xs:
        return float('nan')
    return xs[min(len(xs) - 1, int(p * (len(xs) - 1) + 0.5))]


def main():
    args = sys.argv[1:]
    upto = 6
    if '--upto' in args:
        i = args.index('--upto')
        upto = int(args[i + 1])
        del args[i:i + 2]
    for p in args:
        kept, ratio, lean = [], [], []
        for line in open(p, encoding='utf-8'):
            if not line.strip():
                continue
            r = json.loads(line)
            k, best, cheap = 0.0, 0.0, None
            for f in r['career']['falls']:
                if f['end']['number'] > upto:
                    continue
                for b in f.get('battles') or []:
                    if b['outcome'] != 'won':
                        continue
                    best = max(best, float(b['ratio']))
                    if b['wave'] == 2 and b['ships_start']:
                        k = max(k, b['ships_left'] / b['ships_start'])
                    if b['wave'] == 3:
                        cost = sum(COST.get(s, 0) for s in f['end']['fleet'] or [])
                        cheap = cost if cheap is None else min(cheap, cost)
            kept.append(k)
            ratio.append(best)
            if cheap is not None:
                lean.append(cheap)
        n = len(kept)
        print(p.replace('\\', '/').split('/')[-1], f'({n} careers, t1-{upto})')
        print(f'  Iron Wall >= 95%: {sum(1 for x in kept if x >= 0.95)}; kept p75 {q(kept, .75):.3f} p90 {q(kept, .9):.3f}')
        print(f'  Overwhelming >= 2.45: {sum(1 for x in ratio if x >= 2.45)}; best ratio p75 {q(ratio, .75):.2f}'
              f' p80 {q(ratio, .8):.2f} p90 {q(ratio, .9):.2f}')
        print(f'  Lean <= 220,000: {sum(1 for x in lean if x <= 220000)} of {len(lean)} wave-3 winners;'
              f' cheapest p15 {q(lean, .15):,.0f} p25 {q(lean, .25):,.0f} min {min(lean) if lean else 0:,.0f}')


if __name__ == '__main__':
    main()
