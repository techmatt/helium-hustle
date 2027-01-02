"""The context line `prose.py export --compact` puts over a string: where it shows, when, and
whether it repeats, in a few words; and the marks under one: what its card prints, and that its
words are Matt's. Imported, not run.

It comes from the content itself: a quest's act, beat and `once`, a scene's trigger, a panel
string's `place`, a project's scope. What the string's id or its section's heading says already is
left out (`Cortex, ` over a `cortex.` id, "header, after the title" over an `.intro`). A file whose
rows say nothing of where they show has one line for all of them, in PLAIN; a file in neither has
none.
"""

import json
import re
import subprocess
from collections import defaultdict

import text_sheet
from simbuild import ROOT

# Files whose every string shows alike: the one line over the section.
PLAIN = {
    'commands': "a command's card, in Commands and All instructions",
    'cortex_effects': "a talent's hover card: what one rank does",
    'cortex': "the names of a split talent's halves",
    'earth_tech': "a node's hover card",
    'achievement_rows': "beside the row: its reward, for the career",
}
FIELDS = {
    'earth_tech_tracks:lever.text': "the track's card: what each node reached adds",
    'earth_tech_tracks:description': "the track's card, under its name",
    'messages:forced_retirement': "run summary: why the run ended",
    'messages:retired': "run summary: why the run ended",
    'messages:act1_end': "run summary: why the run ended",
    'messages:last_unsellable': "Buildings, the Sell button's hover",
    'messages:gardens_rising': "the Meditation Garden's card and Dream's relief hover, below 100%",
    'messages:gardens_falling': "the Meditation Garden's card and Dream's relief hover, below 100%",
    'messages:gardens_steady': "the Meditation Garden's card and Dream's relief hover, below 100%",
}
# A panels.json group whose id already names its screen in other words than its rows' `place` does.
ALIAS = {
    'cortex_tip': "Cortex, a talent's hover card", 'arrival': 'Arrival battle', 'battle': 'Battle summary',
    'atlas': "Adversaries, ATLAS's card", 'editor': 'Programs, Text', 'variables': 'Programs, Variables',
    'speculators': "Adversaries, the speculators' card", 'line': 'Programs', 'gutter': 'Programs', 'library': 'Programs',
    'activity': 'Recent Activity',
}
FLAGS = {'act2': 'in Act 2', 'later_timeline': 'in timeline 2', 'ships_opened': 'once Earth Tech has opened a warship class', 'atlas_met': 'once ATLAS is met',
         'retired_in_act2': 'at the first retirement within Act 2'}


def flag_words(flag):
    """When a side quest opened by this flag opens."""
    if flag not in FLAGS:
        raise SystemExit(f"scripts/text_context.py: no words for the trigger flag {flag!r}: add a row to FLAGS")
    return FLAGS[flag]


SCOPES = {'timeline':"a card; bought again each timeline", 'forever': "a card; bought once a career"}


def words(node):
    """A trigger or condition in its own words: its type, then its values ("boredom phase 2")."""
    out = []
    for k, v in node.items():
        if isinstance(v, (str, int)) and not isinstance(v, bool):
            out.append(str(v).replace('_', ' '))
        elif isinstance(v, list):
            out += [words(x) for x in v if isinstance(x, dict)]
    return ' '.join(out)


def span(name, r):
    """`{"from": 1, "to": 1}` of falls: "fall 1"; with no `to`, "falls 2 on"."""
    a, b = r['from'], r.get('to')
    if b == a:
        return f'{name} {a}'
    if a == 1 and b is None:
        return ''  # any
    return f'{name}s {a} on' if b is None else f'{name}s {a}-{b}'


def moment(t):
    """A big beat's trigger: "year 2140, timeline 1"."""
    unit = {'waves': 'scout wave', 'kills': 'scout kill', 'falls': 'fall', 'timelines': 'timeline'}
    out = [f'year {t["year"]}'] if 'year' in t else []
    out += [span(unit[k], t[k]) for k in ('waves', 'kills', 'falls', 'timelines') if k in t]
    out = [x for x in out if x]
    if not out:
        out = [t['on'].replace('_', ' ')]
    # These two play once a career (docs/rules/scouts.md, atlas.md); the timelines named say how
    # often another does.
    if t.get('once') or t['on'] in ('atlas_met', 'scout_kills'):
        out.append('once a career')
    return ', '.join(out)


def quests(texts):
    """{event id: its context}."""
    acts = text_sheet.quest_acts(texts)
    out, act, n = {}, None, 0
    beats = {}
    events = json.loads(texts['events'])
    for e in events:
        if e.get('category') == 'story':
            act, n = acts[e['id']], (n + 1 if acts[e['id']] == act else 1)
            beats[e['id']] = f'{act}.{n}'
    for e in events:
        cat = e.get('category')
        if cat == 'story':
            out[e['id']] = f'main quest {beats[e["id"]]}, once a career'
        elif cat == 'side':
            t = e['trigger']
            since = f'after {beats.get(t["quest"], t["quest"])}' if 'quest' in t else f'opens {flag_words(t["flag"])}'
            out[e['id']] = f'side quest {e["beat"]}, once a career, {since}'
        else:
            when = e['trigger'] if e['condition']['type'] == 'immediate' else e['condition']
            out[e['id']] = f'event, {"once a career" if e.get("once") else "each run"}: {words(when)}'
    return out


