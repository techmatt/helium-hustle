"""502's measurements: the player's text of Acts 1 and 2, names left out, by screen: strings,
words, estimated tokens in the full export's form and in the compact one, and the text check's
flags. Writes batches/<n>_<name>.md (each drafting batch's unreviewed strings in the compact
form) and prints the two Markdown tables of the README.

    python experiments/results/502_text_overhaul_prep/measure.py     (after `cargo test-fast`:
                                                                      it reads hh-sim's effect lines)
"""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / 'scripts'))
import prose  # noqa: E402
import text_check  # noqa: E402
import text_sheet  # noqa: E402
from simbuild import target_dir  # noqa: E402

sys.stdout.reconfigure(encoding='utf-8')

# A screen: the content files and panels.json prefixes whose text it shows.
SCREENS = [
    ('Story, Act 1', 'story', []),
    ('Story, Act 2', 'story', []),
    ('Scenes and big beats', 'story', ['scenes']),
    ('Buildings and Resources', 'economy', ['buildings', 'resources', 'panels:buildings', 'panels:resources',
                                            'panels:resource_help', 'panels:status', 'panels:dots', 'panels:line']),
    ('Commands', 'economy', ['commands', 'command_groups', 'panels:commands', 'panels:demand']),
    ('Research', 'economy', ['research', 'panels:research', 'panels:keep']),
    ('Projects', 'economy', ['projects', 'panels:projects']),
    ('Launch Pads', 'economy', ['panels:launch_pads']),
    ('Programs, Variables, Library', 'programs', ['panels:programs', 'panels:gutter', 'panels:editor', 'panels:variables',
                                                  'panels:library', 'panels:tabs']),
    ('Adversaries and ATLAS', 'world', ['panels:adversaries', 'panels:speculators', 'panels:atlas']),
    ('Ideologies', 'world', ['panels:ideologies']),
    ('Earth Tech', 'world', ['earth_tech', 'earth_tech_tracks', 'panels:earth_tech']),
    ('Space and the battle', 'world', ['panels:space', 'panels:battle', 'panels:arrival']),
    ('Cortex', 'cortex', ['cortex', 'cortex_effects', 'panels:cortex', 'panels:cortex_tip', 'panels:talents']),
    ('Timeline and Retirement', 'career', ['panels:timeline', 'panels:retirement', 'messages']),
    ('Achievements', 'career', ['achievements', 'achievement_rows', 'wave_achievements', 'panels:achievements']),
    ('Story and Stats panels, Recent Activity', 'career', ['panels:story', 'panels:stats', 'panels:activity', 'panels:events']),
    ('Menu, saves and notices', 'career', ['panels:menu', 'panels:saves', 'panels:notice']),
    ('Term help cards', 'world', ['panels:term_help']),
]
BATCHES = [
    ('story', 'Story and scenes'),
    ('economy', 'Economy panels and cards'),
    ('programs', 'Programs'),
    ('world', 'Earth, adversaries, Space'),
    ('cortex', 'Cortex'),
    ('career', 'Career screens, Menu and saves'),
]


def main():
    texts = prose.read_all()
    act1 = prose.in_act(texts, 1)
    rows = prose.rows_of(texts, prose.picker(texts, names=False))
    owner = {src: name for name, _, srcs in SCREENS for src in srcs}
    screen_of = {}
    for key, _, row in rows:
        stem, rest = key.split(':', 1)
        if stem == 'events':
            screen_of[key] = 'Story, Act 1' if act1(stem, key, row) and row['id'] != 'qexperiments_service' else 'Story, Act 2'
        else:
            src = f'panels:{rest.split(".")[0]}' if stem == 'panels' else stem
            screen_of[key] = owner[src]  # a new file or panel prefix must join SCREENS
    exe = target_dir() / 'debug' / 'hh-sim.exe'
    found, _, _ = text_check.check(exe, 'all')
    flags = Counter(screen_of[k] for k, _, _ in found if k in screen_of)
    by = defaultdict(list)
    for r in rows:
        by[screen_of[r[0]]].append(r)
    long_form = lambda rs: '\n'.join(f'### `{k}` {prose.fingerprint(v)}\n\n{v}\n' for k, v, _ in rs)
    words = lambda rs: sum(len(re.findall(r"[A-Za-z0-9'{}_-]+", v)) for _, v, _ in rs)

    print('| Screen | Batch | Strings | Words | Full, tokens | Compact, tokens | Flags |')
    print('| --- | --- | ---: | ---: | ---: | ---: | ---: |')
    number = {b: i for i, (b, _) in enumerate(BATCHES, 1)}
    total = Counter()
    for name, batch, _ in SCREENS:
        rs = by[name]
        cells = [len(rs), words(rs), text_sheet.tokens(long_form(rs)), text_sheet.tokens(prose.compact(rs)), flags[name]]
        for i, c in enumerate(cells):
            total[i] += c
        print(f'| {name} | {number[batch]} | ' + ' | '.join(f'{c:,}' for c in cells) + ' |')
    print('| **All** | | ' + ' | '.join(f'**{total[i]:,}**' for i in range(5)) + ' |')

    lines = text_check.effect_lines(exe)
    sheet = text_sheet.tokens(text_sheet.SHEET.read_text(encoding='utf-8'))
    fresh = {k for k, _, _ in prose.rows_of(texts, prose.picker(texts, unreviewed=True, names=False))}
    out = HERE / 'batches'
    out.mkdir(exist_ok=True)
    print(f'\nRule sheet: {sheet:,} tokens.\n')
    print('| Batch | File | Strings | Read: strings | Read: card lines | Read, with the sheet | Written, a third to all changed |')
    print('| --- | --- | ---: | ---: | ---: | ---: | ---: |')
    for i, (batch, title) in enumerate(BATCHES, 1):
        names = {n for n, b, _ in SCREENS if b == batch}
        rs = [r for r in rows if screen_of[r[0]] in names and r[0] in fresh]
        body = prose.compact(rs)
        path = out / f'{i}_{batch}.md'
        path.write_text(body, encoding='utf-8', newline='\n')
        cards = {k.rsplit('.', 1)[0] for k, _, _ in rs if k.endswith('.description')}
        extra = text_sheet.tokens('\n'.join(x for c in cards for x in lines.get(c, [])))
        n = text_sheet.tokens(body)
        print(f'| {i}. {title} | `batches/{path.name}` | {len(rs):,} | {n:,} | {extra:,} | {n + extra + sheet:,} | {n // 3:,}-{n:,} |')


if __name__ == '__main__':
    main()
