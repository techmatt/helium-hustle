"""321: each entry's best per career, from farmed `hh-sim timelines --json` lines.

    python experiments/results/321_achievements_overhaul/bests.py FILE.jsonl [--upto T] [--from T]

Per entry (and its `(fixed)`, `(pay)`, `(open)` side reads): over each career, the best
standing in timelines FROM..UPTO (default 1..all: Act 2 on; t0 is Act 1), then the careers'
quantiles (min, p25, median, p75, p90, max). `arbitrageur` reads 1 - share (the sim's
reader writes it so: higher is better). Also each entry's earned count (the
career's own `achievements` list, Act 2 on).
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


def main():
    args = sys.argv[1:]
    path = args[0]
    upto = int(args[args.index('--upto') + 1]) if '--upto' in args else 99
    first = int(args[args.index('--from') + 1]) if '--from' in args else 1
    careers = [json.loads(line)['career'] for line in open(path, encoding='utf-8') if line.strip()]
    per = {}
    earned = {}
    for c in careers:
        best = {}
        for k, t, v in c['bests']:
            if first <= t <= upto:
                best[k] = max(best.get(k, float('-inf')), float(v))
        for k, v in best.items():
            per.setdefault(k, []).append(v)
        for e in c['achievements']:
            if first <= e['timeline'] <= upto:
                earned[e['id']] = earned.get(e['id'], 0) + 1
    n = len(careers)
    print(f'{n} careers, timelines {first}..{upto}')
    print(f"{'entry':32} {'n':>3} {'min':>11} {'p25':>11} {'p50':>11} {'p75':>11} {'p90':>11} {'max':>11} earned")
    for k in sorted(per):
        xs = per[k]
        qs = [min(xs), quant(xs, .25), quant(xs, .5), quant(xs, .75), quant(xs, .9), max(xs)]
        print(f'{k:32} {len(xs):3} ' + ' '.join(f'{q:11.3f}' for q in qs) + f" {earned.get(k, '')}")


if __name__ == '__main__':
    main()
