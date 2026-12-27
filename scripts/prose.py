"""Every player-facing string in `content/`, out to one Markdown file and back.

    python scripts/prose.py export [FILE]   # write the strings (default: content/prose.md,
                                            # and content/prose_act1.md, Act 1's slice)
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
developer text in `web/src` (`node scripts/ui-text.mjs list` in `web/`), and the sentences the
engine's view builds (`crates/hh-core/src/view`).
"""

import hashlib
import json
import re
import sys
import textwrap
from pathlib import Path

import text_context
import text_sheet
from simbuild import build_sim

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
    ('panels', 'Panels: intros, help lines, hovers and notices (where each shows: its row\'s `place` in content/panels.json)'),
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


def export(texts, act=None, only=None, nonempty=False, picked=None):
    """The whole file, or with `act` that act's slice (the module docstring); with `only`
    (ids or id prefixes) just the entries matching one of them; with `nonempty`, no entry
    whose string is empty; with `picked`, only the ids in it."""
    keep = in_act(texts, act) if act is not None else None
    by_screen = {s: [] for s, _ in SCREENS}
    for stem in FILES:
        for key, screen, _, _, value, row, draft in scan(stem, texts[stem]):
            if (keep is None or keep(stem, key, row)) and (not only or only_matches(only, key)) \
                    and (value or not nonempty) and (picked is None or key in picked):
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


PARAGRAPH, PANEL = ' ¶ ', ' ¶ -- ¶ '


def rows_of(texts, keep=None):
    """(key, value, row) for each string `keep(key, value, row)` takes, in the export's order."""
    out = {s: [] for s, _ in SCREENS}
    for stem in FILES:
        for key, screen, _, _, value, row, _ in scan(stem, texts[stem]):
            if keep is None or keep(key, value, row):
                out[screen].append((key, value, row))
    return [r for s, _ in SCREENS for r in out[s]]


def picker(texts, unreviewed=False, rules=None, names=True, all_acts=False, only=None, act=None):
    """What rows_of keeps for `export`'s flags: Acts 1-2 unless `all_acts`; `unreviewed` the
    strings the ledger doesn't hold as they read now, or, with `rules` (numbers), those rules'
    strings that are unreviewed or were reviewed under an older sheet."""
    later = text_sheet.later_acts(texts)
    in_slice = in_act(texts, act) if act is not None else None
    version, sheet_rules = text_sheet.sheet()
    ledger = text_sheet.read_ledger() if unreviewed else {}
    asked = [(n, sheet_rules[n]) for n in rules or []]

    def keep(key, value, row):
        if not value or (not all_acts and later(key, row)) or (not names and text_sheet.kind(key) == 'names'):
            return False
        if in_slice is not None and not in_slice(key.split(':')[0], key, row):
            return False
        if only and not only_matches(only, key):
            return False
        if not unreviewed:
            return True
        seen = ledger.get(key)
        fresh = seen is None or seen[0] != fingerprint(value)
        if rules:
            covered = any(text_sheet.covers(k, key) and not (n == 25 and text_sheet.once_only(key)) for n, k in asked)
            return covered and (fresh or seen[1] < version)
        return fresh
    return keep


def compact(rows, context=None, marks=None):
    """The compact form (the module docstring) of (key, value, row)s, with `context`'s lines
    (`text_context.contexts`) over the strings and `marks`' (`text_context.marks`) under them when given."""
    lines = []
    i = 0
    while i < len(rows):
        stem = rows[i][0].split(':', 1)[0]
        block = []
        while i < len(rows) and rows[i][0].split(':', 1)[0] == stem:
            block.append((rows[i][0].split(':', 1)[1], rows[i][1], context(rows[i][0], rows[i][2]) if context else ''))
            i += 1
        fields = [k.rsplit('.', 1)[1] for k, _, _ in block]
        field = max(dict.fromkeys(fields), key=fields.count)
        # Left off only where every id shares it: a short id is never ambiguous.
        shared = len(block) > 1 and fields.count(field) == len(fields)
        lines.append(f'[{stem} .{field}]' if shared else f'[{stem}]')
        over = ''
        for k, v, where in block:
            if where != over:
                lines.append(f'# {where or "-"}')
                over = where
            text = v.replace('\n\n--\n\n', PANEL).replace('\n\n', PARAGRAPH)
            assert '\n' not in text, f'{stem}:{k}: a line break the compact form has no mark for'
            lines.append(f'{k.rsplit(".", 1)[0] if shared else k}: {text}')
            lines += [f'  # {m}' for m in marks(f'{stem}:{k}')] if marks else []
    return '\n'.join(lines) + '\n'


# A compact section's opening line, and a string's.
COMPACT_HEAD = re.compile(r'\[(' + '|'.join(FILES) + r')(?: \.(\w+))?\]')
COMPACT_ID = re.compile(r'([A-Za-z0-9_#\-]+(?:\.[A-Za-z0-9_#\-]+)*):(?: (.*\S))?')


def parse_compact(md):
    """{key: (None, text)} from the compact form; a line that is no string of it raises, so an
    edit that broke a line, or another form's lines in the file, is never swallowed."""
    out = {}
    stem = field = None
    for n, line in enumerate(md.lstrip('\ufeff').splitlines(), 1):
        line = line.strip()
        if not line or line.startswith('# '):
            continue
        head = COMPACT_HEAD.fullmatch(line)
        if head:
            stem, field = head.groups()
            continue
        m = COMPACT_ID.fullmatch(line)
        if not m or stem is None:
            raise ValueError(f'line {n} is no `<id>: <text>` of the compact form: {line[:80]}')
        key = f'{stem}:{m.group(1)}' + (f'.{field}' if field else '')
        if key in out:
            raise ValueError(f'line {n}: {key} a second time')
        out[key] = (None, '\n\n'.join(p.strip() for p in (m.group(2) or '').split('¶')))
    return out


def is_compact(md):
    """Does the file hold a compact section's opening line? Then all of it must be that form."""
    return any(COMPACT_HEAD.fullmatch(x.strip()) for x in md.lstrip('\ufeff').splitlines())


# A planner-form id line: `<file>:<id>.<field>` at the start of a line, then the rest.
PLAIN_ID = re.compile(r'(' + '|'.join(FILES) + r'):([A-Za-z0-9_#\-]+(?:\.[A-Za-z0-9_#\-]+)+)(.*)')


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
    (when given) with its id, and the entry is left out. A compact file goes to parse_compact.
    """
    if is_compact(md):
        return parse_compact(md)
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


def main(argv):
    if not argv or argv[0] not in ('export', 'import', 'reviewed', 'check'):
        print(__doc__)
        return 2
    texts = read_all()
    if argv[0] == 'reviewed':
        return reviewed(texts, argv[1:])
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
        return 0
    if argv[0] == 'import':
        unstamped_ok = '--unstamped' in argv[1:]
        dry = '--dry-run' in argv[1:]
        files = [a for a in argv[1:] if a not in ('--unstamped', '--dry-run')]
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


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
