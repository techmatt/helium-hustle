"""Every player-facing string in `content/`, out to one Markdown file and back.

    python scripts/prose.py export [FILE]   # write the strings (default: content/prose.md,
                                            # and content/prose_act1.md, Act 1's slice; without
                                            # flags it also drops gone strings from the review ledgers)
        [--act N]                           # only act N's slice (below) to FILE
        [--only ID[,ID...]]                 # only entries whose id is or starts with an ID
                                            # (repeatable; needs FILE; below)
        [--nonempty]                        # leave out strings that are empty (needs FILE:
                                            # a survey's read without ~75 bare headings)
        [--unreviewed]                      # only strings changed or new since their review
        [--rules N[,N...]]                  # also those reviewed before the current rule sheet,
                                            # of the kinds these rules cover, and no others
        [--compact]                         # the form for a model to read (below)
        [--names] [--all-acts]              # with these three: names in; Act 3 and later in
        [--no-effects]                      # with --compact: no `card prints` lines, so no hh-sim build
    python scripts/prose.py reviewed FILE   # mark FILE's strings reviewed: those whose text there
                                            # is the content's (import it first)
    python scripts/prose.py reviewed --only ID[,ID...]  # the same for strings by id or id prefix
    python scripts/prose.py import FILE     # write FILE's edited strings back into content/
        [--unstamped]                       # also apply entries with no fingerprint, by id
        [--dry-run]                         # report what import would do, write nothing
    python scripts/prose.py check           # the round trip changes nothing, and
                                            # content/prose.md and prose_act1.md are current

An act's slice (`--act N`, 174: Matt's Act 1 prose pass) is the same format cut to one act
and its way out: every text of act N's chain quests (`acts.json`: the act opening at or
before each in file order) and of its side quests (`beat` N.x), its one-off events (Act 1
unless `ONE_OFF_ACT` places one later), the names of acts N and N+1, the scenes opening
acts N and N+1 (the new game and the end of act N: slides, cards, the objective), and the
title, story and goal of the quest act N+1's scene takes its objective from (its modal shows
all three). A scene's slide
borrowing a story paragraph (`from`) has no text of its own, so that text shows once, under
its quest. A drafted string (`"draft": true` beside it) carries `draft` after its
fingerprint, in either file; import reads only the fingerprint.

`--only` (179) cuts an export to a prose pass's scope: it keeps the entries whose id equals or
starts with one of its values, a plain string prefix (`scenes:act2`, `events:qdeep_space_telescope`,
`events:qtrade.story`), given comma-separated or with `--only` again. With `--act` both apply.
A value matching no entry (in the act's slice, with `--act`) is an error naming it, and nothing
is written. It needs FILE, and refuses `content/prose.md` or an act slice as FILE, so it never
cuts one of those down. The entries
are in the same format, so the file imports back like any partial file.

**A text pass (502)** reads `export --unreviewed --compact FILE`, writes the lines it changes, and
only those, to a file of the same form (scripts/text_drafts.py writes it from the changed words alone) (no fingerprint guards it: an unchanged line of an old
export would put its old text back), brings that in with `import --unstamped` and, once Matt has judged the lines, marks them with `reviewed`. The ledger
of reviewed strings, scripts/text_ledger.json, holds each one's fingerprint and the version of
docs/text-rules.md it was reviewed under; a string absent from it or changed since is
unreviewed. When a rule is added, or changed so that reviewed text could break it, the sheet's
version goes up and `--unreviewed --rules N` gives the strings that rule covers which were
reviewed under an older version, with the unreviewed ones it covers. These exports, and any
`--compact` one, hold Acts 1 and 2 only unless `--all-acts` (what is later: scripts/text_sheet.py).

The compact form holds no empty string, fingerprint or screen heading, and no names unless
`--names`. A `[<file> .<field>]` line opens each file's strings, the field left off its ids when
all of them share it; each string is one line, `<id>: <text>` (`<id>:` alone empties it on import),
a paragraph break written ` ¶ ` and a panel break ` ¶ -- ¶ `. A `# ` line says where, when and how
often the strings under it show, up to the next one or the section's end, where their ids don't say so
(scripts/text_context.py; import skips it). An indented `# ` line is about the string above it: what its
card prints on its own (rule 13; from `hh-sim effect-lines`, and the rows' own numbers for commands and
buildings), or that Matt fixed its words (scripts/text_fixed.json), so it isn't to be changed:

    [panels .text]
    # header
    buildings.intro: Your buildings work by themselves, every day.
    [research .description]
    # a card
    dream_protocols: You learn to let your mind wander.
      # card prints: Opens Command Dream
    [events]
    # main quest 1.5, once a career
    qtrade.story: First paragraph. ¶ Second paragraph. ¶ -- ¶ A new panel's paragraph.

The file is grouped by screen; each string is a `### \\`<file>:<id>.<field>\\` <fp>` heading
with its text under it, as many lines as it holds (a quest's `story` and `payoff` are one text
each: panels split by a line holding only `--`, blank lines between a panel's paragraphs;
leading and trailing blank lines are dropped on import). `<fp>` is the
fingerprint of the string as the content held it at export: the first 8 hex of the sha256 of
its UTF-8 text. Import matches strings by id and accepts a partial file (only the entries being
changed): an id missing from the file leaves its string alone and is listed as not in the file;
an id the content no longer has, an entry without a fingerprint, and one whose fingerprint no
longer matches the content (the string changed since that export) are each reported and
skipped; `--unstamped` applies an entry without a fingerprint by id instead (text written
fresh, not edited from an export: 136's prose pass).

Import also reads the planner's form, with no heading and no fingerprint (so it needs
`--unstamped`), mixed freely with the export's:

    events:qbig_launch.goal: Make a full launch at 90% demand or more.

    events:qtrade.story
    First paragraph, on one line.
    --
    A new panel's first paragraph.
    Its second paragraph.

An id line at the start of a line, then `: ` and the whole text on that line; or the id alone,
then the text up to the next id line or heading: each non-blank line is a paragraph, a line of
only `--` a panel break (blank lines are ignored, so a paragraph is one line). An id line with
anything else after it (`id (first paragraph only)`) is a note, not text: reported and
skipped. Only strings whose text changed are rewritten, in place in the JSON text, so every
other byte (layout, escapes) stays as it was. Ids are never edited. Import never needs anyone
to read the prose: the fingerprint is the check that an edit was made against the current text.

Covered: names, titles, summaries, quest goals and rewards, one-off events' effects and
bodies, every quest's story and payoff, chain or side (one text each: panels split by a
`--` line, paragraphs by a blank line), descriptions,
reward descriptions, sub-objective labels, project reward texts and the messages the view
carries (`messages.json`: the run summary's line, the boredom phases' shared effect, the
last-copy Sell hover) and the scenes' own slide texts, card titles and names (`scenes.json`:
act scenes and big beats; a slide taking a quest story's paragraph has no text of its own;
a big beat is in no act's slice). One
text per purpose (Matt, 141): no field repeats another's text, so each is here once.
Silent events have no text and are left out. Every panel's intro and help line is here too
(`panels.json`, 242: `{name}` placeholders the client fills, each row's `vars`), and the help
cards' texts there (302: `resource_help.` and `term_help.` rows), and since 502 every hover,
notice and status sentence of the client. What is not here: one- and two-word labels and
developer text in `web/src` (a longer player sentence still there: `node scripts/ui-text.mjs list`
in `web/`), and the sentences the engine's view builds (`crates/hh-core/src/view`).

The strings themselves (scan, ids, slices, writing back) are text_strings.py; the forms, text_forms.py.
"""


