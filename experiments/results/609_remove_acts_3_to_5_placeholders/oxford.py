"""609, P3: `python experiments/results/609_remove_acts_3_to_5_placeholders/oxford.py [code]`, from the root, prints
every "a, b and c" / "a, b or c" (no comma before the last and/or) in player-facing text: content/*.json string
values (not ids, `place` notes), and with `code` the string literals and
JSX text of web/src and hh-core. What it prints on 609's commit is no list."""
import glob
import json
import re
import sys

sys.stdout.reconfigure(encoding='utf8')
PAT = re.compile(r',\s(?:[^,.:;?!()"]|\.\d|\{[^}]*\}|\([^)]*\)){1,90}?\s(?:and|or)\s')
SKIP = {'place', 'id', 'why', 'image', 'picture', 'vars'}
n = 0


def show(where, s):
    global n
    s = re.sub(r'(?<=\d),(?=\d{3})', '', s)
    for m in PAT.finditer(s):
        a, b = max(0, m.start() - 70), min(len(s), m.end() + 30)
        n += 1
        sys.stdout.write(f'{where}@{m.end()}: ...{s[a:b]}\n'.replace('\n\n', ' // ').rstrip('\n') + '\n')


def walk(x, where):
    if isinstance(x, str):
        show(where, x)
    elif isinstance(x, list):
        for i, y in enumerate(x):
            walk(y, f'{where}.{y["id"] if isinstance(y, dict) and "id" in y else i}')
    elif isinstance(x, dict):
        for k, y in x.items():
            if k not in SKIP:
                walk(y, f'{where}.{k}')


for f in sorted(glob.glob('content/*.json')):
    walk(json.load(open(f, encoding='utf8')), f[8:-5])
if 'code' in sys.argv:
    for f in sorted(glob.glob('web/src/**/*.ts*', recursive=True)) + ['configs/battle.json'] + sorted(
            glob.glob('crates/hh-core/src/**/*.rs', recursive=True)):
        f = f.replace('\\', '/')
        if '/wasm/' in f or '/tests/' in f:
            continue
        text = re.sub(r'\\\n\s*', '', open(f, encoding='utf8').read())
        for i, l in enumerate(text.splitlines(), 1):
            if re.match(r'\s*(//|\*|/\*)', l):
                continue
            l = re.sub(r'\s//.*', '', l)
            for m in re.finditer(r'"([^"\\]|\\.)*"|\'([^\'\\]|\\.)*\'|`[^`]*`|>[^<>{}]+<', l):
                show(f'{f}:{i}', m.group(0))
print(n)
