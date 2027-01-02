"""Cuts the unreviewed text of Acts 1 and 2 into drafting batches, a file each, one screen's text
together.

    python scripts/text_batches.py DIR        write DIR/<n>_<name>.md and print their sizes
        [--no-engine]                         skip batch 7 (it plays careers for its examples)
        [--no-effects]                        no `card prints` lines (they need the test lanes' hh-sim,
                                              which this builds)

Batches 1-6 are strings of `content/` in `prose.py export --compact`'s form, names left out, with its `# `
lines: where a string shows, what its card prints, which words are Matt's own. 7 is the engine's own
sentences (scripts/engine_text.py), the unreviewed ones too. A batch with nothing unreviewed is not
written, and a file of it from before goes. A drafter reads docs/text-rules.md and a batch, and
scripts/text_drafts.py turns the changed words into drafts. The whole run: docs/text-pass.md.
"""

import sys
from pathlib import Path

import engine_text
import text_context
import text_sheet
from simbuild import build_sim
from text_forms import compact
from text_strings import picker, read_all, rows_of

# Each batch: its file's name, and the content files and `panels:` id prefixes it holds.
BATCHES = [
    ('story', ['events', 'scenes', 'panels:quests', 'panels:scene', 'panels:ahead']),
    ('economy', ['buildings', 'resources', 'commands', 'command_groups', 'research', 'projects',
                 'panels:buildings', 'panels:resources', 'panels:resource_help', 'panels:status', 'panels:dots', 'panels:line',
                 'panels:commands', 'panels:demand', 'panels:research', 'panels:keep', 'panels:projects',
                 'panels:launch_pads', 'panels:cards']),
    ('programs', ['panels:programs', 'panels:gutter', 'panels:editor', 'panels:variables', 'panels:library',
                  'panels:tabs', 'panels:now', 'panels:light', 'panels:lists']),
    ('world', ['earth_tech', 'earth_tech_tracks', 'panels:earth_tech', 'panels:adversaries', 'panels:speculators',
               'panels:atlas', 'panels:cipher', 'panels:ideologies', 'panels:space', 'panels:battle', 'panels:arrival', 'panels:fleet',
               'panels:term_name', 'panels:term_help']),
    ('cortex', ['cortex', 'cortex_effects', 'panels:cortex', 'panels:cortex_tip', 'panels:talents', 'chorus_tech', 'panels:chorus']),
    ('career', ['achievements', 'achievement_rows', 'wave_achievements', 'messages', 'acts', 'nav',
                'panels:timeline', 'panels:retirement', 'panels:achievements', 'panels:story', 'panels:stats',
                'panels:activity', 'panels:ship_done', 'panels:events', 'panels:menu', 'panels:saves', 'panels:splash',
                'panels:mode', 'panels:notice',
                'panels:speed', 'panels:nav']),
]


def owners():
    """{a source, as `source` names it: its batch's name}"""
    return {src: name for name, srcs in BATCHES for src in srcs}


def source(key):
    """Where a string's batch is looked up: its content file, or `panels:` and its id's first word."""
    stem, rest = key.split(':', 1)
    return f'panels:{rest.split(".")[0]}' if stem == 'panels' else stem


def unbatched(texts):
    """The sources of player-facing text in no batch (`prose.py check`, so a pass can always start)."""
    return sorted({source(key) for key, _, _ in rows_of(texts, picker(texts, names=False))} - set(owners()))


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    dirs = [a for a in argv if a not in ('--no-engine', '--no-effects')]
    if len(dirs) != 1 or dirs[0].startswith('-'):
        print(__doc__)
        return 0 if dirs == ['--help'] else 2
    out = Path(dirs[0])
    texts = read_all()
    owner = owners()
    held = {name: [] for name, _ in BATCHES}
    for row in rows_of(texts, picker(texts, unreviewed=True, names=False)):
        src = source(row[0])
        if src not in owner:
            print(f'{row[0]}: {src} is in no batch (add it to BATCHES); nothing written')
            return 1
        held[owner[src]].append(row)
    exe = None
    if '--no-effects' not in argv and any(held.values()):
        exe, why = build_sim()
        if exe is None:
            print(f'hh-sim build failed (--no-effects does without it): {why.splitlines()[-1:]}; nothing written')
            return 1
    out.mkdir(parents=True, exist_ok=True)
    context, marks = text_context.contexts(texts), text_context.marks(texts, exe)
    print('| Batch | Strings | Tokens | Of them `# ` lines |\n| --- | ---: | ---: | ---: |')
    for n, (name, _) in enumerate(BATCHES, 1):
        path, rows = out / f'{n}_{name}.md', held[name]
        if not rows:
            path.unlink(missing_ok=True)
            print(f'| {n}. {name} | 0 | 0 | 0 |')
            continue
        body = compact(rows, context, marks)
        path.write_text(body, encoding='utf-8', newline='\n')
        size = text_sheet.tokens(body)
        print(f'| {n}. {name} | {len(rows)} | {size:,} | {size - text_sheet.tokens(compact(rows)):,} |')
    if '--no-engine' in argv:
        return 0
    return engine_text.main([str(out / f'{len(BATCHES) + 1}_engine.md'), '--unreviewed'])


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
