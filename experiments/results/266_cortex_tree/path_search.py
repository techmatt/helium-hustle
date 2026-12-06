"""Cortex path search (266): sector orders for the generalist's path, read on
`hh-sim timelines --timelines 3` over seeds 1-3. Rewrites cases.rs's path per variant,
rebuilds, runs, restores the original. Writes out/266_cortex_tree/search.md."""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
CASES = os.path.join(ROOT, 'crates', 'hh-sim', 'src', 'agents', 'generalist', 'cases.rs')
OUT = os.path.join(ROOT, 'out', '266_cortex_tree')
orig = open(CASES, encoding='utf-8').read()
m = re.search(r'Case::Cortex \{ path: &\[(.*?)\], why', orig, re.S)
cur = re.findall(r'"([^"]+)"', m.group(1))
SECTORS = ['serenity', 'logistics', 'logic', 'rhetoric', 'vigilance']


def by_order(order):
    path = []
    for s in order:
        path += [n for n in cur if n.startswith(s + '-')]
    path += [n for n in cur if n.startswith('bridge-')]
    return path


VARIANTS = {
    'current (Logic spine, Serenity, Logistics, Rhetoric, Vigilance, sides, bridges)': cur,
    'logic, serenity, logistics, rhetoric, vigilance (whole sectors)': by_order(['logic', 'serenity', 'logistics', 'rhetoric', 'vigilance']),
    'vigilance, logistics, logic, serenity, rhetoric': by_order(['vigilance', 'logistics', 'logic', 'serenity', 'rhetoric']),
    'logistics, logic, vigilance, serenity, rhetoric': by_order(['logistics', 'logic', 'vigilance', 'serenity', 'rhetoric']),
    'rhetoric, logic, logistics, serenity, vigilance': by_order(['rhetoric', 'logic', 'logistics', 'serenity', 'vigilance']),
}
env = dict(os.environ)
env.pop('CARGO_TARGET_DIR', None)
rows = []
try:
    for name, path in VARIANTS.items():
        assert sorted(path) == sorted(cur), name
        body = ', '.join(f'"{n}"' for n in path)
        open(CASES, 'w', encoding='utf-8', newline='\n').write(orig[:m.start(1)] + body + orig[m.end(1):])
        b = subprocess.run(['cargo', 'build', '-q', '--release', '-j', '6', '-p', 'hh-sim'], cwd=ROOT, env=env,
                           capture_output=True, text=True)
        if b.returncode:
            sys.exit(b.stderr)
        for seed in (1, 2, 3):
            o = subprocess.run([os.path.join(ROOT, 'target', 'release', 'hh-sim.exe'), 'timelines', '--timelines', '3',
                                '--player', 'skilled', '--seed', str(seed)], cwd=ROOT, capture_output=True, text=True,
                               encoding='utf-8').stdout
            strength = [int(x) for x in re.findall(r'strength (\d+)', o)]
            made = [int(x) for x in re.findall(r'earth tech made (\d+) of', o)]
            pts = [int(x) for x in re.findall(r'at most (\d+) points spent', o)]
            ins = [float(x) for x in re.findall(r'cortex: Insight ([\d.]+) at the fall', o)]
            rows.append((name, seed, strength, made, pts, ins))
            print(name, seed, strength, made, pts, flush=True)
finally:
    open(CASES, 'w', encoding='utf-8', newline='\n').write(orig)

with open(os.path.join(OUT, 'search.md'), 'w', encoding='utf-8', newline='\n') as f:
    f.write('# Cortex path search (266): skilled, `timelines --timelines 3`, seeds 1-3\n\n')
    f.write('| Path | Seed | Fleet strength at each arrival | Earth Tech made | Most points spent | Insight at the fall |\n|---|---|---|---|---|---|\n')
    for name, seed, s, mk, p, i in rows:
        f.write(f'| {name} | {seed} | {s} | {mk} | {p} | {[round(x) for x in i]} |\n')
    f.write('\n| Path | Mean strength, timelines 2-3 | Mean Earth Tech made, timelines 2-3 |\n|---|---|---|\n')
    for name in VARIANTS:
        rs = [r for r in rows if r[0] == name]
        st = [x for r in rs for x in r[2][1:]]
        mk = [x for r in rs for x in r[3][1:]]
        f.write(f'| {name} | {sum(st) / max(1, len(st)):.0f} | {sum(mk) / max(1, len(mk)):.0f} |\n')
print('SEARCH DONE')
