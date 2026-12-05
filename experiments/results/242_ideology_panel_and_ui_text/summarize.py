"""242: each axis's play before (main 8b094d3, nudges) and after (only Fund moves ideology),
from `hh-sim axes` on seeds 3939-3950 (both sides the same seeds). Reads the four outputs
(axes and the three-run follow, before and after) and writes axes_before_after.md.

    python experiments/results/242_ideology_panel_and_ui_text/summarize.py DIR
DIR holds axes_before.txt, axes_after.txt, follow_before.txt, follow_after.txt (copies in
this folder).
"""

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def rows(text, head):
    """The data rows of the first table whose header starts with `head`."""
    out, on = [], False
    for line in text.splitlines():
        if line.startswith(head):
            on = True
            continue
        if on:
            if line.startswith('|---'):
                continue
            if not line.startswith('|'):
                break
            out.append([c.strip() for c in line.strip('|').split('|')])
    return out


def reach(text):
    """(skill, axis) -> list of (seed, reached text, best % of rank 5 in each run)."""
    out = {}
    for r in rows(text, '| Skill | Axis | Seed | Reached'):
        pct = [int(p) for p in re.findall(r'\((\d+)%', r[4])]
        out.setdefault((r[0], r[1]), []).append((r[2], r[3], pct))
    return out


def day_of(reached):
    m = re.match(r'run (\d+) day (\d+)', reached)
    return (int(m.group(1)), int(m.group(2))) if m else None


def paid(text):
    """(axis, seed) -> Telescope credits paid by run 3's end."""
    out = {}
    for r in rows(text, '| Skill | Axis | Seed | Runs played'):
        m = re.search(r'credits (\d+)', r[5])
        out[(r[1], r[2])] = int(m.group(1)) if m else 0
    return out


def main():
    d = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    a = {s: reach((d / f'axes_{s}.txt').read_text(encoding='utf-8')) for s in ('before', 'after')}
    f = {s: paid((d / f'follow_{s}.txt').read_text(encoding='utf-8')) for s in ('before', 'after')}
    lines = [
        '# 242: each axis before and after "only Fund moves ideology"',
        '',
        'Seeds 3939-3950 (fresh, 242), both sides the same seeds; before is main 8b094d3 (rev 78,',
        'nudges), after is rev 79. `hh-sim axes` (skilled and medium, the generalist committed to',
        'the axis) and `axes --skills skilled --window 100000 --follow --last-run 3`. Raw outputs',
        'beside this file.',
        '',
        '| Skill | Axis | Reached rank 5, before | after | Mean day reached, before | after | Mean best % of rank 5 in the last run, before | after | Telescope credits paid by run 3 (sum), before | after |',
        '|---|---|---|---|---|---|---|---|---|---|',
    ]
    for key in a['before']:
        cells = []
        for s in ('before', 'after'):
            got = [day_of(x[1]) for x in a[s][key]]
            hit = [g for g in got if g]
            cells.append((f'{len(hit)} of {len(got)}', f'run {hit[0][0]}, {sum(g[1] for g in hit) / len(hit):.0f}' if hit else '-',
                          f'{sum(x[2][-1] for x in a[s][key]) / len(a[s][key]):.1f}'))
        tele = ['-', '-']
        if key[0] == 'skilled':
            tele = [str(sum(v for (ax, _), v in f[s].items() if ax == key[1])) for s in ('before', 'after')]
        lines.append(f'| {key[0]} | {key[1]} | {cells[0][0]} | {cells[1][0]} | {cells[0][1]} | {cells[1][1]} | {cells[0][2]} | {cells[1][2]} | {tele[0]} | {tele[1]} |')
    same = [k for k in a['before'] if a['before'][k] == a['after'][k]]
    lines += ['', 'Identical before and after, seed for seed: ' + (', '.join(f'{k[0]} {k[1]}' for k in same) or 'none') + '.']
    (HERE / 'axes_before_after.md').write_text('\n'.join(lines) + '\n', encoding='utf-8', newline='\n')
    print('\n'.join(lines))


if __name__ == '__main__':
    main()
