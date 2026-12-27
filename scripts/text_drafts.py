"""Drafts of a text pass: changed words in; `drafts.md` for Matt and the import file out.

    python scripts/text_drafts.py EDITS [EDITS...] --read BATCH [BATCH...] --out DIR
        [--refuse N[,N...]]      leave these numbers out of the files the import reads

BATCH is what the drafter read: a `prose.py export --compact` file, or `engine_text.py`'s. EDITS holds
only the words that change, so a long text is never typed again:

    # Buildings and research                  a heading of drafts.md, one table under it
    [panels .text]                            the section the ids below are from, as in the batch
    @ buildings.intro | Buildings, header     one string: its id, then a plain name for Matt
    - by themselves, every day                the words to replace (found once in the text)
    + every day                               the new ones; `+` alone cuts them
    - ...                                     more pairs, if need be
    = Rule 18                                 why, in a few words
    @ a_help b_help c_help | Instruction hovers      several ids: one pattern, one row, each id changed
    - Hover to *.                             `*`: any words of one sentence, kept where the new line has `*`
    + This line *.
    ! It pays on the day it leaves            `!` for `=`: a fact fix, listed first in its table
    @ line.not_yet | A line's hover
    + You have no pad for this.               `+` with no `-`: the whole text is new; alone, it is emptied
    = Unclear
    @ x.y | A kept line
    - the words in question                   `?`: no change; a question for Matt, under *Your call*
    ? Rule 19: an exception, but a real one

An id may carry its file (`commands:idle.description`) in place of a section line; an engine sentence
is `engine:effects.rs:142`, or `142` under `[engine effects.rs]`. A paragraph break is ` ¶ `, as in the batch.

Written to DIR:
  drafts.md      tables of number, where, old, new and why: only the sentences that change
  new_texts.md   the whole new texts, for `prose.py import --unstamped`
  by_hand.md     the new texts no import can write: the engine's sentences (edited in
                 crates/hh-core/src/view), an emptied `panels` line (its row and the client's use go) and
                 a line that drops a {placeholder} (its row's `vars` drops it too)
  ids.md         each number's ids, and the ids read and kept

Every old piece is checked against today's text (an engine sentence against the source's), every id
against the batches and scripts/text_fixed.json (Matt's own words take no edit), and nothing is written if one fails. A new text that replaces the whole of several
strings needs them to read alike. After Matt's verdict: run it again with `--refuse` and the numbers he
turned down, import new_texts.md and put in by_hand.md's, then `prose.py reviewed new_texts.md`,
`prose.py reviewed --only` with by_hand.md's `panels` ids, and `prose.py reviewed BATCH` for each batch: the
first two mark the changed lines, the last the kept and refused ones; `engine_text.py reviewed` marks the
engine's. The whole run, step by step: docs/text-pass.md.
"""

import re
import sys
from difflib import SequenceMatcher
from pathlib import Path

import engine_text
import prose
import text_sheet
from text_check import sentences

ENGINE = re.compile(r'\[engine ([\w.]+)\]')
HOLE = re.compile(r'\{\w*[^{}]*\}')


class Bad(Exception):
    pass


def split_text(text):
    """A text in the edits' form: one line."""
    return text.replace('\n\n--\n\n', prose.PANEL).replace('\n\n', prose.PARAGRAPH)


def whole_text(line):
    """And back."""
    return '\n\n'.join(p.strip() for p in line.split('¶')).strip()


def read_batches(paths):
    """{id: text} of what was read, in order; a string that reads otherwise in content now fails."""
    now = {k: v for k, v, _ in prose.rows_of(prose.read_all())}
    now.update(engine_text.read(engine_text.render(engine_text.templates())))
    out = {}
    for p in paths:
        md = Path(p).read_text(encoding='utf-8')
        got = engine_text.read(md) or {k: t for k, (_, t) in prose.parse(md).items()}
        if not got:
            raise Bad(f'{p}: no strings read')
        for k, t in got.items():
            if now.get(k) != t:
                raise Bad(f'{p}: {k} reads otherwise now: export the batch again')
            out[k] = t
    return out


