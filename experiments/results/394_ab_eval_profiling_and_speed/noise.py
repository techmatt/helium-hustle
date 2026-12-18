"""394: what a whole-career A/B read (today's method) resolves, from its two farm files.

    python noise.py BASE.jsonl ARM.jsonl [BUILDING]

Each file is a `timelines --timelines N --json` farm on the same seeds. Prints, per measure
and per span of timelines (all of them, and each pair K..K+1), the paired difference ARM -
BASE, its standard error and t, the seeds whose careers differ at all, the first timeline
each seed's play forks at, and the seeds needed for 2.5 standard errors to reach a given
difference. With BUILDING, the copies of it bought per timeline (when the number can matter).
"""
import json
import math
import sys


def load(path):
    out = {}
    with open(path, encoding='utf-8') as f:
        for line in f:
            if line.strip():
                r = json.loads(line)
                out[r['seed']] = r['career']
    return out


def num(x):
    return float(x) if x is not None else 0.0


MEASURES = {
    'won': lambda f: 1.0 if f['end']['outcome'] == 'won' else 0.0,
    'ratio': lambda f: num(f['battles'][0]['ratio']) if f['battles'] else 0.0,
    'fleet': lambda f: num(f['end']['fleet_strength']),
    'player_fleet': lambda f: num(f['fleet']['player_made']),
    'credits': lambda f: num(f['end']['credits_earned']),
}


def paired(d):
    n = len(d)
    mean = sum(d) / n
    var = sum((x - mean) ** 2 for x in d) / (n - 1) if n > 1 else 0.0
    se = math.sqrt(var / n)
    return mean, se, (mean / se if se > 0 else 0.0), math.sqrt(var)


def main():
    base, arm = load(sys.argv[1]), load(sys.argv[2])
    building = sys.argv[3] if len(sys.argv) > 3 else None
    seeds = sorted(set(base) & set(arm))
    n_tl = min(len(base[s]['falls']) for s in seeds)
    print(f'{len(seeds)} paired seeds, {n_tl} timelines each')
    # Where each seed's play forks: the first timeline whose record differs.
    forks = []
    for s in seeds:
        k = next((i + 1 for i in range(n_tl)
                  if json.dumps(base[s]['falls'][i], sort_keys=True) != json.dumps(arm[s]['falls'][i], sort_keys=True)),
                 None)
        forks.append(k)
    same = sum(1 for k in forks if k is None)
    by = {k: forks.count(k) for k in sorted(set(f for f in forks if f))}
    print(f'careers identical in both arms: {same} of {len(seeds)}; first differing timeline -> seeds: {by}')
    if building:
        for name, side in (('base', base), ('arm', arm)):
            per = [sum(side[s]['falls'][i]['spent'].get(building, {}).get('copies', 0) for s in seeds) for i in range(n_tl)]
            tls = sum(1 for s in seeds for i in range(n_tl) if side[s]['falls'][i]['spent'].get(building, {}).get('copies', 0))
            print(f'{name}: {building} copies by timeline {per}; bought in {tls} of {len(seeds) * n_tl} timelines')
    spans = [('all', range(n_tl))] + [(f't{k + 1}-{k + 2}', range(k, k + 2)) for k in range(0, n_tl - 1)]
    print(f"{'span':<7}{'measure':<14}{'base':>12}{'arm':>12}{'diff':>11}{'SE':>10}{'t':>7}{'sd(diff)':>11}  seeds for 2.5 SE = 5% of base")
    for label, span in spans:
        for m, f in MEASURES.items():
            b = [sum(f(base[s]['falls'][i]) for i in span) / len(span) for s in seeds]
            a = [sum(f(arm[s]['falls'][i]) for i in span) / len(span) for s in seeds]
            mean, se, t, sd = paired([x - y for x, y in zip(a, b)])
            mb, ma = sum(b) / len(b), sum(a) / len(a)
            target = 0.05 * abs(mb) if m != 'won' else 0.05
            need = math.ceil((2.5 * sd / target) ** 2) if target > 0 else 0
            print(f'{label:<7}{m:<14}{mb:>12.3f}{ma:>12.3f}{mean:>+11.3f}{se:>10.3f}{t:>7.1f}{sd:>11.3f}  {need}')


if __name__ == '__main__':
    main()
