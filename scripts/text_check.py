"""Flags what a machine can judge of docs/text-rules.md in the strings of `content/` and the
engine's own sentences and two-word labels (scripts/engine_text.py): one `<id>: rule <N>: <what>` line a flag.

    python scripts/text_check.py                 strings new or changed since the branch left main
    python scripts/text_check.py --all           every string of Acts 1 and 2 (and any allowed flag
                                                 that no longer trips)
    python scripts/text_check.py --draft FILE    the strings of FILE (any form `prose.py import`
                                                 reads) as they would read once imported
        [--all-acts]                             Act 3 and later too
        [--no-effects]                           skip rule 13 (it runs `hh-sim effect-lines`, on the
                                                 test lanes' build)

Judged: 1 (the claim, the operation), 6 (a few stock asides), 7 (a company's words), 8 (Earth or
the world doing what people do), 10 (two "start to" in a sentence), 13 (a description's sentence
against its card's effect lines), 14 (the only AI), 15 (a fragment's opening), 17 (game words in
a story), 18 (our words for things, JARGON, and an item number in parentheses), 19 (except, unless),
20 (while something stands), 21 (British spellings), 22 (a text
or a sentence that nearly repeats another), 23 (traders), 24 (a page of a sentence or two), 25
(for the first time). An engine sentence is read as help text, one string at a time (not 13 or 22).
The others (2-5, 9, 11, 12, 16) and the rest of 18 need a reader. It prefers silence to a false flag: no flag does not mean a text follows a rule.

A flag Matt accepts goes in scripts/text_check.json: the string's id (an engine sentence's is `engine:` and
its text, since its line number moves), the rule and why. It is one
of `scripts/warning_checks.py`'s checks (kind `text`), on new and changed strings.
"""

import json
import re
import subprocess
import sys
from collections import defaultdict
from difflib import SequenceMatcher
from pathlib import Path

import engine_text
import prose
import text_sheet
from text_context import effect_lines
from simbuild import ROOT, build_sim

ALLOW = ROOT / 'scripts' / 'text_check.json'

# --- rules a pattern judges: rule -> (what it says, the pattern)
ACTS = ('ask|want|need|decide|watch|hear|know|think|believe|hail|send|pay|buy|learn|start|begin|notice|care|agree|'
        'offer|demand|expect|fear|hope|look|listen|build|fight|fund|call|say|tell|see|find|give|take|make|help|'
        'wonder|worry|trust|celebrate|argue|answer|respond|react|refuse|accept|vote|try|plan|prepare|remember|forget')
