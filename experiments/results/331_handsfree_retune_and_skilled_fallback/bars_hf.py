"""331: the battle entries' bars read on `handsfree` farm records (330's battle_bars.py reads `timelines`).

    python experiments/results/331_handsfree_retune_and_skilled_fallback/bars_hf.py A.jsonl [--upto 6]

Per career over timelines 1..upto: Iron Wall's best share of ships kept winning wave 2 (`w2 won
... kept a/b`), the best ratio of a won wave (Overwhelming Force), and the cheapest fleet (`cost`,
ship points as it met wave 1) that won wave 3 (Lean Fleet). Prints the careers past the shipped
bars (`content/achievements.json`) and the quantiles 321's targets read (Iron Wall p75,
Overwhelming Force ~p75-p80, Lean Fleet's bar near p15 of the winners' cheapest fleets), then
how many careers' `achievements:` line holds each entry and the first-fall counts by timeline.
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ACH = {a['id']: a['condition'] for a in json.loads((ROOT / 'content' / 'achievements.json').read_text(encoding='utf-8'))
       if a['id'] in ('iron_wall', 'overwhelming_force', 'lean_fleet')}
IRON = float(ACH['iron_wall']['share_at_least'])
FORCE = float(ACH['overwhelming_force']['ratio_at_least'])
LEAN = float(ACH['lean_fleet']['cost_at_most'])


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
        kept, ratio, lean, earned, first = [], [], [], collections.Counter(), collections.Counter()
        for line in open(p, encoding='utf-8'):
            if not line.strip():
                continue
            text = json.loads(line)['text']
            k, best, cheap, fell = 0.0, 0.0, None, None
            for tl in text.splitlines():
                m = re.match(r't(\d+)\s', tl)
                if not m:
                    continue
                n = int(m.group(1))
                if fell is None and re.search(r'\bw3 won\b', tl):
                    fell = n
                if n > upto:
                    continue
                for w, r, a, b in re.findall(r'w(\d) won x([\d.]+) kept (\d+)/(\d+)', tl):
                    best = max(best, float(r))
                    if w == '2' and int(b):
                        k = max(k, int(a) / int(b))
                    if w == '3':
                        cost = float(re.search(r'cost (\d+)', tl).group(1))
                        cheap = cost if cheap is None else min(cheap, cost)
            kept.append(k)
            ratio.append(best)
            if cheap is not None:
                lean.append(cheap)
            first[fell or 9] += 1
            got = re.search(r'achievements: (.*)', text)
            for a in re.findall(r'(\w+) t(\d+) r\d+ d\d+', got.group(1) if got else ''):
                if int(a[1]) <= upto:
                    earned[a[0]] += 1
        n = len(kept)
        print(p.replace('\\', '/').split('/')[-1], f'({n} careers, t1-{upto})')
        print(f'  Iron Wall >= {IRON:.0%}: {sum(1 for x in kept if x >= IRON)}; kept p50 {q(kept, .5):.3f} p75 {q(kept, .75):.3f}'
              f' p90 {q(kept, .9):.3f}')
        print(f'  Overwhelming >= {FORCE}: {sum(1 for x in ratio if x >= FORCE)}; best ratio p50 {q(ratio, .5):.2f}'
              f' p75 {q(ratio, .75):.2f} p80 {q(ratio, .8):.2f} p90 {q(ratio, .9):.2f}')
        print(f'  Lean <= {LEAN:,.0f}: {sum(1 for x in lean if x <= LEAN)} of {len(lean)} wave-3 winners;'
              f' cheapest p15 {q(lean, .15):,.0f} p25 {q(lean, .25):,.0f} p50 {q(lean, .5):,.0f} min {min(lean) if lean else 0:,.0f}')
        print('  earned: ' + ', '.join(f'{k} {earned[k]}' for k in ('iron_wall', 'overwhelming_force', 'lean_fleet')))
        print('  first fall: ' + ' '.join(f't{k}:{first[k]}' for k in sorted(first)) + ' (t9: never)')


if __name__ == '__main__':
    main()
