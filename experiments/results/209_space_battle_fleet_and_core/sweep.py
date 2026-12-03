"""209's mix sweep: every build mix of one unlock stage (weights 0..MAX per type) played by
`hh-sim battle sweep` at equal points (an industry a day over the default 30-year build-up,
2170 to 2200), over the same seeds. Every unlocked type is in every mix (weight at least
`--min`, default 1: the automatic mix uses the types unlocked so far). Writes the rows to sweep_<stage>.json beside this file and prints the
leaders and the pick.

    python experiments/results/209_space_battle_fleet_and_core/sweep.py STAGE INDUSTRY [--seeds N]
        [--first-seed S] [--min W] [--max-small W] [--max-big W] [--days D] [--exe PATH]

The pick (the prompt's rule): the best win rate (then the most enemies destroyed), then among
the mixes nearly as good (within 15 points of that win rate, about two standard errors of a
difference on 16 seeds, and destroying at least 95% as many), the one firing the most ability
kinds at once (`kinds_at_once`, humanity's distinct
ability kinds firing in a tick, averaged over the ticks it fires): a mix that wins but is dull
to watch loses to one nearly as good that shows several abilities at once.
"""

import itertools
import json
import math
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
OUT = ROOT / 'out' / '209_space_battle_fleet_and_core'


# Nearly as good: within this much of the best win rate, and of its mean wave.
NEAR_WINS = 0.15
NEAR_KILLED = 0.95


def arg(name, default, cast=str):
    if name in sys.argv:
        return cast(sys.argv[sys.argv.index(name) + 1])
    return default


def main():
    stage, industry = sys.argv[1], sys.argv[2]
    seeds = arg('--seeds', 16, int)
    first = arg('--first-seed', 1, int)
    max_small = arg('--max-small', 2, int)
    max_big = arg('--max-big', 1, int)
    days = arg('--days', 10950, int)
    least = arg('--min', 1, int)
    exe = arg('--exe', str(ROOT / 'out' / '209_space_battle_fleet_and_core' / 'hh-sim.exe'))
    cfg = json.loads((ROOT / 'configs' / 'battle.json').read_text(encoding='utf-8'))
    st = next(s for s in cfg['fleet']['stages'] if s['name'] == stage)
    size = {s['id']: s['size'] for s in cfg['ships']}
    types = st['types']
    ranges = [range(least, (max_big if size[t] == 'big' else max_small) + 1) for t in types]
    mixes = []
    for ws in itertools.product(*ranges):
        if sum(ws) == 0:
            continue
        # Only mixes in lowest terms (2:2 plays as 1:1).
        g = 0
        for w in ws:
            g = math.gcd(g, w)
        if g != 1:
            continue
        mix = {t: w for t, w in zip(types, ws) if w > 0}
        mixes.append({'name': ' '.join(f'{t[:3]}{w}' for t, w in mix.items()), 'mix': mix})
    OUT.mkdir(parents=True, exist_ok=True)
    mf = OUT / f'mixes_{stage}.json'
    mf.write_text(json.dumps(mixes), encoding='utf-8', newline='\n')
    cmd = [exe, 'battle', 'sweep', '--stage', stage, '--industry', str(industry), '--days', str(days),
           '--seeds', str(seeds), '--first-seed', str(first), '--mixes', str(mf), '--json', '--threads', '6']
    print(f'{len(mixes)} mixes x {seeds} seeds ...', file=sys.stderr)
    rows = json.loads(subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    waves = len(cfg['waves']['list'])
    for r in rows:
        p = r['wins'] / r['seeds']
        r['win_rate'] = p
        r['se'] = math.sqrt(max(p * (1 - p), 1 / r['seeds']) / r['seeds'])
        reached = sum(int(w) * n for w, n in r['lost_on_wave'].items()) + (waves + 1) * r['wins']
        r['mean_wave'] = reached / r['seeds']
    rows.sort(key=lambda r: (-r['win_rate'], -r['killed'], -r['ships_left']))
    best = rows[0]
    near = [r for r in rows if r['win_rate'] >= best['win_rate'] - NEAR_WINS and r['killed'] >= best['killed'] * NEAR_KILLED]
    pick = max(near, key=lambda r: (r['kinds_at_once'], r['win_rate'], r['ships_left']))
    out = {'stage': stage, 'industry': industry, 'days': days, 'seeds': [first, first + seeds - 1],
           'rule': f'best win rate, then enemies destroyed; within {NEAR_WINS} of that win rate and {NEAR_KILLED} of those destroyed, the most ability kinds firing at once',
           'pick': pick, 'rows': rows}
    (HERE / f'sweep_{stage}.json').write_text(json.dumps(out, indent=1), encoding='utf-8', newline='\n')
    print(f'stage {stage} at {industry}/day x {days} days, seeds {first}-{first + seeds - 1}: {len(rows)} mixes')
    for r in rows[:12]:
        print(f"  {r['name']:<40} ships {r['ships']:>3} wins {r['wins']:>2}/{r['seeds']} killed {r['killed']:.0f} kinds {r['kinds_at_once']:.2f} left {r['ships_left']:.1f} lost {r['lost_on_wave']}")
    print(f"  ... nearly as good as the best (win rate {best['win_rate']:.2f}, {best['killed']:.0f} destroyed): {len(near)} mixes")
    print(f"pick: {pick['name']} (wins {pick['wins']}/{pick['seeds']}, kinds {pick['kinds_at_once']:.2f}, ships {pick['ships']})")


main()
