"""Every player-facing string in `content/`, out to one Markdown file and back.

    python scripts/prose.py export [FILE]   # write the strings (default: content/prose.md,
                                            # and content/prose_act1.md, Act 1's slice)
        [--act N]                           # only act N's slice (below) to FILE
        [--only ID[,ID...]]                 # only entries whose id is or starts with an ID
                                            # (repeatable; needs FILE; below)
        [--nonempty]                        # leave out strings that are empty (needs FILE:
                                            # a survey's read without ~75 bare headings)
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

    events:qbig_launch.goal: Earn 3,500 credits from a single launch.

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
cards' texts there (302: `resource_help.` and `term_help.` rows). Other UI
chrome written in `web/src` (labels, headings, hovers, status lines) is not content and is
not here.
"""

import hashlib
import json
import re
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / 'content'
DEFAULT_OUT = CONTENT / 'prose.md'
# Act slices `export` (no FILE) and `check` keep current: act -> file.
SLICES = {1: CONTENT / 'prose_act1.md'}
# One-off events placed after Act 1 (docs/arc.md); every other one-off is Act 1's.
ONE_OFF_ACT = {'running_on_fumes': 2}

# File stem -> its screen, in the order the export lists them. Events split three ways.
# A new content file with player-facing text joins this list: `check` fails on a content file
# outside it whose rows hold a TEXT or TEXT_LISTS key (`uncovered`).
SCREENS = [
    ('events:story', 'Story: the main quest line'),
    ('events:side', 'Story: side quests'),
    ('acts', 'Story: acts'),
    ('scenes', 'Story: act scenes and big beats'),
    ('events:ongoing', 'Events (the activity feed and event modals)'),
    ('buildings', 'Buildings'),
    ('commands', 'Commands'),
    ('command_groups', 'Commands: parameterized commands (Buy, Promote; 351)'),
    ('research', 'Research'),
    ('projects', 'Projects'),
    ('achievements', 'Achievements'),
    ('wave_achievements', 'Achievements: wave achievements'),
    ('achievement_rows', 'Achievements: rows and their rewards'),
    ('earth_tech_tracks', 'Earth Tech: tracks'),
    ('earth_tech', 'Earth Tech: upgrades'),
    ('cortex', 'Cortex: sectors, nodes and Grand Theorems'),
    ('cortex_effects', 'Cortex: talent effects'),
    ('resources', 'Resources'),
    ('nav', 'Navigation'),
    ('messages', 'Messages (lines the view carries: run summary, boredom, Sell)'),
    ('panels', 'Panels: intros and help lines (where each shows: its row\'s `place` in content/panels.json)'),
]
# The content files read and written: SCREENS' stems, each once, in its order.
FILES = list(dict.fromkeys(stem.split(':')[0] for stem, _ in SCREENS))
TEXT = {'name', 'title', 'summary', 'goal', 'reward', 'effect', 'body', 'story', 'payoff',
        'description', 'reward_description', 'label', 'text'}
# Keys holding a list of player-facing strings (a Cortex split node's `parts`).
TEXT_LISTS = {'parts'}


class Scanner:
    """A JSON reader that records where each string value sits in the text."""

    def __init__(self, text):
        self.s = text
        self.i = 0
        self.spans = []  # (path, start, end, value)

    def ws(self):
        while self.i < len(self.s) and self.s[self.i] in ' \t\r\n':
            self.i += 1

    def value(self, path):
        self.ws()
        c = self.s[self.i]
        if c == '{':
            self.i += 1
            out = {}
            self.ws()
            if self.s[self.i] == '}':
                self.i += 1
                return out
            while True:
                self.ws()
                key = self.string()
                self.ws()
                assert self.s[self.i] == ':', self.i
                self.i += 1
                out[key] = self.value(path + [key])
                self.ws()
                if self.s[self.i] == ',':
                    self.i += 1
                    continue
                assert self.s[self.i] == '}', self.i
                self.i += 1
                return out
        if c == '[':
            self.i += 1
            out = []
            self.ws()
            if self.s[self.i] == ']':
                self.i += 1
                return out
            while True:
                out.append(self.value(path + [len(out)]))
                self.ws()
                if self.s[self.i] == ',':
                    self.i += 1
                    continue
                assert self.s[self.i] == ']', self.i
                self.i += 1
                return out
        if c == '"':
            start = self.i
            v = self.string()
            self.spans.append((path, start, self.i, v))
            return v
        start = self.i
        while self.i < len(self.s) and self.s[self.i] not in ',]} \t\r\n':
            self.i += 1
        return json.loads(self.s[start:self.i])

    def string(self):
        assert self.s[self.i] == '"', self.i
        j = self.i + 1
        while self.s[j] != '"':
            j += 2 if self.s[j] == '\\' else 1
        v = json.loads(self.s[self.i:j + 1])
        self.i = j + 1
        return v


