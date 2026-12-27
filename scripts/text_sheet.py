"""What the text tools (`prose.py`, `text_check.py`) know of docs/text-rules.md and the strings:
the sheet's version and which kinds of text each rule covers (read from the page itself), a
string's kind, whether it belongs to Act 3 or later, the ledgers of reviewed strings and the strings
whose words are Matt's own.

A string's kind: `story`, `card`, `help`, `terse` or `names` (the page's *Which text a rule
covers*), from its content file and field.

The ledger, scripts/text_ledger.json, holds one line per reviewed string: its id, the
fingerprint of the text last reviewed and the sheet version it was reviewed under. A string
that isn't in it, or whose text has changed since, is unreviewed. The engine's own sentences have
theirs, scripts/text_ledger_engine.json: the sentence's text (its `{...}` as in the source) and the sheet
version, so a line that moves in the source stays reviewed and one reworded doesn't.

scripts/text_fixed.json holds the strings Matt worded himself, id and why: the compact export marks
them and scripts/text_drafts.py refuses an edit to one.
"""

import json
import re

from simbuild import ROOT

SHEET = ROOT / 'docs' / 'text-rules.md'
LEDGER = ROOT / 'scripts' / 'text_ledger.json'
ENGINE_LEDGER = ROOT / 'scripts' / 'text_ledger_engine.json'
FIXED = ROOT / 'scripts' / 'text_fixed.json'

NAMES = {'name', 'title'}
STORY = {'story', 'payoff', 'summary', 'body'}
TERSE_FILES = {'cortex_effects', 'earth_tech_tracks', 'projects', 'cortex'}  # their `text` and `parts`
TERSE_PREFIXES = ('panels:menu.key_', 'panels:retirement.carries_')

# Act 3 and later, by id prefix: what no field of the row says. The quests, side quests, acts
# and scenes say it themselves (`later_acts`). A prefix that matches nothing fails
# `prose.py check`.
LATER = (
    'buildings:tachyon_condenser.', 'buildings:neodymium_mine.', 'buildings:dyson_foundry.',
    'projects:dyson_sphere.',
    'resources:tachyon.', 'resources:neodymium.', 'resources:dyson_material.',
    'nav:vault.', 'nav:dyson.',
    'panels:vault.', 'panels:dyson.', 'panels:earth_tech.after_victory.', 'panels:activity.victory.',
    'panels:timeline.super_next.', 'panels:timeline.spent_vault.',
)


def sheet():
    """(version, {rule number: set of kinds}) as docs/text-rules.md states them."""
    text = SHEET.read_text(encoding='utf-8')
    version = int(re.search(r'^Sheet version: (\d+)$', text, re.M).group(1))
    rules = {}
    for n, kinds in re.findall(r'^\*\*(\d+)\. [^*]+\*\* \(([^)]+)\)', text, re.M):
        ks = {k.strip() for k in kinds.split(',')}
        if 'all' in ks:
            ks = (ks - {'all'}) | {'story', 'card', 'help'}
        rules[int(n)] = ks
    headed = [int(n) for n in re.findall(r'^\*\*(\d+)\. ', text, re.M)]
    assert headed == list(range(1, len(headed) + 1)) and set(headed) == set(rules), 'docs/text-rules.md: rule headings'
    return version, rules


def kind(key):
    """A string's kind, from its id (`<file>:<row>.<field>`)."""
    stem, rest = key.split(':', 1)
    field = rest.split('.')[-1]
    if field in NAMES:
        return 'names'
    if stem == 'events':
        return 'story' if field in STORY else 'terse' if field == 'label' else 'card'
    if stem == 'scenes':
        return 'story'
    if key.startswith(TERSE_PREFIXES) or field == 'reward_description':
        return 'terse'
    if stem in TERSE_FILES and field != 'description':
        return 'terse'
    return 'card' if field == 'description' else 'help'


def covers(kinds, key):
    """Does a rule covering `kinds` cover this string?"""
    return kind(key) in kinds or ('payoff' in kinds and key.endswith('.payoff'))


def once_only(key):
    """Does rule 25 leave the string? A scene or a main quest shows once a career."""
    return key.startswith('scenes:') or main_quest(key)


def main_quest(key):
    """Is the string a main quest's? One shows once a career, so rule 25 leaves it."""
    global _MAIN
    if _MAIN is None:
        events = json.loads((ROOT / 'content' / 'events.json').read_text(encoding='utf-8'))
        _MAIN = {e['id'] for e in events if e.get('category') == 'story'}
    stem, rest = key.split(':', 1)
    return stem == 'events' and rest.split('.')[0] in _MAIN


_MAIN = None


def quest_acts(texts):
    """{main quest's id: its act}: acts.json's act opening at or before it (None before the first)."""
    opens = {a['opens_with']: a['act'] for a in json.loads(texts['acts'])}
    acts, current = {}, None
    for e in json.loads(texts['events']):
        if e.get('category') == 'story':
            current = opens.get(e['id'], current)
            acts[e['id']] = current
    return acts


def later_acts(texts):
    """A predicate on (key, row): does the string belong to Act 3 or later? A quest by its act
    (acts.json: the act opening at or before it), a side quest by its beat, an act by its
    number. The scene into Act 3 is Act 2's ending (its slides; Matt, #18604)."""
    act_of = quest_acts(texts)

    def later(key, row):
        stem = key.split(':', 1)[0]
        if stem == 'events':
            if row.get('category') == 'side':
                return int(str(row['beat']).split('.')[0]) >= 3
            return act_of.get(row['id'], 1) >= 3
        if stem == 'acts':
            return row['act'] >= 3
        if stem == 'scenes':
            return (row.get('act') or 1) >= 4 or key.startswith('scenes:act3.objective.')
        return key.startswith(LATER)
    return later


def read_fixed():
    """{id: why} of the strings Matt worded himself."""
    return {f['id']: f['why'] for f in json.loads(FIXED.read_text(encoding='utf-8'))}


def read_ledger(path=LEDGER):
    """{id: [fingerprint, sheet version]}, or ENGINE_LEDGER's {sentence: sheet version}."""
    return json.loads(path.read_text(encoding='utf-8'))


def write_ledger(ledger, path=LEDGER):
    """One line a string, ids in order, so a pass's diff is the strings it reviewed."""
    lines = [f'  {json.dumps(k, ensure_ascii=False)}: {json.dumps(ledger[k])}' for k in sorted(ledger)]
    path.write_text('{\n' + ',\n'.join(lines) + '\n}\n', encoding='utf-8', newline='\n')


def tokens(text):
    """An estimate of the tokens `text` costs a model to read: a word is a token, plus one more
    for each further 7 letters or digits in it, and each punctuation mark, symbol or line break is one. No tokenizer
    is installed; the estimate is for comparing sizes and planning batches."""
    n = 0
    for m in re.finditer(r'[A-Za-z]+|\d+|\n+|[^\sA-Za-z\d]', text):
        w = m.group(0)
        n += 1 + (len(w) - 1) // (3 if w[0].isdigit() else 7) if w[0].isalnum() else 1
    return n
