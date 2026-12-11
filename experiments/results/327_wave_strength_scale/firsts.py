"""327: each read's first mothership fall, from farmed `hh-sim timelines --json` lines.

    python experiments/results/327_wave_strength_scale/firsts.py A.jsonl [B.jsonl ...] [--vs BASE.jsonl]

Per file: careers that fell the mothership within its timelines, the median first fall over
every career (never counted as 9), the median among those that fell, the mean (never = 9),
how many careers won timeline 1's wave 1 (it must be none: timeline 1 always falls), and the
battle achievements' careers. With `--vs`, each file's paired mean difference against BASE
on their shared seeds, with its SE.
"""
import json
import math
import statistics
import sys

NEVER = 9
BATTLE = ['iron_wall', 'overwhelming_force', 'lean_fleet']


def load(path):
    return [json.loads(line) for line in open(path, encoding='utf-8') if line.strip()]


def first_fall(career):
    for f in career['falls']:
        if f['end']['outcome'] == 'won':
            return f['end']['number']
    return None


def t1_won(career):
    f = career['falls'][0] if career['falls'] else None
    return bool(f) and any(b['outcome'] == 'won' for b in (f.get('battles') or []))


def firsts(rows):
    return {r['seed']: first_fall(r['career']) for r in rows}


def nine(x):
    return NEVER if x is None else x


def paired(a, b):
    seeds = sorted(set(a) & set(b))
    d = [nine(a[s]) - nine(b[s]) for s in seeds]
    m = sum(d) / len(d)
    sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(len(d) - 1, 1))
    return m, sd / math.sqrt(len(d))


def main():
    args = sys.argv[1:]
    base = None
    if '--vs' in args:
        i = args.index('--vs')
        base = firsts(load(args[i + 1]))
        args = args[:i] + args[i + 2:]
    print('| Read | Fell | Median (all, never = 9) | Median (fallers) | Mean | T1 won | Iron Wall | Overwhelming | Lean | vs base |')
    print('|---|---|---|---|---|---|---|---|---|---|')
    for p in args:
        rows = load(p)
        f = firsts(rows)
        xs = [nine(x) for x in f.values()]
        fell = [x for x in f.values() if x is not None]
        ach = {a: sum(any(e['id'] == a for e in r['career']['achievements']) for r in rows) for a in BATTLE}
        t1 = sum(t1_won(r['career']) for r in rows)
        vs = ''
        if base is not None:
            m, se = paired(f, base)
            vs = f'{m:+.2f} ({se:.2f})'
        med_f = statistics.median(fell) if fell else '-'
        print(f'| {p.replace(chr(92), "/").split("/")[-1]} | {len(fell)}/{len(rows)} | {statistics.median(xs)} | {med_f} | '
              f'{sum(xs) / len(xs):.2f} | {t1} | {ach["iron_wall"]} | {ach["overwhelming_force"]} | {ach["lean_fleet"]} | {vs} |')


if __name__ == '__main__':
    main()