def parse_edits(path):
    """[{group, ids, name, pairs, why, kind}] of an edits file, `kind` one of fact, edit, ask."""
    out, group, stem, field = [], '', None, None
    cur = None
    for n, raw in enumerate(Path(path).read_text(encoding='utf-8').splitlines(), 1):
        line = raw.strip()
        at = f'{path}:{n}'
        if not line:
            continue
        mark, rest = line[0], line[1:].strip()
        head, engine = prose.COMPACT_HEAD.fullmatch(line), ENGINE.fullmatch(line)
        if head:
            stem, field = head.groups()
        elif engine:
            stem, field = f'engine:{engine.group(1)}', None
        elif mark == '#':
            group = rest
        elif mark == '@':
            ids, _, name = rest.partition('|')
            full = []
            for i in ids.split():
                if re.match(r'[a-z_]+:', i):
                    full.append(i)
                elif stem is None:
                    raise Bad(f'{at}: {i} names no file, and no section line is above it')
                else:
                    full.append(f'{stem}:{i}' + (f'.{field}' if field else ''))
            if not full or not name.strip():
                raise Bad(f'{at}: an `@` line is `@ <id> ... | <name>`')
            cur = {'at': at, 'group': group, 'ids': full, 'name': name.strip(), 'pairs': [], 'why': '', 'kind': 'edit'}
            out.append(cur)
        elif cur is None:
            raise Bad(f'{at}: no `@` line above it')
        elif cur['why']:
            raise Bad(f'{at}: after its reason, a string\'s lines are done')
        elif mark == '-':
            cur['pairs'].append([rest, None])
        elif mark == '+':
            if cur['pairs'] and cur['pairs'][-1][1] is None:
                cur['pairs'][-1][1] = rest
            elif cur['pairs']:
                raise Bad(f'{at}: a `+` with no `-` above it')
            else:
                cur['pairs'].append([None, rest])
        elif mark in '=!?':
            cur['why'], cur['kind'] = rest, {'=': 'edit', '!': 'fact', '?': 'ask'}[mark]
        else:
            raise Bad(f'{at}: no line of this form: {line[:60]}')
    for e in out:
        if not e['why']:
            raise Bad(f'{e["at"]}: no reason (`=`, `!` or `?`)')
        if e['kind'] == 'ask' and any(new is not None for _, new in e['pairs']):
            raise Bad(f'{e["at"]}: a question changes nothing')
        if e['kind'] != 'ask' and (not e['pairs'] or any(new is None for _, new in e['pairs'])):
            raise Bad(f'{e["at"]}: a `-` with no `+`, or no change')
    return out


# What a `*` may cover: nothing past a sentence's end or a paragraph's.
WITHIN = r'(?:(?!¶|(?<!Dr)[.!?](?: |$)).)+'


def replaced(text, old, new):
    """`text` with `old` (`*`: any words of a sentence) as `new`; None unless it is there exactly once."""
    parts = old.split('*')
    if len(parts) == 1:
        return text.replace(old, new) if text.count(old) == 1 else None
    pat = f'({WITHIN}?)'.join(re.escape(p) for p in parts)
    if parts[-1] == '':  # an open end takes the rest of the sentence, its period too
        pat = pat[:-len(f'({WITHIN}?)')] + rf'({WITHIN}[.!?]?)'
    if parts[0] == '':  # an open start, all of it from the sentence's first word
        pat = r'(?:^|(?<=[.!?] )|(?<=¶ ))' + pat
    # Every place it could start, one inside another too.
    found = [re.compile(pat).match(text, m.start()) for m in re.finditer(f'(?={pat})', text)]
    if len(found) != 1 or new.count('*') > len(parts) - 1:
        return None
    m, kept = found[0], iter(found[0].groups())
    return text[:m.start()] + re.sub(r'\*', lambda _: next(kept), new) + text[m.end():]


