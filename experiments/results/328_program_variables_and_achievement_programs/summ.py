"""328: what each achievement set earns, from its farmed handsfree records.

    python summ.py FARM_DIR [--md] [--prefix P]

Reads FARM_DIR/<set>.jsonl (hh-sim farm records: one per seed, `text` the seed's report),
and prints per set: each entry earned on how many seeds (by timeline 1 / 2 / 3), the
median timeline-run of its first earning, and the best standing of the set's target
entries it missed (from the `bests:` line).
"""
import json
import re
import statistics
import sys
from pathlib import Path

TARGETS = {
    'shipped': ['r1_fixed', 'r2_fixed', 'r4_fixed', 'r5_fixed', 'r3_fixed'],
    'helium_flood': ['helium_flood'],
    'freight_line': ['freight_line', 'railgun'],
    'two_minds': ['two_minds', 'conscience_vote'],
    'broad_front': ['broad_front', 'r3_fixed', 'twin_capstones'],
    'twin_capstones': ['twin_capstones', 'r3_fixed'],
    'endless_run': ['endless_run', 'long_haul', 'sweet_dreams'],
    'full_roster': ['full_roster', 'overwhelming_force', 'iron_wall'],
    'quick_start': ['quick_study', 'boomtown'],
    'squeeze_play': ['squeeze_play', 'powerhouse'],
    'big_earner': ['millionaire', 'billionaire', 'first_profit'],
    'generous_neighbor': ['generous_neighbor', 'deep_thought'],
    'arbitrageur': ['arbitrageur'],
    'fixed': ['r1_fixed', 'r2_fixed', 'r3_fixed', 'r4_fixed', 'r5_fixed'],
    'railgun': ['railgun'],
    'iron_wall': ['iron_wall'],
    'overwhelming_force': ['overwhelming_force'],
    'lean_fleet': ['lean_fleet'],
}


def read(path):
    out = []
    for line in path.read_text(encoding='utf-8').splitlines():
        if not line.strip():
            continue
        rec = json.loads(line)
        text = rec.get('text') or ''
        earned, bests = {}, {}
        m = re.search(r'^  achievements: (.*)$', text, re.M)
        if m and m.group(1) != 'none':
            for item in m.group(1).split(', '):
                id_, tl, run, day = item.split(' ')
                earned[id_] = (int(tl[1:]), int(run[1:]), int(day[1:]))
        m = re.search(r'^  bests: (.*)$', text, re.M)
        if m:
            for item in m.group(1).split(', '):
                id_, val = item.rsplit(' ', 1)
                have, target = val.split('/')
                bests[id_.rstrip('*')] = (float(have), float(target))
        out.append({'seed': rec.get('seed'), 'earned': earned, 'bests': bests})
    return out


def main():
    d = Path(sys.argv[1])
    md = '--md' in sys.argv
    # Later waves' records carry a prefix (w3_, w4_): `--prefix w3_` reads FARM_DIR/w3_<set>.jsonl.
    prefix = sys.argv[sys.argv.index('--prefix') + 1] if '--prefix' in sys.argv else ''
    rows = []
    for name, targets in TARGETS.items():
        p = d / f'{prefix}{name}.jsonl'
        if not p.exists():
            continue
        recs = read(p)
        n = len(recs)
        ids = sorted({i for r in recs for i in r['earned']})
        line = []
        for t in targets + [i for i in ids if i not in targets]:
            got = [r['earned'][t] for r in recs if t in r['earned']]
            by = [sum(1 for g in got if g[0] <= k) for k in (1, 2, 3)]
            if got:
                tl = statistics.median_low(sorted((g[0], g[1]) for g in got))
                cell = f"{t} {by[0]}/{by[1]}/{by[2]} of {n} (median t{tl[0]} r{tl[1]})"
                if len(got) > by[2]:
                    cell += f", {len(got)} of {n} in all"
            else:
                bs = [r['bests'][t][0] for r in recs if t in r['bests']]
                tg = next((r['bests'][t][1] for r in recs if t in r['bests']), None)
                if bs:
                    cell = f"{t} 0 of {n} (best {max(bs):g}, median {statistics.median(bs):g} of {tg:g})"
                else:
                    cell = f"{t} 0 of {n}"
            line.append((t in targets, cell))
        rows.append((name, n, line))
    for name, n, line in rows:
        if md:
            tgt = '; '.join(c for is_t, c in line if is_t)
            other = ', '.join(c.split(' ')[0] + ' ' + c.split(' ')[1] for is_t, c in line if not is_t)
            print(f'| `{name}` | {tgt} | {other} |')
        else:
            print(f'{name} ({n} seeds)')
            for is_t, c in line:
                print(('  * ' if is_t else '    ') + c)


if __name__ == '__main__':
    main()
