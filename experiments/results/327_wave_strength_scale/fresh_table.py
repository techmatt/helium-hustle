"""327's fresh-read table (seeds 4867-4890): each player's first mothership fall on this branch,
skilled's rank arms against main's skilled (paired, SE), and Earth's share of the fleet.

    python experiments/results/327_wave_strength_scale/fresh_table.py DIR

DIR holds branch_{skilled,skilled_r5,skilled_r0,medium,casual,expert,handsoff,handsfree}.jsonl
and main_skilled.jsonl. Median counts never as 9 (every career); `fallers` is the median of
those that fell. `handsfree` lines are text records whose `score` is the first fall (`cap`:
never).
"""
import json
import math
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import share  # noqa: E402

ROWS = [('skilled (rank 3, shipped)', 'branch_skilled'), ('skilled, rank 5', 'branch_skilled_r5'),
        ('skilled, rank 0', 'branch_skilled_r0'), ('main skilled (rank 5)', 'main_skilled'),
        ('medium', 'branch_medium'), ('casual', 'branch_casual'), ('expert', 'branch_expert'),
        ('hands-off', 'branch_handsoff'), ('hands-free', 'branch_handsfree')]


def firsts(path):
    rows = [json.loads(line) for line in open(path, encoding='utf-8') if line.strip()]
    if path.name.endswith('handsfree.jsonl'):
        return {r['seed']: (r['score'] if r['score'] < r['cap'] else None) for r in rows}, None
    out = {}
    for r in rows:
        out[r['seed']] = next((f['end']['number'] for f in r['career']['falls'] if f['end']['outcome'] == 'won'), None)
    return out, [r['career'] for r in rows]


def nine(x):
    return 9 if x is None else x


def paired(a, b):
    seeds = sorted(set(a) & set(b))
    d = [nine(a[s]) - nine(b[s]) for s in seeds]
    m = sum(d) / len(d)
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(len(d) - 1, 1))
    return m, sd / math.sqrt(len(d))


def fleet(careers):
    if not careers:
        return '-', '-'
    rows = [share.timeline(c['falls'][t - 1]) for c in careers for t in range(2, 6)
            if len(c['falls']) >= t and c['falls'][t - 1]['end']['fleet']]
    if not rows:
        return '-', '-'
    return f'{share.mean([r[2] for r in rows]):.1f}', f'{share.mean([r[3] for r in rows]):.2f}'


def main():
    d = Path(sys.argv[1])
    main_f, _ = firsts(d / 'main_skilled.jsonl')
    print('| Player | Fell | Median (never = 9) | Median (fallers) | Mean | vs main skilled | Built a timeline (t2-5) | Earth share |')
    print('|---|---|---|---|---|---|---|---|')
    for name, stem in ROWS:
        p = d / f'{stem}.jsonl'
        if not p.exists():
            print(f'| {name} | (not read) |||||||')
            continue
        f, careers = firsts(p)
        xs = [nine(x) for x in f.values()]
        fell = [x for x in f.values() if x is not None]
        m, se = paired(f, main_f)
        built, sh = fleet(careers)
        med_f = statistics.median(fell) if fell else '-'
        print(f'| {name} | {len(fell)}/{len(xs)} | {statistics.median(xs)} | {med_f} | {sum(xs) / len(xs):.2f} | '
              f'{m:+.2f} ({se:.2f}) | {built} | {sh} |')


if __name__ == '__main__':
    main()