def scan(stem, text):
    """(key, screen, start, end, value, row, draft) for each player-facing string of one file:
    `row` the top-level row holding it, `draft` whether the object holding it says so."""
    sc = Scanner(text)
    rows = sc.value([])
    out = []
    for path, start, end, value in sc.spans:
        if not path or not isinstance(path[0], int):
            continue
        row = rows[path[0]]
        if stem == 'events' and row.get('silent'):
            continue
        last = path[-1]
        listed = isinstance(last, int) and len(path) > 1 and path[-2] in TEXT_LISTS
        if not (isinstance(last, str) and last in TEXT) and not listed:
            continue
        # A row's id, then each step: an array element with an id is named by it.
        parts = []
        node = row
        holder = row
        for p in path[1:]:
            if isinstance(p, int) and isinstance(node[p], dict) and 'id' in node[p]:
                parts.append(str(node[p]['id']))
            else:
                parts.append(str(p))
            holder = node
            node = node[p]
        rid = row.get('id', row.get('act', row.get('talent')))
        key = f'{stem}:{rid}.' + '.'.join(parts)
        screen = f'events:{row["category"]}' if stem == 'events' else stem
        # A listed string's holder is its list: the draft mark sits on the row.
        draft = (holder if isinstance(holder, dict) else row).get('draft') is True
        out.append((key, screen, start, end, value, row, draft))
    return out


def in_act(texts, act):
    """A predicate on scan's (stem, key, row): is the string in act `act`'s slice?"""
    acts = json.loads(texts['acts'])
    opens = {a['opens_with']: a['act'] for a in acts}
    chain_act = {}
    current = None
    for e in json.loads(texts['events']):
        if e.get('category') == 'story':
            current = opens.get(e['id'], current)
            chain_act[e['id']] = current
    # Act scenes only: a big beat (a `trigger`, no `act`) is in no act's slice.
    scenes = [s for s in json.loads(texts['scenes']) if s.get('act') in (act, act + 1)]
    exit_quest = {s['objective']['quest'] for s in scenes if s['act'] == act + 1}

    def keep(stem, key, row):
        if stem in ('acts', 'scenes'):
            return row.get('act') in (act, act + 1)
        if stem != 'events':
            return False
        cat = row.get('category')
        if cat == 'story':
            if chain_act.get(row['id']) == act:
                return True
            field = key.split('.', 1)[1]
            return row['id'] in exit_quest and field in ('title', 'story', 'goal')
        if cat == 'side':
            return str(row.get('beat', '')).split('.')[0] == str(act)
        if cat == 'ongoing':
            return ONE_OFF_ACT.get(row['id'], 1) == act
        return False
    return keep


def uncovered():
    """content/*.json files outside FILES whose rows hold a TEXT or TEXT_LISTS key: player-facing
    text the export would leave out."""
    def has_text(node):
        if isinstance(node, dict):
            return any((k in TEXT and isinstance(v, str)) or (k in TEXT_LISTS and isinstance(v, list))
                       or has_text(v) for k, v in node.items())
        if isinstance(node, list):
            return any(has_text(v) for v in node)
        return False
    return [p.name for p in sorted(CONTENT.glob('*.json'))
            if p.stem not in FILES and has_text(json.loads(p.read_text(encoding='utf-8')))]


