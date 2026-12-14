"""Act 2 main-quest years and runs a timeline, paired by seed (358; 354's measure.py extended).

    python measure.py BEFORE.jsonl AFTER.jsonl [--md]

Each file holds `hh-sim timelines --json` careers (one JSON line a seed, a farm's `career`
wrapper or the bare record). Act 1: the career tick the Telescope completed (Act 1's end).
Act 2: each timeline's main quests by the calendar year each was done (the timeline's own
clock). Per quest: seeds with it in each file, the medians, the median's move (AFTER less
BEFORE, in years) and whether it is within the 3-year bar, and the seeds where AFTER got it
earlier, later or tied. A quest a seed never got counts as never (sorted last: a median of
`-` means half the seeds or more never got it). Then runs a timeline (timelines 1-2).
"""
import json
import sys

sys.stdout.reconfigure(encoding='utf-8', newline='\n')
MAIN2 = ['qexperiments_service', 'qartificial_cognition', 'qfeed_the_yards', 'qearths_armada', 'qfirst_encounter', 'qsilenced']
NAMES = {
    'telescope_tick': 'Telescope (Act 1 end, tick)',
    'qexperiments_service': 'The Lunar Frontier',
    'qartificial_cognition': 'Artificial Cognition',
    'qfeed_the_yards': 'Feed the Yards',
    'qearths_armada': "Earth's Armada",
    'qfirst_encounter': 'First Encounter',
    'qsilenced': 'Silence the Resonator',
}
NONE = 10**9
BAR = 3


def load(path):
    quests, runs = {}, {}
    for line in open(path, encoding='utf-8'):
        line = line.strip()
        if not line.startswith('{'):
            continue
        d = json.loads(line)
        d = d.get('career', d)
        falls = d['falls']
        q = {('telescope_tick', 0): d['ticks'] - sum(f['ticks'] for f in falls)}
        r = {}
        for i, f in enumerate(falls, 1):
            for name, year in f['done']:
                if name in MAIN2:
                    q.setdefault((name, i), year)
            r[i] = f['runs']
        quests[d['seed']] = q
        runs[d['seed']] = r
    return quests, runs


def median(v):
    s = sorted(v)
    n = len(s)
    if n == 0:
        return None
    mid = [s[n // 2]] if n % 2 else [s[n // 2 - 1], s[n // 2]]
    if max(mid) >= NONE:
        return None
    return sum(mid) / len(mid)


def fmt(m):
    if m is None:
        return '-'
    return f'{m:g}'


def main():
    md = '--md' in sys.argv
    pa, pb = [a for a in sys.argv[1:] if not a.startswith('--')][:2]
    (a, ra), (b, rb) = load(pa), load(pb)
    seeds = sorted(set(a) & set(b))
    keys = sorted({k for s in seeds for k in list(a[s]) + list(b[s])},
                  key=lambda k: (k[1], (['telescope_tick'] + MAIN2).index(k[0])))
    print(f'{len(seeds)} paired seeds ({seeds[0]}-{seeds[-1]}); before={pa} after={pb}\n')
    head = ['quest', 'timeline', 'before got', 'after got', 'before median', 'after median', 'move', 'within 3 y', 'after earlier', 'later', 'tied']
    print('| ' + ' | '.join(head) + ' |')
    print('|' + '---|' * len(head))
    for k in keys:
        va = [a[s].get(k, NONE) for s in seeds]
        vb = [b[s].get(k, NONE) for s in seeds]
        w = sum(1 for x, y in zip(va, vb) if y < x)
        l = sum(1 for x, y in zip(va, vb) if y > x)
        t = len(seeds) - w - l
        ma, mb = median(va), median(vb)
        if ma is not None and mb is not None:
            move = mb - ma
            ok = 'yes' if (abs(move) <= BAR or k[0] == 'telescope_tick' and move == 0) else 'no'
            mv = f'{move:+g}'
        else:
            mv, ok = '-', ('yes' if ma is None and mb is None else 'no')
        if k[0] == 'telescope_tick':
            ok = 'yes' if va == vb else 'no (moved)'
        tl = '-' if k[1] == 0 else str(k[1])
        row = [NAMES[k[0]], tl, str(sum(x < NONE for x in va)), str(sum(x < NONE for x in vb)), fmt(ma), fmt(mb), mv, ok, str(w), str(l), str(t)]
        print('| ' + ' | '.join(row) + ' |')
    print()
    print('| timeline | runs before (median) | runs after (median) | before min-max | after min-max |')
    print('|---|---|---|---|---|')
    for tl in (1, 2):
        xa = [ra[s][tl] for s in seeds if tl in ra[s]]
        xb = [rb[s][tl] for s in seeds if tl in rb[s]]
        if not xa or not xb:
            continue
        print(f'| {tl} | {fmt(median(xa))} | {fmt(median(xb))} | {min(xa)}-{max(xa)} | {min(xb)}-{max(xb)} |')


main()
