"""327: what separates two rank arms, timeline by timeline (means over careers).

    python experiments/results/327_wave_strength_scale/arms.py A.jsonl B.jsonl ...

Per timeline 2-5: the fleet's strength as it met wave 1, credits earned, warships Earth's
yards made (the fleet's size less the player's own), the player's ships built, and the
Nationalist rank reached in the timeline's last run.
"""
import json
import sys


def load(p):
    return [json.loads(line)['career'] for line in open(p, encoding='utf-8') if line.strip()]


def mean(xs):
    return sum(xs) / len(xs) if xs else float('nan')


def built(f):
    b = f.get('ships_built')
    if isinstance(b, dict):
        return sum(b.values())
    if isinstance(b, list):
        return len(b)
    return b or 0


def nat(f):
    r = f.get('ranks') or {}
    if isinstance(r, dict):
        return r.get('nationalist', 0)
    return 0


def main():
    for p in sys.argv[1:]:
        cs = load(p)
        print(p.replace('\\', '/').split('/')[-1])
        print('  tl  fleet_str  credits_k  fleet_n  built  nat_rank')
        for t in range(2, 6):
            fs = [c['falls'][t - 1] for c in cs if len(c['falls']) >= t]
            print(f'  {t}  {mean([float(f["end"]["fleet_strength"]) for f in fs]):9.1f}'
                  f'  {mean([float(f["end"]["credits_earned"]) / 1000 for f in fs]):9.0f}'
                  f'  {mean([len(f["end"]["fleet"]) for f in fs]):7.1f}'
                  f'  {mean([built(f) for f in fs]):5.1f}  {mean([nat(f) for f in fs]):8.1f}')


if __name__ == '__main__':
    main()