PATTERNS = [
    (1, 'the claim or the operation as a subject', re.compile(r'\b[Tt]he (?:claim|operation)\b(?!\'s)')),
    (6, 'a wry aside', re.compile(r'whether or not (?:they|you|it|he|she)\b|like it or not|if anyone asks|so to speak')),
    (7, "a company's words", re.compile(r'\b(?:[Ss]hareholders?|[Pp]ortfolio|[Rr]evenues?|[Pp]rofits?|bottom line)\b')),
    # Singular verbs only: "the yards on Earth build" names who acts.
    (8, 'names no one who acts', re.compile(
        r'(?<!\bon )(?<!\bfrom )(?<!\bof )(?<!\bto )(?<!\bfor )(?<!\baround )(?<!\band )(?<!\bin )(?<!\bnear )(?<!\bover )(?<!\bhow )'
        r"\b(?:Earth|[Tt]he world|[Hh]umanity) (?:\w+ly |also |now |still |never )?"
        r'(?:(?:' + ACTS + r")e?s|cares|does(?:n't| not) (?:" + ACTS + r')|has \w+ed)\b')),
    (10, 'two soft verbs in a sentence', re.compile(
        r'\b(?:start|begin)s? (?:to |\w+ing)[^.!?]*\b(?:start|begin)s? (?:to |\w+ing)|\b(?:start|begin)s? to (?:try|seem|begin|start)\b')),
    (14, 'HELIOS as the only AI', re.compile(r'\bthe only (?:AI|machine mind|artificial intelligence)\b')),
    (17, 'game words in a story', re.compile(
        r"\b(?:[Uu]nlock\w*|[Bb]onus\w*|[Cc]ooldown|[Mm]ultiplier|percent|[Qq]uests?|[Uu]pgrades?|[Tt]alent points?|science pays|per day)\b"
        r'|\d ?%|[+×]\d')),
    (19, 'an exception', re.compile(r'\b(?:except|unless|excluding|other than|apart from|not counting)\b')),
    (20, "a condition that can't change", re.compile(r'\b(?:while|as long as) (?:the|your) (?:\w+ ){1,3}stands\b')),
    (23, 'speculators by another name', re.compile(r'\b(?:[Tt]raders?|[Ii]nvestors?|market makers?)\b')),
    (25, '"for the first time"', re.compile(r'\b(?:for the first time|never before|first ever)\b', re.I)),
]
# Rule 18's part a pattern can judge, in every kind of text: words the code and docs use where the game
# says ideology, upgrade or talent, science sent, instruction; and an item number left in ("(258)"; a year
# isn't one).
JARGON = re.compile(r'\b(?:ax[ei]s|nodes?|funnels?|verb lines?)\b|\(#?(?!2[0-4]\d\d\))\d{2,}\)', re.I)
FRAGMENT = re.compile(r'(?:What|How much|How many|How long|The share of|The number of|The amount of)\b')
# A word that starts so, but for the exact words after it, is spelled the British way.
BRITISH = re.compile(
    r"\b(?:colour|favour|honour|labour|harbour|neighbour|behaviour|rumour|vapour|armour|endeavour|flavour|humour|"
    r"defence|offence|licence|centre|metre|kilometre|litre|theatre|fibre|calibre|programme|analys(?:e|ed|es|ing)\b|"
    r"catalys(?:e|ed|es|ing)\b|paralys(?:e|ed|es|ing)\b|grey|whilst|amongst|towards|afterwards|learnt|spelt|dreamt|"
    r"fulfil\b|fulfils|skilful|aluminium|manoeuv|artefact|ageing|storey|sceptic|plough|cheque|mould|tyre|"
    r"(?:travel|model|cancel|label|signal|fuel|channel|level|marshal|total|tunnel)l(?:ed|ing|er)|"
    r"(?:organ|real|recogn|optim|stabil|neutral|util|priorit|minim|maxim|synchron|mobil|colon|critic|summar|emphas|"
    r"special|general|author|capital|character|normal|final|memor|modern|energ|econom|industrial)is(?:e|ed|es|ing|ation)\b"
    r")\w*", re.I)

STOP = set('a an the of to and or in on at for by with from as is are be it its your you this that each every one'.split())


def sentences(text):
    """A text's sentences, page and paragraph breaks ending one."""
    return [s.strip() for part in re.split(r'\n+(?:--\n+)?', text) for s in re.split(r'(?<=[.!?])\s+', part) if s.strip()]


def plain(text):
    return re.sub(r"[^a-z0-9{} ]", '', text.lower().replace('-', ' ')).split()


def stems(text):
    """A sentence's content words, endings off."""
    out = set()
    for w in re.findall(r'[a-z]+|\d+(?:\.\d+)?', text.lower().replace("'s", '')):
        if w not in STOP:
            out.add(re.sub(r'(?:ing|ed|es|s|e)$', '', w) if len(w) > 4 else w)
    return out


def shown(text, m):
    a, b = max(0, m.start() - 25), min(len(text), m.end() + 25)
    return ('…' if a else '') + text[a:b].replace('\n', ' ').strip() + ('…' if b < len(text) else '')


def by_pattern(key, text, rules):
    """(rule, what) of each pattern rule that covers the string."""
    for n, what, pat in PATTERNS:
        # "The first time" is true in what shows once.
        if text_sheet.covers(rules[n], key) and not (n == 25 and text_sheet.once_only(key)):
            m = pat.search(text)
            if m:
                yield n, f'{what}: "{shown(text, m)}"'
    m = JARGON.search(re.sub(r'\{[^{}]*\}', lambda h: '_' * len(h.group(0)), text))  # not a {axis} to fill
    if m:
        yield 18, f'our word, not the player\'s: "{shown(text, m)}"'
    if text_sheet.covers(rules[21], key):
        m = BRITISH.search(text)
        if m:
            yield 21, f'a British spelling: "{m.group(0)}"'
    if text_sheet.covers(rules[15], key):
        for s in sentences(text):
            # A heading ("What they do", "What built it so far:") is no sentence to fix.
            if FRAGMENT.match(s) and not s.endswith(('?', ':')) and len(s.split()) > 4:
                yield 15, f'a fragment\'s opening: "{s[:60]}"'
                break
    if text_sheet.covers(rules[24], key) and '\n--\n' in text:
        for page in re.split(r'\n+--\n+', text):
            if len(sentences(page)) <= 2 and len(page.split()) < 30:
                yield 24, f'a page of a sentence or two: "{page.strip()[:50]}…"'