import json
import sys
import textwrap
from pathlib import Path

import engine_text
import text_context
import text_sheet
from simbuild import build_sim
from text_forms import compact, export, is_compact, parse
from text_strings import (CONTENT, FILES, apply, fingerprint, in_act, only_matches, picker, read_all, rows_of, scan,
                          uncovered)

DEFAULT_OUT = CONTENT / 'prose.md'
# Act slices `export` (no FILE) and `check` keep current: act -> file.
SLICES = {1: CONTENT / 'prose_act1.md'}


def show(label, keys):
    """A count and the ids on wrapped lines, or nothing for none."""
    if not keys:
        return
    print(f'{label}: {len(keys)}')
    print(textwrap.fill(' '.join(keys), width=100, initial_indent='  ',
                        subsequent_indent='  ', break_on_hyphens=False))


def reviewed(texts, args):
    """Marks strings reviewed in the ledger: a FILE's whose text is the content's, or `--only`
    ids. Entries whose id left the content are dropped."""
    now = {key: value for stem in FILES for key, _, _, _, value, _, _ in scan(stem, texts[stem])}
    if len(args) == 2 and args[0] == '--only':
        ids = [i.strip() for i in args[1].split(',') if i.strip()]
        unmatched = [i for i in ids if not any(k.startswith(i) for k in now)]
        if unmatched or not ids:
            print(f'matches no string: {" ".join(unmatched) or "nothing given"}; nothing marked')
            return 1
        marked = [k for k, v in now.items() if v and only_matches(ids, k)]
    elif len(args) == 1 and not args[0].startswith('--'):
        try:
            entries = parse(Path(args[0]).read_text(encoding='utf-8'))
        except ValueError as e:
            print(f'{args[0]}: {e}; nothing marked')
            return 1
        marked = [k for k, (_, text) in entries.items() if text and now.get(k) == text]
        show("not marked, the content reads otherwise (import the file, or export again)",
             [k for k, (_, text) in entries.items() if text and now.get(k) != text])
    else:
        print('reviewed needs a FILE, or --only and ids')
        return 2
    ledger = text_sheet.read_ledger()
    gone = [k for k in ledger if k not in now]
    for k in gone:
        del ledger[k]
    version, _ = text_sheet.sheet()
    for k in marked:
        ledger[k] = [fingerprint(now[k]), version]
    text_sheet.write_ledger(ledger)
    print(f'{len(marked)} strings marked reviewed under rule sheet {version}; {len(ledger)} in the ledger'
          + (f'; {len(gone)} gone from content dropped' if gone else ''))
    return 0


