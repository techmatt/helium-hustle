"""330: the fleet as it met wave 1 and each wave's ratio, by timeline, means over careers.

    python experiments/results/330_skilled_learns_from_handsfree/fleets.py A.jsonl [B.jsonl ...] [--upto T]

Reads `timelines --json` and `handsfree` farm records alike: per timeline 2..T (default 5),
the careers that reached it, mean ships and strength at the arrival (the summary's estimate),
the mean ratio of waves 1, 2 and 3 where fought, and how many won wave 3.
"""
import json
import re
import sys


def rows(path):
    """Per career, {timeline: (ships, strength, {wave: (ratio, won)})}."""
    out = []
    for line in open(path, encoding='utf-8'):
        if not line.strip():
            continue
        r = json.loads(line)
        tl = {}
        if 'career' in r:
            for f in r['career']['falls']:
                e = f['end']
                waves = {b['wave']: (float(b['ratio']), b['outcome'] == 'won') for b in (f.get('battles') or [])}
                tl[e['number']] = (len(e['fleet'] or []), float(e['fleet_strength']), waves)
        else:
            for t in r['text'].splitlines():
                m = re.match(r'\s*t(\d+)\s+(fell|won).*\| fleet (\d+) ships str (\d+)', t)
                if not m:
                    continue
                waves = {}
                for w in re.finditer(r'w(\d) (won|lost) x([\d.]+)', t):
                    waves[int(w.group(1))] = (float(w.group(3)), w.group(2) == 'won')
                tl[int(m.group(1))] = (int(m.group(3)), float(m.group(4)), waves)
        out.append(tl)
    return out


def mean(xs):
    return sum(xs) / len(xs) if xs else float('nan')


def main():
    args = sys.argv[1:]
    upto = 5
    if '--upto' in args:
        i = args.index('--upto')
        upto = int(args[i + 1])
        del args[i:i + 2]
    for p in args:
        careers = rows(p)
        print(p.replace('\\', '/').split('/')[-1])
        print('  tl  n  ships  str   w1    w2    w3   w3won')
        for t in range(2, upto + 1):
            got = [c[t] for c in careers if t in c]
            if not got:
                continue
            w = {k: [g[2][k][0] for g in got if k in g[2]] for k in (1, 2, 3)}
            won3 = sum(1 for g in got if 3 in g[2] and g[2][3][1])
            print(f'  {t:2d} {len(got):2d} {mean([g[0] for g in got]):5.1f} {mean([g[1] for g in got]):5.0f}'
                  f' {mean(w[1]):5.2f} {mean(w[2]):5.2f} {mean(w[3]):5.2f}  {won3}/{len(w[3])}')


if __name__ == '__main__':
    main()