def place(pid, text):
    """A panel string's `place`, less what its id says."""
    text = re.sub(r' \(\d+: [^()]*\)$', '', text)  # an item's note on where it was before
    head, _, rest = text.partition(', ')
    group = pid.split('.')[0].replace('_', ' ')
    alias = ALIAS.get(pid.split('.')[0])
    if rest and re.sub(r' (panel|view)$', '', head).lower() == group:
        text = rest
    elif alias and re.match(re.escape(alias) + '[,:] ', text):
        text = text[len(alias) + 2:]
    if group in ('resource help', 'term help'):
        # Its id names what is hovered; its `place` may say when, and for a label on which screen.
        more = re.search(r' ((?:while|once) .*)$' if group == 'resource help' else r' \(([^()]*)\)$', text)
        return 'help card, on hover' + (f': {more.group(1)}' if more else '')
    if text == 'header, after the title':
        return 'header'
    if re.fullmatch('All instructions: the card beside .* when hovered', text):
        return "All instructions: an instruction's hover card"
    return text.replace('keyboard shortcuts', 'shortcuts')


def contexts(texts):
    """A function of (key, row): the string's context, '' where there is none to give."""
    quest = quests(texts)

    def of(key, row):
        stem, rest = key.split(':', 1)
        if stem == 'events':
            return quest[row['id']]
        if stem == 'scenes':
            if 'trigger' in row:
                return f'scene: {moment(row["trigger"])}'
            return f'scene opening Act {row["act"]}, once a career'
        if stem == 'panels':
            return place(row['id'], row['place'])
        if stem == 'projects':
            return "a finished ship's popup, again each timeline" if rest.endswith('.story') else SCOPES[row['scope']]
        if stem == 'messages':
            return FIELDS[f'messages:{row["id"]}']
        if stem == 'earth_tech_tracks':
            return FIELDS.get(f'{stem}:{rest.split(".", 1)[1]}', '')
        if stem == 'cortex' and rest.endswith('.choose'):
            return 'after "is waiting for you to choose", in the left column'
        if stem == 'cortex' and '.parts.' not in rest:
            return ''  # a talent's own name
        return PLAIN.get(stem, '')
    return of


def effect_lines(exe):
    """{card id: its effect lines} from `hh-sim effect-lines` (projects, research, Earth Tech,
    talents, wave achievements)."""
    r = subprocess.run([str(exe), 'effect-lines'], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')
    if r.returncode != 0:
        raise RuntimeError(f'hh-sim effect-lines: {r.stderr.strip()[:200]}')
    cards, key = defaultdict(list), None
    for line in r.stdout.splitlines():
        if line.startswith('  line: '):
            cards[key].append(line[8:])
        elif line and not line.startswith((' ', '#')):
            key = line.strip()
    return cards


def row_lines(texts):
    """The same for commands and buildings, which `effect-lines` leaves out: the row's own numbers,
    before any bonus. A command's effect is named by its kind (`does dream`), a building's in its row's
    words (`store energy 50`), not in the card's."""
    names = {r['id']: r['name'] for r in json.loads(texts['resources'])}
    listed = lambda d, sign: [f'{sign}{v} {names.get(k, k)}' for k, v in d.items()]
    out = {}
    for c in json.loads(texts['commands']):
        parts = listed(c['costs'], '-') + listed(c['produces'], '+')
        if float(c['boredom']):
            parts.append(f'{float(c["boredom"]):+g} Boredom')
        if c['effect']:
            parts.append(f'does {c["effect"]["type"].replace("_", " ")}')
        out[f'commands:{c["id"]}'] = [f'each run: {", ".join(parts)}'] if parts else []
    for b in json.loads(texts['buildings']):
        parts = listed(b['produces'], '+') + listed(b['upkeep'], '-')
        out[f'buildings:{b["id"]}'] = [f'price: {", ".join(listed(b["cost"], ""))}'] + \
            ([f'a day: {", ".join(parts)}'] if parts else []) + \
            [' '.join(str(v) for v in e.values()).replace('_', ' ') for e in b['effects']]
    return out


def marks(texts, exe=None):
    """A function of a string's key: the lines `prose.compact` puts under it. What the card prints
    needs `exe`, the test lanes' hh-sim."""
    fixed = text_sheet.read_fixed()
    cards = {**row_lines(texts), **effect_lines(exe)} if exe else {}

    def of(key):
        out = [f"FIXED, Matt's words, leave as is: {fixed[key]}"] if key in fixed else []
        if exe and key.endswith('.description'):
            lines = cards.get(key.removesuffix('.description'), [])
            out += [f'card prints: {" | ".join(lines)}'] if lines else []
        return out
    return of