def drop_gone(texts):
    """Drops from both ledgers the reviewed strings that are gone (from content, from the engine's source): one
    that came back in its old words would count as reviewed."""
    now = {key for stem in FILES for key, *_ in scan(stem, texts[stem])}
    for path, held in ((text_sheet.LEDGER, now), (text_sheet.ENGINE_LEDGER, engine_text.sentences())):
        ledger = text_sheet.read_ledger(path)
        gone = [k for k in ledger if k not in held]
        if gone:
            text_sheet.write_ledger({k: v for k, v in ledger.items() if k in held}, path)
            show(f'gone, dropped from {path.name}', gone)


def export_cmd(texts, args):
    """`prose.py export`: the tracked files, or what the flags pick to FILE."""
    act = None
    if '--act' in args:
        i = args.index('--act')
        if i + 1 >= len(args) or not args[i + 1].isdigit():
            print('--act needs an act number')
            return 2
        act = int(args[i + 1])
        del args[i:i + 2]
    only = []
    while '--only' in args:
        i = args.index('--only')
        values = args[i + 1].split(',') if i + 1 < len(args) else []
        values = [v.strip() for v in values if v.strip()]
        if not values or args[i + 1].startswith('--'):
            print('--only needs ids or id prefixes (comma-separated, or --only again)')
            return 2
        only += values
        del args[i:i + 2]
    rules = []
    if '--rules' in args:
        i = args.index('--rules')
        known = text_sheet.sheet()[1]
        rules = [int(n) for n in args[i + 1].split(',') if n.isdigit()] if i + 1 < len(args) else []
        if not rules or any(n not in known for n in rules):
            print(f'--rules needs rule numbers of docs/text-rules.md (1-{len(known)})')
            return 2
        del args[i:i + 2]
    flags = {f: f in args for f in ('--nonempty', '--unreviewed', '--compact', '--names', '--all-acts', '--no-effects')}
    args = [a for a in args if a not in flags]
    unknown = [a for a in args if a.startswith('--')]
    if unknown:
        print(f'export has no {" ".join(unknown)}')
        return 2
    nonempty = flags['--nonempty']
    picking = flags['--unreviewed'] or flags['--compact']
    if (rules and not flags['--unreviewed']) or ((flags['--names'] or flags['--all-acts']) and not picking):
        print('--rules goes with --unreviewed; --names and --all-acts with --unreviewed or --compact')
        return 2
    if flags['--no-effects'] and not flags['--compact']:
        print('--no-effects goes with --compact')
        return 2
    if len(args) > 1:
        print('export takes one FILE at most')
        return 2
    if only or nonempty or picking:
        flag = '--only' if only else '--nonempty' if nonempty else '--unreviewed' if flags['--unreviewed'] else '--compact'
        if not args:
            print(f'{flag} needs a FILE (it would cut content/prose.md down to its scope)')
            return 2
        guarded = [CONTENT / 'prose.md', *SLICES.values()]
        if any(Path(args[0]).resolve() == g.resolve() for g in guarded):
            print(f'{flag} never writes {args[0]}: it would cut that file down to its scope')
            return 2
        keep = in_act(texts, act) if act is not None else None
        keys = [key for stem in FILES for key, _, _, _, _, row, _ in scan(stem, texts[stem])
                if keep is None or keep(stem, key, row)]
        unmatched = [o for o in only if not any(k.startswith(o) for k in keys)]
        if unmatched:
            scope = f" in act {act}'s slice" if act is not None else ''
            for o in unmatched:
                print(f'--only {o} matches no entry{scope}')
            return 1
        path = Path(args[0])
        if picking:
            rows = rows_of(texts, picker(texts, flags['--unreviewed'], rules, flags['--names'] or not flags['--compact'],
                                         flags['--all-acts'], only, act))
            if flags['--compact']:
                exe, why = (None, '') if flags['--no-effects'] else build_sim()
                if exe is None and not flags['--no-effects']:
                    print(f'hh-sim build failed (--no-effects leaves out what the cards print): {why.splitlines()[-1:]}')
                    return 1
                body = compact(rows, text_context.contexts(texts), text_context.marks(texts, exe))
            else:
                body = export(texts, picked={k for k, _, _ in rows})
            path.write_text(body, encoding='utf-8', newline='\n')
            size = text_sheet.tokens(body)
            of = f' ({size - text_sheet.tokens(compact(rows)):,} of them the `# ` lines)' if flags['--compact'] else ''
            print(f'wrote {path}: {len(rows)} strings, about {size:,} tokens{of}')
            return 0
        path.write_text(export(texts, act, only, nonempty), encoding='utf-8', newline='\n')
        print(f'wrote {path}')
        return 0
    if args:
        outs = [(Path(args[0]), act)]
    elif act is not None:
        outs = [(SLICES.get(act, CONTENT / f'prose_act{act}.md'), act)]
    else:
        outs = [(DEFAULT_OUT, None)] + [(p, a) for a, p in SLICES.items()]
    for path, a in outs:
        path.write_text(export(texts, a), encoding='utf-8', newline='\n')
        print(f'wrote {path}')
    if not args and act is None:
        drop_gone(texts)
    return 0


