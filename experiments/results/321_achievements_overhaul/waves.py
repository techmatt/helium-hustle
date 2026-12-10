"""321: the battle entries' reads, from farmed `hh-sim timelines --json` lines.

    python experiments/results/321_achievements_overhaul/waves.py FILE.jsonl [--upto T]

Per wave won (timelines 1..UPTO): each career's best share of ships kept, its best strength
ratio (the summary's), and the share of careers that won that wave at all; then each career's
cheapest wave-3 winning fleet is in `bests.py` (lean_fleet).
"""
import json
import sys


def quant(xs, q):
    xs = sorted(xs)
    if not xs:
        return float('nan')
    i = (len(xs) - 1) * q
    lo = int(i)
    hi = min(lo + 1, len(xs) - 1)
    return xs[lo] + (xs[hi] - xs[lo]) * (i - lo)


def row(name, xs, n):
    if not xs:
        print(f'{name:28} none of {n}')
        return
    qs = [min(xs), quant(xs, .25), quant(xs, .5), quant(xs, .75), quant(xs, .9), max(xs)]
    print(f'{name:28} {len(xs):2}/{n} ' + ' '.join(f'{q:8.3f}' for q in qs))


def main():
    args = sys.argv[1:]
    upto = int(args[args.index('--upto') + 1]) if '--upto' in args else 99
    careers = [json.loads(line)['career'] for line in open(args[0], encoding='utf-8') if line.strip()]
    n = len(careers)
    print(f'{n} careers, timelines 1..{upto}; columns: careers, min p25 p50 p75 p90 max')
    for wave in (1, 2, 3, None):
        kept, ratio = [], []
        for c in careers:
            k, r = [], []
            for i, f in enumerate(c['falls']):
                # `falls[i]` is timeline i + 1.
                if i + 1 > upto:
                    continue
                for b in f.get('battles') or []:
                    if b['outcome'] == 'won' and (wave is None or b['wave'] == wave) and b['ships_start']:
                        k.append(b['ships_left'] / b['ships_start'])
                        r.append(float(b['ratio']))
            if k:
                kept.append(max(k))
                ratio.append(max(r))
        w = f'wave {wave}' if wave else 'any wave'
        row(f'{w}: best kept', kept, n)
        row(f'{w}: best ratio', ratio, n)


if __name__ == '__main__':
    main()
