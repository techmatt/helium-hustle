"""345: default play unchanged against main. Runs main's copy (out/baseline/d392452) and this
branch's release hh-sim on the same careers and compares: timelines --json (skilled, the
generalist through Act 2) with the branch's added fields dropped, and handsfree text
(--reference: the generalist plays on; and the shipped set) with wall times dropped."""
import json, re, subprocess, sys
sys.stdout.reconfigure(encoding='utf-8')
ROOT = r'C:/Code/helium-hustle-worktrees/helium-hustle/345_cleanup'
MAIN = (ROOT + '/out/baseline/d392452', ROOT + '/out/baseline/d392452/hh-sim.exe')
HERE = (ROOT, ROOT + '/target/release/hh-sim.exe')
SEEDS = [int(s) for s in (sys.argv[1] if len(sys.argv) > 1 else '1,2').split(',')]
TL = sys.argv[2] if len(sys.argv) > 2 else '3'

def run(side, args):
    cwd, exe = side
    r = subprocess.run([exe, *args], cwd=cwd, capture_output=True, text=True, encoding='utf-8')
    if r.returncode != 0:
        raise SystemExit(f'{exe} {args}: {r.stderr[:500]}')
    return r.stdout

def strip(o):
    """Drops what the branch added (345) and the wall clock."""
    if isinstance(o, dict):
        o = {k: strip(v) for k, v in o.items() if k not in ('records', 'wall_s')}
        if 'ratio' in o and 'fingerprint' in o:
            o.pop('strength', None)
        return o
    if isinstance(o, list):
        return [strip(x) for x in o]
    return o

bad = 0
for s in SEEDS:
    args = ['timelines', '--seed', str(s), '--timelines', TL, '--player', 'skilled', '--json']
    a, b = strip(json.loads(run(MAIN, args))), strip(json.loads(run(HERE, args)))
    falls = len(a.get('falls', []))
    same = a == b
    bad += not same
    print(f'timelines skilled seed {s}: {falls} falls, {"same" if same else "DIFFERENT"}')
    for kind, extra in (('reference', ['--reference']), ('set', [])):
        args = ['handsfree', '--seed', str(s), '--timelines', TL, *extra]
        norm = lambda t: re.sub(r'[\d.]+ ?s\b', 'T', t)
        a, b = norm(run(MAIN, args)), norm(run(HERE, args))
        same = a == b
        bad += not same
        print(f'handsfree {kind} seed {s}: {"same" if same else "DIFFERENT"}')
        if not same:
            for x, y in zip(a.splitlines(), b.splitlines()):
                if x != y:
                    print('  main:', x[:200]); print('  here:', y[:200]); break
print('ALL SAME' if bad == 0 else f'{bad} DIFFERENT')