def import_cmd(texts, args):
    """`prose.py import`: FILE's edited strings into content/."""
    unstamped_ok = '--unstamped' in args
    dry = '--dry-run' in args
    files = [a for a in args if a not in ('--unstamped', '--dry-run')]
    if len(files) != 1:
        print('import needs the edited file')
        return 2
    notes = []
    try:
        entries = parse(Path(files[0]).read_text(encoding='utf-8'), notes)
    except ValueError as e:
        print(f'{files[0]}: {e}; nothing imported')
        return 1
    new, gone, unstamped, stale, absent = apply(texts, entries, unstamped_ok)
    # A compact line's wrapped tail reads as an id of its own ("word: rest"): an id content
    # doesn't have refuses the whole file, before the first half is written.
    if not entries or (gone and is_compact(Path(files[0]).read_text(encoding='utf-8'))):
        print(f'{files[0]}: ' + (f'no such string in content: {" ".join(gone)} (a line broken in two?)' if gone
                                 else 'no strings read (is it an export, or the planner\'s form?)') + '; nothing imported')
        return 1
    for k, note in notes:
        print(f'skipped, a note after the id, not text (edit it by hand): {k} {note}')
    for k in gone:
        print(f'skipped, id gone from content: {k}')
    if unstamped_ok:
        was = {key: value for stem in FILES for key, _, _, _, value, _, _ in scan(stem, texts[stem])}
        moved = [k for k in unstamped if entries[k][1] != was[k]]
        show('changed by id, no fingerprint (--unstamped)', moved)
        ledger = text_sheet.read_ledger()
        show('of these, reviewed as they read until now (is the file older than the review?)',
             [k for k in moved if ledger.get(k, [None])[0] == fingerprint(was[k])])
    else:
        show('skipped, no fingerprint beside the id (re-export and edit that, or pass --unstamped)', unstamped)
    for k in stale:
        print(f'skipped, fingerprint no longer matches (the string changed since that export): {k}')
    # New since the export: ids in content now that the exported content/prose.md
    # (the file partial edits are cut from) doesn't carry.
    if DEFAULT_OUT.exists():
        exported = parse(DEFAULT_OUT.read_text(encoding='utf-8'))
        show('ids new since the export (not in content/prose.md: export again to edit them)',
             [k for k in absent if k not in exported])
    if absent:  # a count only: a partial import leaves hundreds
        print(f'{len(absent)} ids in content but not in this file (left as they are)')
    changed = [s for s in FILES if new[s] != texts[s]]
    for stem in changed:
        json.loads(new[stem])
        if not dry:
            (CONTENT / f'{stem}.json').write_text(new[stem], encoding='utf-8', newline='\n')
    skipped = len(gone) + (0 if unstamped_ok else len(unstamped)) + len(stale) + len(notes)
    did = 'files would change (--dry-run: nothing written)' if dry else 'files changed'
    print(f'{len(entries)} strings read, {skipped} skipped, {len(changed)} {did}: '
          f'{", ".join(changed) or "none"}')
    return 0


