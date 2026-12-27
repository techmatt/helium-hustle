"""Cuts the unreviewed text of Acts 1 and 2 into drafting batches, a file each, one screen's text
together.

    python scripts/text_batches.py DIR        write DIR/<n>_<name>.md and print their sizes
        [--no-engine]                         skip batch 7 (it plays careers for its examples)

Batches 1-6 are strings of `content/` in `prose.py export --compact`'s form, names left out, with their context
lines; 7 is the engine's own sentences (scripts/engine_text.py). A batch with nothing unreviewed is not
written, and a file of it from before goes. Batch 7 has no review ledger: it is whole each time. A
drafter reads docs/text-rules.md and a batch, and scripts/text_drafts.py turns the changed words into
drafts. A card's printed effect lines (rule 13): `hh-sim effect-lines`.
"""

import sys
from pathlib import Path

import engine_text
import prose
import text_context
import text_sheet

# Each batch: its file's name, and the content files and `panels:` id prefixes it holds.
BATCHES = [
    ('story', ['events', 'scenes']),
    ('economy', ['buildings', 'resources', 'commands', 'command_groups', 'research', 'projects',
                 'panels:buildings', 'panels:resources', 'panels:resource_help', 'panels:status', 'panels:dots', 'panels:line',
                 'panels:commands', 'panels:demand', 'panels:research', 'panels:keep', 'panels:projects',
                 'panels:launch_pads']),
    ('programs', ['panels:programs', 'panels:gutter', 'panels:editor', 'panels:variables', 'panels:library',
                  'panels:tabs']),
    ('world', ['earth_tech', 'earth_tech_tracks', 'panels:earth_tech', 'panels:adversaries', 'panels:speculators',
               'panels:atlas', 'panels:ideologies', 'panels:space', 'panels:battle', 'panels:arrival', 'panels:term_help']),
    ('cortex', ['cortex', 'cortex_effects', 'panels:cortex', 'panels:cortex_tip', 'panels:talents']),
    ('career', ['achievements', 'achievement_rows', 'wave_achievements', 'messages', 'acts', 'nav',
                'panels:timeline', 'panels:retirement', 'panels:achievements', 'panels:story', 'panels:stats',
                'panels:activity', 'panels:events', 'panels:menu', 'panels:saves', 'panels:notice']),
]


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    dirs = [a for a in argv if a != '--no-engine']
    if len(dirs) != 1 or dirs[0].startswith('-'):
        print(__doc__)
        return 0 if dirs == ['--help'] else 2
    out = Path(dirs[0])
    texts = prose.read_all()
    owner = {src: name for name, srcs in BATCHES for src in srcs}
    held = {name: [] for name, _ in BATCHES}
    for row in prose.rows_of(texts, prose.picker(texts, unreviewed=True, names=False)):
        stem, rest = row[0].split(':', 1)
        src = f'panels:{rest.split(".")[0]}' if stem == 'panels' else stem
        if src not in owner:
            print(f'{row[0]}: {src} is in no batch (add it to BATCHES); nothing written')
            return 1
        held[owner[src]].append(row)
    out.mkdir(parents=True, exist_ok=True)
    context = text_context.contexts(texts)
    print('| Batch | Strings | Tokens | Of them context |\n| --- | ---: | ---: | ---: |')
    for n, (name, _) in enumerate(BATCHES, 1):
        path, rows = out / f'{n}_{name}.md', held[name]
        if not rows:
            path.unlink(missing_ok=True)
            print(f'| {n}. {name} | 0 | 0 | 0 |')
            continue
        body = prose.compact(rows, context)
        path.write_text(body, encoding='utf-8', newline='\n')
        size = text_sheet.tokens(body)
        print(f'| {n}. {name} | {len(rows)} | {size:,} | {size - text_sheet.tokens(prose.compact(rows)):,} |')
    if '--no-engine' in argv:
        return 0
    return engine_text.main([str(out / f'{len(BATCHES) + 1}_engine.md')])


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