def tidy(line):
    """A cut's leftovers: doubled spaces, an empty paragraph, an empty page."""
    out = []
    for p in (p.strip() for p in re.sub(r' {2,}', ' ', line).split('¶')):
        if p and not (p == '--' and (not out or out[-1] == '--')):
            out.append(p)
    if out and out[-1] == '--':
        out.pop()
    return prose.PARAGRAPH.join(out)


def edited(e, texts):
    """[(id, old line, new line)] of an entry, checked."""
    out = []
    fixed = text_sheet.read_fixed()
    for i in e['ids']:
        if i not in texts:
            raise Bad(f'{e["at"]}: {i} is in no batch read')
        if i in fixed and e['kind'] != 'ask':
            raise Bad(f'{e["at"]}: {i} is in Matt\'s own words ({fixed[i]}): ask him with `?`')
        if e['pairs'] and e['pairs'][0][0] is None and texts[i] != texts[e['ids'][0]]:
            raise Bad(f'{e["at"]}: {i} reads otherwise than {e["ids"][0]}: a whole new text takes its own `@`')
        old = new = split_text(texts[i])
        for a, b in e['pairs']:
            if e['kind'] == 'ask':
                if a not in old:
                    raise Bad(f'{e["at"]}: {i} has no "{a[:60]}"')
                continue
            new = b if a is None else replaced(new, a, b)
            if new is None:
                raise Bad(f'{e["at"]}: {i} does not hold "{a[:60]}" exactly once')
        new = tidy(new) if new != old else new
        if e['kind'] != 'ask' and new == old:
            raise Bad(f'{e["at"]}: {i} is unchanged')
        extra = set(HOLE.findall(new)) - set(HOLE.findall(old))
        if extra:
            raise Bad(f'{e["at"]}: {i} has no {", ".join(sorted(extra))} to fill')
        out.append((i, old, new))
    return out


def marked(line):
    """A text's sentences, the break after one kept at its end."""
    out = []
    for p in (p.strip() for p in line.split('¶')):
        if out:
            out[-1] += ' ¶'
        if p == '--' and out:
            out[-1] += ' --'
        else:
            out += sentences(p)
    return out


def changed(old, new):
    """The sentences that differ, old and new, ` … ` between those apart. One whose break alone
    differs shows it."""
    a, b = marked(old), marked(new)
    olds, news = [], []
    for op, i, j, k, m in SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op != 'equal':
            olds.append(' '.join(a[i:j]))
            news.append(' '.join(b[k:m]))
    return ' … '.join(x for x in olds if x), ' … '.join(x for x in news if x)


def cell(text):
    return text.replace('|', '\\|')


def by_hand(i, old, new):
    """Why no import writes the string, or ''."""
    if i.startswith('engine:'):
        return 'edit the source'
    if i.startswith('panels:'):
        if not new:
            return 'an empty panel line does not load: remove its row and its use in web/src'
        gone = sorted(set(HOLE.findall(old)) - set(HOLE.findall(new)))
        if gone:
            return f'its row\'s `vars` lose {", ".join(gone)}'
    return ''