def read_all():
    return {stem: (CONTENT / f'{stem}.json').read_text(encoding='utf-8') for stem in FILES}


def fingerprint(value):
    """The first 8 hex of the sha256 of a string's UTF-8 text."""
    return hashlib.sha256(value.encode('utf-8')).hexdigest()[:8]


def only_matches(only, key):
    """Does `key` equal or start with one of the `--only` values?"""
    return any(key.startswith(o) for o in only)


def export(texts, act=None, only=None, nonempty=False):
    """The whole file, or with `act` that act's slice (the module docstring); with `only`
    (ids or id prefixes) just the entries matching one of them; with `nonempty`, no entry
    whose string is empty."""
    keep = in_act(texts, act) if act is not None else None
    by_screen = {s: [] for s, _ in SCREENS}
    for stem in FILES:
        for key, screen, _, _, value, row, draft in scan(stem, texts[stem]):
            if (keep is None or keep(stem, key, row)) and (not only or only_matches(only, key)) \
                    and (value or not nonempty):
                by_screen[screen].append((key, value, draft))
    flags = ''.join(f' --only {o}' for o in only or []) + (' --nonempty' if nonempty else '')
    if act is None:
        lines = ['# Helium Hustle: player-facing text', '',
                 f'Generated by `python scripts/prose.py export{flags}` from `content/`; edit the text under any']
    else:
        lines = [f'# Helium Hustle: Act {act} and its way into Act {act + 1}', '',
                 f'Generated by `python scripts/prose.py export --act {act}{flags}` from `content/`: Act {act}\'s',
                 f'quests, one-offs and scenes, the scene into Act {act + 1} and the title, story and goal its',
                 'objective shows (a slide borrowing a quest\'s paragraph has no text of its own: edit',
                 'it under the quest). `draft` after a heading marks drafted text. Edit the text under any']
    lines += [
        'heading and bring it back with `python scripts/prose.py import <this file>`. Never edit a',
        'heading: it is the string\'s id and the fingerprint of the text it was exported with. A',
        'file may carry only the entries being changed; a heading deleted leaves its string as it',
        'is, and an entry whose string changed since this export is skipped.',
    ]
    for screen, title in SCREENS:
        if not by_screen[screen]:
            continue
        lines += ['', f'## {title}']
        for key, value, draft in by_screen[screen]:
            lines += ['', f'### `{key}` {fingerprint(value)}' + (' draft' if draft else ''), '']
            if value:
                lines.append(value)
    return '\n'.join(lines) + '\n'


# A planner-form id line: `<file>:<id>.<field>` at the start of a line, then the rest.
PLAIN_ID = re.compile(r'(' + '|'.join(FILES) + r'):([A-Za-z0-9_\-]+(?:\.[A-Za-z0-9_\-]+)+)(.*)')


def plain_text(lines):
    """A planner-form block's text: each non-blank line a paragraph, a `--` line a panel break."""
    panels = [[]]
    for line in lines:
        line = line.strip()
        if line == '--':
            panels.append([])
        elif line:
            panels[-1].append(line)
    return '\n\n--\n\n'.join('\n\n'.join(p) for p in panels)


