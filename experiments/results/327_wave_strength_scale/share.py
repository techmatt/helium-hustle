"""327: Earth's share of the fleet, timeline by timeline (amendment #11590's step 1).

    python experiments/results/327_wave_strength_scale/share.py A.jsonl [B.jsonl ...] [--upto T]

Per timeline (2..T, default 5), means over careers: the fleet as it met wave 1 (ships and
strength by the battle estimate's per-unit `sqrt(hull x fire) x worth`, `configs/battle.json`),
the player's ships built that timeline (the Ships group's completions, `spent`), Earth's share
of the fleet's strength (the player's built classes taken out of the fleet as it met wave 1,
at most what it holds), and credits earned.
"""
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CFG = json.loads((ROOT / 'configs' / 'battle.json').read_text(encoding='utf-8'))


def unit_strengths():
    out = {}
    for s in CFG['ships']:
        fire = sum(float(a['strength']) for a in s['abilities'] if a['kind'] != 'repair')
        out[s['id']] = math.sqrt(float(s['hull']) * fire) * float(s['worth'])
    return out


U = unit_strengths()


def mean(xs):
    return sum(xs) / len(xs) if xs else float('nan')


def timeline(f):
    fleet = f['end']['fleet'] or []
    total = sum(U.get(k, 0) for k in fleet)
    held = {}
    for k in fleet:
        held[k] = held.get(k, 0) + 1
    mine = 0.0
    built = 0
    made = {}
    # The player's ships: the Ships group's completions in the fall's chronicle pins.
    for pin in (f['end'].get('chronicle') or {}).get('pins') or []:
        if pin.get('kind') == 'project' and pin.get('id', '').startswith('ship_'):
            cls = pin['id'][len('ship_'):]
            made[cls] = made.get(cls, 0) + 1
            built += 1
    for cls, n in made.items():
        mine += U.get(cls, 0) * min(n, held.get(cls, 0))
    share = 1 - mine / total if total > 0 else float('nan')
    return len(fleet), total, built, share, float(f['end']['credits_earned']) / 1000


def main():
    args = sys.argv[1:]
    upto = 5
    if '--upto' in args:
        i = args.index('--upto')
        upto = int(args[i + 1])
        args = args[:i] + args[i + 2:]
    for p in args:
        cs = [json.loads(line)['career'] for line in open(p, encoding='utf-8') if line.strip()]
        print(p.replace('\\', '/').split('/')[-1], f'({len(cs)} careers)')
        print('  tl  ships  strength  built  earth_share  credits_k')
        allb, alls = [], []
        for t in range(2, upto + 1):
            rows = [timeline(c['falls'][t - 1]) for c in cs if len(c['falls']) >= t and c['falls'][t - 1]['end']['fleet']]
            if not rows:
                continue
            allb += [r[2] for r in rows]
            alls += [r[3] for r in rows]
            print(f'  {t}  {mean([r[0] for r in rows]):5.1f}  {mean([r[1] for r in rows]):8.0f}  {mean([r[2] for r in rows]):5.1f}'
                  f'  {mean([r[3] for r in rows]):11.2f}  {mean([r[4] for r in rows]):9.0f}')
        print(f'  all: built {mean(allb):.1f} a timeline, earth share {mean(alls):.2f}')


if __name__ == '__main__':
    main()