def build(entries, texts, refuse):
    """{file name: its text}."""
    n = 0
    taken = {}
    tables, asks, hand, imports, ids = {}, [], [], [], []
    # Fact fixes first in their table; the rest as written.
    order = sorted((e for e in entries if e['kind'] != 'ask'), key=lambda e: e['kind'] != 'fact')
    groups = list(dict.fromkeys(e['group'] for e in entries))
    for g in groups:
        for e in [e for e in order if e['group'] == g]:
            n += 1
            rows = edited(e, texts)
            for i, old, new in rows:
                if i in taken:
                    raise Bad(f'{e["at"]}: {i} is changed twice (number {taken[i]})')
                taken[i] = n
                if n in refuse:
                    continue
                why = by_hand(i, old, new)
                if why:
                    hand.append(f'{n}. `{i}` ({why})\n   - Old: {old}\n   - New: {new or "(cut)"}')
                if not why:
                    imports.append((i, new))
            old, new = changed(*rows[0][1:])
            where = e['name'] + (f' ({len(rows)} lines alike: ' + ', '.join(f'`{i}`' for i, *_ in rows) + ')' if len(rows) > 1 else '')
            why = ('**Fact.** ' if e['kind'] == 'fact' else '') + e['why']
            tables.setdefault(g, []).append(
                f'| {n} | {cell(where)} | {cell(old) or "(nothing)"} | {cell(new) or "(cut)"} | {cell(why)} |')
            ids.append(f'{n}. ' + ' '.join(i for i, *_ in rows))
    for e in entries:
        if e['kind'] == 'ask':
            edited(e, texts)
            words = ' … '.join(f'"{a}"' for a, _ in e['pairs']) or ' / '.join(f'"{split_text(texts[i])}"' for i in e['ids'])
            asks.append(f'- **{e["name"]}:** {words} {e["why"]}')
    if refuse - set(range(1, n + 1)):
        raise Bad(f'--refuse: there are {n} numbers')
    md = ['# Text drafts', '',
          f'{n} changes to accept or refuse by number; nothing here is in the game. Only the sentences that change',
          'are shown. Rule numbers are those of docs/text-rules.md.', '']
    for g in groups:
        if g in tables:
            md += [f'## {g or "Strings"}', '', '| # | Where | Old | New | Why |', '| ---: | --- | --- | --- | --- |', *tables[g], '']
    if asks:
        md += ['## Your call', '', 'Kept as they are, though a rule may apply.', '', *asks, '']
    kept = [i for i in texts if i not in taken]
    lines, section = [], None
    for i, new in imports:
        stem, rest = i.split(':', 1)
        if stem != section:
            lines.append(f'[{stem}]')
            section = stem
        lines.append(f'{rest}: {new}'.rstrip())
    out = {'drafts.md': '\n'.join(md), 'new_texts.md': '\n'.join(lines) + '\n' if lines else '',
           'by_hand.md': '# New texts to put in by hand\n\n' + '\n'.join(hand) + '\n' if hand else '',
           'ids.md': '\n'.join(['# Ids', '', '## Changed, by number', '', *ids, '', f'## Kept ({len(kept)})', '',
                                ' '.join(kept)]) + '\n'}
    print(f'{len(texts)} strings read, {len(taken)} changed in {n} numbers, {len(kept)} kept, {len(asks)} questions; '
          f'{len(imports)} to import, {len(hand)} by hand' + (f'; {len(refuse)} refused' if refuse else ''))
    return out


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    args = {'edits': [], '--read': [], '--out': [], '--refuse': []}
    where = 'edits'
    for a in argv:
        if a in args and a != 'edits':
            where = a
        elif a.startswith('--'):
            print(__doc__)
            return 0 if a == '--help' else 2
        else:
            args[where].append(a)
    if not args['edits'] or not args['--read'] or len(args['--out']) != 1:
        print(__doc__)
        return 2
    try:
        refuse = {int(x) for a in args['--refuse'] for x in a.split(',') if x.strip()}
        texts = read_batches(args['--read'])
        files = build([e for p in args['edits'] for e in parse_edits(p)], texts, refuse)
    except (Bad, ValueError, FileNotFoundError) as e:
        print(f'{e}; nothing written')
        return 1
    out = Path(args['--out'][0])
    out.mkdir(parents=True, exist_ok=True)
    for name, text in files.items():
        if text:
            (out / name).write_text(text, encoding='utf-8', newline='\n')
            print(f'wrote {out / name}')
        else:
            (out / name).unlink(missing_ok=True)  # an earlier run's
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