def template(a, b):
    """Two texts that differ only by what fills the same place or two (Buy Ice, Buy Regolith)."""
    ops = [o for o in SequenceMatcher(None, a, b, autojunk=False).get_opcodes() if o[0] != 'equal']
    return 0 < len(ops) <= 2 and all(o[0] == 'replace' and max(o[2] - o[1], o[4] - o[3]) <= 2 for o in ops)


def repeats(strings, wanted, rules):
    """(id, rule 22, what): each wanted text that is, or nearly is, another's, or holds a long
    sentence another file or panel has too. One flag a string, naming the closest."""
    known = [(k, v) for k, v in strings.items() if text_sheet.covers(rules[22], k)]
    words = [(k, plain(v)) for k, v in known]
    words = [(k, w, set(w)) for k, w in words if len(w) >= 8]
    group = lambda k: k.split('.')[0] if k.startswith('panels:') else k.split(':')[0]
    holds = defaultdict(list)
    for k, v in known:
        for s in {' '.join(plain(s)) for s in sentences(v)}:
            if len(s.split()) >= 8:
                holds[s].append(k)
    order = {k: i for i, (k, _) in enumerate(known)}
    for k, w, bag in words:
        if k not in wanted:
            continue
        best = None
        for j, x, other in words:
            # A pair is flagged once: on its later string, unless only the earlier is wanted.
            if j == k or (j in wanted and order[j] > order[k]) or len(bag & other) / len(bag | other) < 0.6:
                continue
            same = w == x
            if not same and group(k) == group(j) and template(w, x):
                continue
            r = SequenceMatcher(None, w, x, autojunk=False).ratio()
            if r >= 0.85 and (best is None or r > best[0]):
                best = (r, j)
        if best:
            yield k, 22, f'{"repeats" if best[0] == 1 else "nearly repeats"} {best[1]}'
            continue
        for s, ks in holds.items():
            others = [j for j in ks if j != k and group(j) != group(k) and not (j in wanted and order[j] > order[k])]
            if k in ks and others:
                yield k, 22, f'shares a sentence with {others[0]}: "{s[:50]}"'
                break


def repeated_effects(strings, wanted, lines, rules):
    """(id, rule 13, what): a description's sentence most of whose words one of its card's
    lines has."""
    for k in wanted:
        if not k.endswith('.description') or not text_sheet.covers(rules[13], k):
            continue
        for s in sentences(strings[k]):
            a = stems(s)
            hit = next((x for x in lines.get(k.removesuffix('.description'), [])
                        if len(a) >= 3 and len(a & stems(x)) / len(a) >= 0.6), None)
            if hit:
                yield k, 13, f'"{s[:60]}" against the card\'s "{hit[:60]}"'
                break


def flags(strings, wanted, lines=None):
    """[(id, rule, what)] for the `wanted` ids of `strings` ({id: text}), in the strings' order."""
    _, rules = text_sheet.sheet()
    out = [(k, n, what) for k in wanted for n, what in by_pattern(k, strings[k], rules)]
    out += repeats(strings, set(wanted), rules)
    if lines is not None:
        out += repeated_effects(strings, wanted, lines, rules)
    order = {k: i for i, k in enumerate(strings)}
    return sorted(out, key=lambda f: (order[f[0]], f[1]))


