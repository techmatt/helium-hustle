"""385: scale one content row's costs, in place, for a cost arm (committed, farmed with
`farm-seeds --at`, then reverted: 370's way).

    python scale.py FILE ID MULT [ID MULT ...]

FILE is `buildings` (the row's `cost`), `upkeep` (a building's `upkeep`) or `projects` (its
`costs`). Every cost of the row is
multiplied by MULT, kept as a decimal string. The file's one-row-a-line layout stays.
"""
import json
import os
import sys
from decimal import Decimal

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'content')


def main():
    name, rest = sys.argv[1], sys.argv[2:]
    key = {'buildings': 'cost', 'projects': 'costs', 'upkeep': 'upkeep'}[name]
    if name == 'upkeep':
        name = 'buildings'
    want = {rest[i]: Decimal(rest[i + 1]) for i in range(0, len(rest), 2)}
    path = os.path.join(ROOT, name + '.json')
    with open(path, encoding='utf-8', newline='') as f:
        lines = f.read().split('\n')
    seen = set()
    for i, line in enumerate(lines):
        body = line.strip()
        if not body.startswith('{"id"'):
            continue
        comma = body.endswith(',')
        row = json.loads(body.rstrip(','))
        if row['id'] not in want:
            continue
        m = want[row['id']]
        row[key] = {r: format((Decimal(v) * m).normalize(), 'f') for r, v in row[key].items()}
        indent = line[: len(line) - len(line.lstrip())]
        lines[i] = indent + json.dumps(row, ensure_ascii=False) + (',' if comma else '')
        seen.add(row['id'])
        print(row['id'], row[key])
    missing = set(want) - seen
    if missing:
        sys.exit(f'no row: {sorted(missing)}')
    with open(path, 'w', encoding='utf-8', newline='') as f:
        f.write('\n'.join(lines))


if __name__ == '__main__':
    main()
