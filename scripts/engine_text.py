"""The player's sentences the engine's own source builds (effect lines, a project's rewards, what a
locked thing waits on, bonus hovers), for a drafter to read: each template with its place in the
source and a real example.

    python scripts/engine_text.py FILE            write them to FILE and say how many
        [--no-examples]                           skip the examples (they need the test lanes' build
                                                  of hh-sim, which this makes, and a played career:
                                                  about a minute)
        [--all]                                   also list, on the terminal, the templates no
                                                  example was found for

Read only: nothing imports FILE. A change to one of these is made in the Rust source, where a test
may quote the old words (grep `crates/` and `web/src` for them), and a rebuild follows.

    [engine effects.rs]                           a file of crates/hh-core/src/view/ (or view.rs)
    # modifier_sentence                           the function or table the lines under it are in
    142: {} costs {p} {more}. => Buy Power costs 10% less.

A line is `<line number>: <template>`, a `{...}` where the code puts a name or a number, then ` => `
and a text the game showed with it. A template with no `{...}` is its own example. A second one on
the same source line is `142b`. scripts/text_drafts.py reads these ids as `engine:effects.rs:142`.

What is listed: string literals of three words or more (a `{...}` counts as one, and one must be
letters), and shorter ones with a `{...}` and a period, in the view's code, tests, panics and ids left
out. Other one- and two-word labels are not here, nor
the program editor's messages (crates/hh-core/src/program_text*, modules/programs) or the reasons an
action is refused (modules/). The examples come from `hh-sim view-texts` (three
skilled careers' views) and `hh-sim effect-lines`. `(not seen in play)` before one: the careers never
showed it, and it is the engine's words for a condition some quest or event has, which a page
would show only if that locked something. A template with neither says `(no example found)`: the careers
never came to it, or nothing in today's content shows it.
"""

import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import text_sheet
from simbuild import ROOT, build_sim

VIEW = ROOT / 'crates' / 'hh-core' / 'src'
UNSEEN = '(not seen in play)'
HOLE = re.compile(r'\{[^{}]*\}')
# What a literal follows when no player reads it.
CODE = re.compile(r'(?:\b(?:panic|unreachable|assert|assert_eq|assert_ne|debug_assert|todo|write_skip)!\(\s*(?:[^"]*,\s*)?'
                  r'|\.expect\(\s*|\bserde\([^)]*|\bdoc\s*=\s*|\bcfg\([^)]*)$')
# Functions whose words no player reads: a check's findings, a panic's.
DEVELOPER = {'unknown', 'serialize'}
ITEM = re.compile(r'^\s*(?:pub(?:\([^)]*\))? )?(?:const )?(?:fn|const|static) (\w+)')


def literals(src):
    """(line number, text, the code before it on its statement) of each string literal, comments
    skipped, an escaped line break joined as Rust does."""
    i, line = 0, 1
    n = len(src)
    while i < n:
        c = src[i]
        if src.startswith('//', i):
            i = src.find('\n', i)
            if i < 0:
                return
        elif src.startswith('/*', i):
            j = src.index('*/', i) + 2
            line += src.count('\n', i, j)
            i = j
        elif c == '"':
            j = i + 1
            while src[j] != '"':
                j += 2 if src[j] == '\\' else 1
            raw = src[i + 1:j]
            text = re.sub(r'\\\n\s*', '', raw)
            text = re.sub(r'\\u\{([0-9a-fA-F]+)\}', lambda m: chr(int(m.group(1), 16)), text)
            text = text.replace('\\n', '\n').replace('\\"', '"').replace("\\'", "'").replace('\\\\', '\\')
            yield line, text, src[max(0, i - 160):i]
            line += raw.count('\n')
            i = j + 1
        elif c == "'" and (m := re.match(r"'(?:\\.[^']*|[^'\\])'", src[i:i + 12])):
            i += m.end()  # a char; a lifetime has no closing quote
        else:
            line += c == '\n'
            i += 1


def is_sentence(text):
    """Three words or more, one of them letters, or a period after words and a hole."""
    bare = HOLE.sub(' ', text)
    words = re.findall(r"[A-Za-z][A-Za-z'’\-]*", bare)
    holes = len(HOLE.findall(text))
    return bool(words) and ' ' in text.strip() and (len(words) + holes >= 3 or (holes > 0 and text.endswith('.')))


def templates():
    """[(file, line, item, template)] in source order."""
    out = []
    for path in [VIEW / 'view.rs', *sorted((VIEW / 'view').glob('*.rs'))]:
        src = path.read_text(encoding='utf-8')
        # A file's tests are its last module.
        cut = re.search(r'^#\[cfg\(test\)\]\s*\nmod ', src, re.M)
        src = src[:cut.start()] if cut else src
        names, item = {}, ''
        for i, x in enumerate(src.split('\n'), 1):
            m = ITEM.match(x)
            item = m.group(1) if m else item
            names[i] = item
        for line, text, before in literals(src):
            if is_sentence(text) and not CODE.search(before) and names[line] not in DEVELOPER:
                out.append((path.name, line, names[line], text))
    return out