def git(*args):
    return subprocess.run(['git', *args], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')


def base_commit():
    """Where the branch left main, None if git can't say."""
    r = git('merge-base', 'HEAD', 'main')
    return r.stdout.strip() if r.returncode == 0 else None


def engine_flags(scope):
    """([(id, rule, what)], how many were read, {id: the id it is allowed by}) for the engine's sentences and
    two-word labels: every one, or with scope `changed` those the source didn't hold when the branch left main."""
    _, rules = text_sheet.sheet()
    found = engine_text.read(engine_text.render(engine_text.templates(keep=engine_text.is_label)))
    if scope == 'changed':
        base = base_commit()

        def then(path):
            r = git('show', f'{base}:{path.relative_to(ROOT).as_posix()}')
            return r.stdout if r.returncode == 0 else ''
        old = set(engine_text.read(engine_text.render(engine_text.templates(then, engine_text.is_label))).values()) if base else set()
        found = {k: t for k, t in found.items() if t not in old}
    out = [(k, n, what) for k, t in found.items() for n, what in by_pattern(k, t, rules)]
    return out, len(found), {k: f'engine:{t}' for k, t in found.items()}


def allowed():
    """{(id, rule)} of scripts/text_check.json."""
    return {(e['id'], e['rule']) for e in json.loads(ALLOW.read_text(encoding='utf-8'))}


def since_main(texts):
    """The ids of strings new or changed since the branch left main (all of them if git can't
    say, or a content file is new)."""
    base = base_commit()
    out = []
    for stem in prose.FILES:
        was = {}
        if base:
            r = git('show', f'{base}:content/{stem}.json')
            if r.returncode == 0:
                was = {k: v for k, _, _, _, v, _, _ in prose.scan(stem, r.stdout)}
        out += [k for k, _, _, _, v, _, _ in prose.scan(stem, texts[stem]) if was.get(k) != v]
    return set(out)


def check(exe=None, scope='changed', all_acts=False, draft=None):
    """(the flags not allowed, how many strings were read, the allowed flags that didn't trip)."""
    texts = prose.read_all()
    if draft is not None:
        entries = prose.parse(Path(draft).read_text(encoding='utf-8'))
        if not entries:
            print(f'{draft}: no strings read')
        texts, gone, *_ = prose.apply(texts, {k: (None, t) for k, (_, t) in entries.items()}, unstamped_ok=True)
        for k in gone:
            print(f'{k}: no such string in content')
    # Every string is there to be repeated; Act 3 and later isn't wanted unless asked for.
    strings = {k: v for k, v, _ in prose.rows_of(texts, prose.picker(texts, all_acts=True))}
    wanted = [k for k, _, _ in prose.rows_of(texts, prose.picker(texts, all_acts=all_acts))]
    if draft is not None:
        wanted = [k for k in wanted if k in entries]
    elif scope == 'changed':
        changed = since_main(texts)
        wanted = [k for k in wanted if k in changed]
    found = flags(strings, wanted, effect_lines(exe) if exe and wanted else None)
    ok, read, name = allowed(), len(wanted), {}
    if draft is None:
        more, n, name = engine_flags(scope)
        found, read = found + more, read + n
    stale = sorted(ok - {(name.get(k, k), n) for k, n, _ in found} - ({(k, n) for k, n in ok if n == 13} if exe is None else set()))
    return [f for f in found if (name.get(f[0], f[0]), f[1]) not in ok], read, stale if scope == 'all' else []


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    args = list(argv)
    draft = None
    if '--draft' in args:
        i = args.index('--draft')
        draft = args[i + 1] if i + 1 < len(args) else ''
        del args[i:i + 2]
    if [a for a in args if a not in ('--all', '--all-acts', '--no-effects')] or draft == '':
        print(__doc__)
        return 2
    exe = None
    if '--no-effects' not in args:
        exe, why = build_sim()
        if exe is None:
            print(f'hh-sim build failed: {why.splitlines()[-1:]}')
            return 1
    try:
        found, read, stale = check(exe, 'all' if '--all' in args else 'changed', '--all-acts' in args, draft)
    except (ValueError, FileNotFoundError) as e:  # a draft that is no file, or no form prose.py reads
        print(f'{draft}: {e}')
        return 1
    for k, n, what in found:
        print(f'{k}: rule {n}: {what}')
    for k, n in stale:
        print(f'{k}: rule {n}: allowed in scripts/text_check.json, but nothing trips (remove it)')
    print(f'{len(found)} flags on {read} strings')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