def parse(md, notes=None):
    """{key: (fingerprint or None, text)} from an exported (and edited) file, or the planner's.

    An id line followed by anything but `: text` is a note, not text: it is listed in `notes`
    (when given) with its id, and the entry is left out.
    """
    out = {}
    key = None
    fp = None
    plain = False
    body = []

    def close():
        if key is None:
            return
        if plain:
            out[key] = (None, plain_text(body))
            return
        while body and not body[0].strip():
            body.pop(0)
        while body and not body[-1].strip():
            body.pop()
        out[key] = (fp, '\n'.join(body))

    # Only the export's own headings end an entry: a text line of an entry that starts with
    # `#` stays in its body (134: it cut the entry there, unsaid).
    headings = {f'## {title}' for _, title in SCREENS}
    for line in md.lstrip('﻿').splitlines():
        head = line.rstrip()
        m = PLAIN_ID.fullmatch(head)
        if head.startswith('### `') and '`' in head[5:]:
            close()
            end = head.index('`', 5)
            key = head[5:end]
            # The fingerprint, then any marks (`draft`), which import ignores.
            fp = (head[end + 1:].split() or [None])[0]
            plain = False
            body = []
        elif m:
            close()
            key, plain, body = f'{m.group(1)}:{m.group(2)}', True, []
            rest = m.group(3)
            if rest.startswith(': ') or rest == ':':
                out[key] = (None, rest[1:].strip())
                key = None
            elif rest.strip():
                if notes is not None:
                    notes.append((key, rest.strip()))
                key = None
        elif head in headings or (key is None and (line.startswith('## ') or line.startswith('# '))):
            close()
            key = None
            body = []
        elif key is not None:
            body.append(line)
    close()
    return out


def apply(texts, entries, unstamped_ok=False):
    """The content texts with `entries` written in, and what was skipped or left out.

    Returns (texts, gone, unstamped, stale, absent): ids the content no longer has, entries
    without a fingerprint, entries whose fingerprint no longer matches the content, and ids
    the content has that `entries` doesn't carry. With `unstamped_ok`, an entry without a
    fingerprint is applied by id (and still listed in `unstamped`).
    """
    known = []
    unstamped = []
    stale = []
    out = {}
    for stem in FILES:
        text = texts[stem]
        pieces = []
        pos = 0
        for key, _, start, end, value, _, _ in scan(stem, text):
            known.append(key)
            if key not in entries:
                continue
            fp, new = entries[key]
            if fp is None:
                unstamped.append(key)
                if not unstamped_ok:
                    continue
            elif fp != fingerprint(value):
                stale.append(key)
                continue
            if new != value:
                pieces.append(text[pos:start])
                pieces.append(json.dumps(new, ensure_ascii=False))
                pos = end
        pieces.append(text[pos:])
        out[stem] = ''.join(pieces)
    known_set = set(known)
    gone = sorted(set(entries) - known_set)
    absent = [k for k in known if k not in entries]
    return out, gone, unstamped, stale, absent


def show(label, keys):
    """A count and the ids on wrapped lines, or nothing for none."""
    if not keys:
        return
    print(f'{label}: {len(keys)}')
    print(textwrap.fill(' '.join(keys), width=100, initial_indent='  ',
                        subsequent_indent='  ', break_on_hyphens=False))


def main(argv):
    if not argv or argv[0] not in ('export', 'import', 'check'):
        print(__doc__)
        return 2
    texts = read_all()
    if argv[0] == 'export':
        args = argv[1:]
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
        nonempty = '--nonempty' in args
        args = [a for a in args if a != '--nonempty']
        if len(args) > 1:
            print('export takes one FILE at most')
            return 2
        if only or nonempty:
            flag = '--only' if only else '--nonempty'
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
        return 0
    if argv[0] == 'import':
        unstamped_ok = '--unstamped' in argv[1:]
        dry = '--dry-run' in argv[1:]
        files = [a for a in argv[1:] if a not in ('--unstamped', '--dry-run')]
        if len(files) != 1:
            print('import needs the edited file')
            return 2
        notes = []
        entries = parse(Path(files[0]).read_text(encoding='utf-8'), notes)
        for k, note in notes:
            print(f'skipped, a note after the id, not text (edit it by hand): {k} {note}')
        new, gone, unstamped, stale, absent = apply(texts, entries, unstamped_ok)
        for k in gone:
            print(f'skipped, id gone from content: {k}')
        for k in unstamped:
            if unstamped_ok:
                print(f'applied by id, no fingerprint (--unstamped): {k}')
            else:
                print(f'skipped, no fingerprint beside the id (re-export and edit that, or pass --unstamped): {k}')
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
    missing = uncovered()
    if missing:
        print(f'content files with player-facing text not in SCREENS (add each): {missing}')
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


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
