"""The player-facing strings of `content/`: where each sits in its file, its id and fingerprint, which
act's slice or review holds it, and new texts written back in place. Imported by prose.py (the export
and import, whose docstring says what is covered), text_check.py, text_batches.py and text_drafts.py.
"""

import hashlib
import json

import text_sheet
from simbuild import ROOT

CONTENT = ROOT / 'content'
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
        'description', 'reward_description', 'label', 'text', 'choose'}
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
    chain_act = text_sheet.quest_acts(texts)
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
