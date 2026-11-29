"""Speculator count and pools at career ticks, for one binary (run from its root).

    python counts.py <root> <exe> <agent> <seed> <ticks,..> [--set k=v]...
"""
import re
import subprocess
import sys

root, exe, agent, seed, ticks = sys.argv[1:6]
extra = sys.argv[6:]
for t in ticks.split(','):
    out = subprocess.run([exe, 'trace', '--agents', agent, '--seeds', '1', '--first-seed', seed,
                          '--retirements', '20', '--at', t, *extra], cwd=root,
                         capture_output=True, text=True).stdout
    head = out.splitlines()[0] if out else '?'
    adv = re.findall(r'adversary speculators: count (\d+) pressure ([\d.]+) \(bursts this run (\d+)\)', out)
    pools = re.findall(r'market (\w+)\s+demand (\S+) tier \S+ speculators ([\d.]+)', out)
    ev = re.search(r'events this run \(day fired\): (.*)', out)
    arr = re.search(r'"speculators_arrive": (\d+)', ev.group(1)) if ev else None
    a = adv[0] if adv else ('-', '-', '-')
    pl = ' '.join(f'{g}={float(v):.0f}' for g, _, v in pools)
    print(f'{agent} s{seed} {head[:40]:40} count {a[0]} pressure {a[1][:8]} bursts {a[2]} arrive_day {arr.group(1) if arr else "-"} | {pl}')
