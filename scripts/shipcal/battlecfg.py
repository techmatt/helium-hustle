"""A battle config with Earth's ships rescaled by one factor k (239's method, Earth's side
only): every ship type's hull, each ability's strength (repair too) and cost x k; each pair's
reach x sqrt(k) (a ship stands for k, so it covers as many partners). The swarm, waves, worth,
targets, build days and the draw's weights are unchanged. 337's rescale.py
(experiments/results/337_fewer_stronger_ships_and_counters/); refit.py and cycle.py import its
`dump` (the shipped file's layout) and `fmt`.

    python scripts/shipcal/battlecfg.py K IN.json OUT.json [--set path=value ...] [--threats T1,T2,T3]

`--set` then sets any field by a dotted path (`waves.swarm_scale=3.2`,
`ships.picket.worth=0.6`, `counters.table.picket.drone=1.4`), for an arm. Numbers stay strings
as the config writes them. K = 1 rescales nothing.
"""
import json
import math
import sys


def fmt(x):
    s = f'{x:.6f}'.rstrip('0').rstrip('.')
    return s or '0'


def scale(cfg, k):
    for s in cfg['ships']:
        s['hull'] = fmt(float(s['hull']) * k)
        s['cost'] = fmt(round(float(s['cost']) * k))
        for a in s['abilities']:
            a['strength'] = fmt(float(a['strength']) * k)
    for p in cfg['pairs']['list']:
        p['reach'] = fmt(round(float(p['reach']) * math.sqrt(k)))


def set_path(cfg, path, value):
    keys = path.split('.')
    node = cfg
    for i, key in enumerate(keys[:-1]):
        if isinstance(node, list):
            node = next(x for x in node if x.get('id') == key)
        else:
            node = node[key]
        if key == 'ships' and isinstance(node, list):
            continue
    last = keys[-1]
    if isinstance(node, list):
        raise SystemExit(f'{path}: ends at a list')
    if last not in node:
        raise SystemExit(f'{path}: no such field')
    node[last] = value


def dump(cfg):
    """The shipped file's layout: one line a ship, ability, enemy, wave and counter row."""
    def j(x):
        if isinstance(x, dict):
            return '{ ' + ', '.join(f'{json.dumps(k2)}: {j(v2)}' for k2, v2 in x.items()) + ' }' if x else '{}'
        if isinstance(x, list):
            if all(isinstance(v2, str) for v2 in x):
                return '[' + ', '.join(json.dumps(v2) for v2 in x) + ']'
            return '[ ' + ', '.join(j(v2) for v2 in x) + ' ]' if x else '[]'
        return json.dumps(x, ensure_ascii=False)
    out = ['{']
    keys = list(cfg.keys())
    for n, key in enumerate(keys):
        v = cfg[key]
        comma = ',' if n < len(keys) - 1 else ''
        if key in ('ships', 'enemies'):
            out.append(f'  {j(key)}: [')
            for i, u in enumerate(v):
                head = {k2: x for k2, x in u.items() if k2 != 'abilities'}
                h = j(head)[:-2]
                abil = u['abilities']
                end = ',' if i < len(v) - 1 else ''
                if not abil:
                    out.append(f'    {h}, "abilities": [] }}{end}')
                    continue
                out.append(f'    {h}, "abilities": [')
                for m, a in enumerate(abil):
                    out.append(f'      {j(a)}' + (',' if m < len(abil) - 1 else ' ] }' + end))
            out.append(f'  ]{comma}')
        elif key == 'waves':
            out.append(f'  "waves": {{')
            wk = list(v.keys())
            for m, k2 in enumerate(wk):
                c2 = ',' if m < len(wk) - 1 else ''
                if k2 == 'list':
                    out.append('    "list": [')
                    for i, w in enumerate(v['list']):
                        out.append(f'      {j(w)}' + (',' if i < len(v['list']) - 1 else ''))
                    out.append(f'    ]{c2}')
                else:
                    out.append(f'    {j(k2)}: {j(v[k2])}{c2}')
            out.append(f'  }}{comma}')
        elif key == 'counters':
            out.append('  "counters": {')
            out.append(f'    "placeholder": {j(v["placeholder"])},')
            out.append('    "table": {')
            tk = list(v['table'].keys())
            for i, k2 in enumerate(tk):
                out.append(f'      {j(k2)}: {j(v["table"][k2])}' + (',' if i < len(tk) - 1 else ''))
            out.append('    }')
            extra = [k2 for k2 in v if k2 not in ('placeholder', 'table')]
            assert not extra, extra
            out.append(f'  }}{comma}')
        elif key == 'pairs':
            out.append('  "pairs": {')
            out.append(f'    "placeholder": {j(v["placeholder"])},')
            out.append('    "list": [')
            for i, p in enumerate(v['list']):
                out.append(f'      {j(p)}' + (',' if i < len(v['list']) - 1 else ''))
            out.append('    ]')
            out.append(f'  }}{comma}')
        elif key in ('field',):
            out.append(f'  {j(key)}: {{')
            fk = list(v.keys())
            for i, k2 in enumerate(fk):
                out.append(f'    {j(k2)}: {j(v[k2])}' + (',' if i < len(fk) - 1 else ''))
            out.append(f'  }}{comma}')
        elif key == 'warships':
            out.append('  "warships": {')
            wk = list(v.keys())
            for i, k2 in enumerate(wk):
                c2 = ',' if i < len(wk) - 1 else ''
                if k2 == 'draw':
                    out.append('    "draw": {')
                    out.append(f'      "placeholder": {j(v["draw"]["placeholder"])},')
                    out.append(f'      "weight": {j(v["draw"]["weight"])}')
                    out.append(f'    }}{c2}')
                else:
                    out.append(f'    {j(k2)}: {j(v[k2])}{c2}')
            out.append(f'  }}{comma}')
        else:
            out.append(f'  {j(key)}: {j(v)}{comma}')
    out.append('}')
    return '\n'.join(out) + '\n'


def write(cfg, path):
    """`cfg` to `path` in the shipped file's layout."""
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write(dump(cfg))


def main():
    a = sys.argv[1:]
    if len(a) < 3 or a[0] in ('-h', '--help'):
        print(__doc__)
        return 0 if a else 1
    k, src, dst = float(a[0]), a[1], a[2]
    cfg = json.load(open(src, encoding='utf-8'))
    if k != 1:
        scale(cfg, k)
    rest = a[3:]
    while rest:
        if rest[0] == '--threats':
            for w, t in zip(cfg['waves']['list'], rest[1].split(','), strict=True):
                w['threat'] = t
        elif rest[0] == '--set':
            path, value = rest[1].split('=', 1)
            set_path(cfg, path, value)
        else:
            raise SystemExit(f'unexpected {rest[0]}')
        rest = rest[2:]
    write(cfg, dst)
    return 0


if __name__ == '__main__':
    sys.exit(main())