def check(texts):
    """`prose.py check`: every form reads back to the content it was written from, and the tracked exports are current."""
    missing = uncovered()
    if missing:
        print(f'content files with player-facing text not in SCREENS (add each): {missing}')
        return 1
    keys = [key for stem in FILES for key, *_ in scan(stem, texts[stem])]
    empty = [p for p in text_sheet.LATER if not any(k.startswith(p) for k in keys)]
    if empty:
        print(f'scripts/text_sheet.py LATER names no string: {empty}')
        return 1
    lost = [k for k in text_sheet.read_fixed() if k not in keys]
    if lost:
        print(f'scripts/text_fixed.json names no string: {lost}')
        return 1
    small = compact(rows_of(texts, picker(texts, all_acts=True)), text_context.contexts(texts), text_context.marks(texts))
    new, gone, _, _, _ = apply(texts, parse(small), unstamped_ok=True)
    bad = [s for s in FILES if new[s] != texts[s]] + gone
    if bad:
        print(f'compact round trip changed: {bad}')
        return 1
    md = export(texts)
    new, gone, unstamped, stale, absent = apply(texts, parse(md))
    bad = [s for s in FILES if new[s] != texts[s]] + gone + unstamped + stale + absent
    if bad:
        print(f'round trip changed: {bad}')
        return 1
    files = [(DEFAULT_OUT, md)]
    for act, path in SLICES.items():
        part = export(texts, act)
        new, gone, unstamped, stale, _ = apply(texts, parse(part))
        bad = [s for s in FILES if new[s] != texts[s]] + gone + unstamped + stale
        if bad:
            print(f'act {act} slice: round trip changed: {bad}')
            return 1
        files.append((path, part))
    for path, want in files:
        if not path.exists() or path.read_text(encoding='utf-8') != want:
            print(f'content/{path.name} is stale: run python scripts/prose.py export')
            return 1
    print('round trip clean; ' + ', '.join(f'content/{p.name}' for p, _ in files) + ' current')
    return 0


def main(argv):
    # A key list may hold characters a piped Windows console can't write.
    sys.stdout.reconfigure(encoding='utf-8')
    if not argv or argv[0] not in ('export', 'import', 'reviewed', 'check'):
        print(__doc__)
        return 2
    texts = read_all()
    if argv[0] == 'check':
        return check(texts)
    return {'export': export_cmd, 'import': import_cmd, 'reviewed': reviewed}[argv[0]](texts, argv[1:])


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
