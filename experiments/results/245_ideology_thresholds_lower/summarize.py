"""245: each axis's rank-5 reach from `hh-sim axes` outputs, one table per file.

    python experiments/results/245_ideology_thresholds_lower/summarize.py LABEL=FILE...

Prints, per file (labeled), each skill and axis: seeds reaching rank 5, the runs they reached
it in (run: count), the mean day, the mean best % of rank 5 in the last run played, and the
mean length of that run, as a Markdown table.
"""

import re
import sys
from collections import Counter
from pathlib import Path


def cases(text):
    """(skill, axis, seed, reached, runs) per data row of the case table."""
    out = []
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip('|').split('|')]
        if len(cells) < 7 or cells[0] not in ('skilled', 'medium'):
            continue
        reached = re.match(r'run (\d+) day (\d+)', cells[3])
        runs = [(int(m.group(1)), int(m.group(2))) for m in re.finditer(r'(\d+)[fc]? \((\d+)%', cells[4])]
        out.append((cells[0], cells[1], int(cells[2]), (int(reached.group(1)), int(reached.group(2))) if reached else None, runs))
    return out


def table(label, text):
    rows = cases(text)
    keys = []
    for skill, axis, *_ in rows:
        if (skill, axis) not in keys:
            keys.append((skill, axis))
    lines = [f'**{label}**', '', '| Skill | Axis | Rank 5 reached | In run | Mean day | Last run: mean best % | Last run: mean days |', '|---|---|---|---|---|---|---|']
    for skill, axis in keys:
        mine = [r for r in rows if (r[0], r[1]) == (skill, axis)]
        hit = [r[3] for r in mine if r[3]]
        by_run = Counter(run for run, _ in hit)
        in_run = ', '.join(f'run {k}: {by_run[k]}' for k in sorted(by_run)) or '-'
        day = f'{sum(d for _, d in hit) / len(hit):.0f}' if hit else '-'
        last = [r[4][-1] for r in mine if r[4]]
        pct = f'{sum(p for _, p in last) / len(last):.1f}' if last else '-'
        days = f'{sum(d for d, _ in last) / len(last):.0f}' if last else '-'
        lines.append(f'| {skill} | {axis} | {len(hit)} of {len(mine)} | {in_run} | {day} | {pct} | {days} |')
    return '\n'.join(lines) + '\n'


def main():
    for arg in sys.argv[1:]:
        label, _, path = arg.partition('=')
        print(table(label, Path(path).read_text(encoding='utf-8')))


if __name__ == '__main__':
    main()