def pattern(template, fill):
    """A regex a text built from the template matches, `fill` what a hole takes."""
    parts = [re.escape(p) for p in HOLE.split(template.replace('{{', '\0').replace('}}', '\1'))]
    return fill.join(parts).replace('\0', r'\{').replace('\1', r'\}')


# What fills a hole holds no sentence's end, and no mark between two texts while one without is found.
FILLS = (r'(?:(?!\. | · |: ).)+?', r'(?:(?!\. ).)+?')


def example(template, whole):
    """The first of FILLS that finds one (`filled`)."""
    return next((x for x in (filled(pattern(template, f), whole) for f in FILLS) if x), None)


def filled(body, whole):
    """The shortest text that is the template filled in, else the shortest holding it, cut to
    the sentence; None with none. `whole` is the texts, a line each."""
    best = None
    # Whole, else a part of a longer text: from its start or a mark to a mark or its end.
    for pat in (rf'^{body}$', rf'(?:^|(?<= · )|(?<=\. )|(?<=: )|(?<= \()){body}(?=$| · |\. |\.$|, |\))', rf'(?<!\w){body}(?!\w)'):
        for m in re.finditer(pat, whole, re.M):
            if best is None or len(m.group(0).strip()) < len(best):
                best = m.group(0).strip()
        if best:
            return best
    return None


def shown_texts(exe):
    """(every text the game showed: `view-texts` and the effect lines; the words `view-texts` gives
    after its last heading, which no page showed)."""
    out, unseen = set(), set()
    for cmd in ('view-texts', 'effect-lines'):
        r = subprocess.run([str(exe), cmd], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')
        if r.returncode != 0:
            raise RuntimeError(f'hh-sim {cmd}: {r.stderr.strip()[:200]}')
        into = out
        for x in r.stdout.splitlines():
            if x.startswith('# words for a condition'):
                into = unseen
            x = re.sub(r'^  (?:line|text): ', '', x).strip()
            if x and not x.startswith('#'):
                into.add(x)
    return out, unseen


def render(found, examples=None):
    """The file (the module docstring): `examples` {template: text or None}, None without them."""
    lines, file, item = [], None, None
    seen = defaultdict(int)
    for name, line, where, text in found:
        if name != file:
            lines += [f'[engine {name}]']
            file, item = name, None
        if where != item:
            lines.append(f'# {where}')
            item = where
        seen[name, line] += 1
        n = seen[name, line]
        tid = f'{line}{"" if n == 1 else chr(ord("a") + n - 1)}'
        body = text.replace('\n', ' ¶ ')
        if examples is not None and HOLE.search(text):
            body += f' => {examples[text] or "(no example found)"}'
        lines.append(f'{tid}: {body}')
    return '\n'.join(lines) + '\n'


HEAD = re.compile(r'\[engine ([\w.]+)\]')


def read(md):
    """{`engine:<file>:<line>`: template} of a file `render` wrote; {} for any other."""
    out, name = {}, None
    for x in md.splitlines():
        head = HEAD.fullmatch(x.strip())
        if head:
            name = head.group(1)
        elif name and (m := re.fullmatch(r'(\d+[a-z]?): (.*)', x.strip())):
            out[f'engine:{name}:{m.group(1)}'] = m.group(2).split(' => ')[0]
    return out


def main(argv):
    sys.stdout.reconfigure(encoding='utf-8')
    args = [a for a in argv if a not in ('--no-examples', '--all')]
    if len(args) != 1 or args[0].startswith('-'):
        print(__doc__)
        return 0 if args in (['--help'], ['-h']) else 2
    found = templates()
    examples = None
    if '--no-examples' not in argv:
        exe, why = build_sim()
        if exe is None:
            print(f'hh-sim build failed: {why.splitlines()[-1:]}')
            return 1
        shown, unseen = ('\n'.join(sorted(x)) for x in shown_texts(exe))
        examples = {}
        for t in {t for *_, t in found if HOLE.search(t)}:
            other = example(t, unseen)
            examples[t] = example(t, shown) or (f'{UNSEEN} {other}' if other else None)
        missing = [(n, x, t) for n, x, _, t in found if HOLE.search(t) and not examples[t]]
        print(f'{len(examples) - len({t for *_, t in missing})} of {len(examples)} templates with a {{...}} have an example')
        if '--all' in argv:
            for n, x, t in missing:
                print(f'  {n}:{x}: {t}')
    body = render(found, examples)
    Path(args[0]).write_text(body, encoding='utf-8', newline='\n')
    print(f'wrote {args[0]}: {len(found)} sentences, about {text_sheet.tokens(body):,} tokens')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
