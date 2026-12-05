"""249: timeline 1's Act 2 runs for each live-autoplayer setting, from `hh-sim trace`.

    python experiments/results/249_ui_text_pass_and_stalled_player/act2_read.py FIRST LAST OUT.json [--tiers skilled,medium,casual] [--root DIR]

`--root`: another revision's copy (`scripts/baseline.py`), its `out/target-baseline` binary
run from that root (main's player, for the before side).

For each seed and each (tier, ideology) it plays one career with the live autoplayer's spec
(`hh_sim::live::spec`: `none` is commit=1, the same spec as the first axis) and keeps the runs
of timeline 1 from the run the swarm is revealed in (event `timeline timeline_1`) to the
first `timeline_end`: each run's end (boredom `forced`, else the stale rule), research,
shipments and buildings. Prints a summary table and writes every run to OUT.json.
"""

import concurrent.futures
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SIM = ROOT / 'target' / 'release' / 'hh-sim.exe'
CWD = ROOT
# hh_sim::live::spec, tier part (acts=9 appended there).
TIERS = {'skilled': '', 'medium': ',min_gap=15', 'casual': ',min_gap=110'}
IDEOLOGIES = {'none': 1, 'humanist': 2, 'rationalist': 3}
RETIREMENTS = 18


def one(seed: int, tier: str, ideology: str) -> dict:
    spec = f"generalist:commit={IDEOLOGIES[ideology]}{TIERS[tier]},acts=9"
    out = subprocess.run([str(SIM), 'trace', '--agents', spec, '--retirements', str(RETIREMENTS), '--first-seed', str(seed)],
                         capture_output=True, text=True, check=True, cwd=CWD).stdout
    reveal = end = None
    for line in out.splitlines():
        m = re.match(r'\s*(\d+)\s+run\s+\d+\s+day\s+\d+\s+(\S+)\s+(\S+)', line)
        if not m:
            continue
        tick, kind, what = int(m[1]), m[2], m[3]
        if kind == 'timeline' and what == 'timeline_1' and reveal is None:
            reveal = tick
        if kind == 'timeline_end' and end is None:
            end = tick
    runs = next(json.loads(l) for l in out.splitlines() if l.startswith('[{"run"'))
    act2 = []
    if reveal is not None:
        for i, r in enumerate(runs):
            if r['end_tick'] > reveal and (end is None or r['start_tick'] < end):
                act2.append({'career_run': i + 1, 'days': r['ticks'], 'forced': r['forced'], 'research': r['research'],
                             'shipments': r['shipments'], 'built': r['buildings_built'], 'credits': round(r['credits_earned']),
                             'ends_timeline': end is not None and r['end_tick'] >= end})
    return {'seed': seed, 'tier': tier, 'ideology': ideology, 'spec': spec, 'reveal_tick': reveal, 'end_tick': end, 'runs': act2}


def main() -> None:
    global SIM, CWD
    first, last, out_path = int(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
    if '--root' in sys.argv:
        CWD = Path(sys.argv[sys.argv.index('--root') + 1])
        SIM = ROOT / 'out' / 'target-baseline' / 'release' / 'hh-sim.exe'
    tiers = ['skilled']
    if '--tiers' in sys.argv:
        tiers = sys.argv[sys.argv.index('--tiers') + 1].split(',')
    jobs = [(s, t, i) for t in tiers for i in IDEOLOGIES for s in range(first, last + 1)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as ex:
        rows = list(ex.map(lambda j: one(*j), jobs))
    out_path.write_text(json.dumps(rows, indent=1))
    print('| tier | ideology | careers | Act 2 runs | stale ends | stale with 0 research | any run 0 research | median research | median shipments | no timeline end |')
    print('|---|---|---|---|---|---|---|---|---|---|')
    for t in tiers:
        for i in IDEOLOGIES:
            g = [r for r in rows if r['tier'] == t and r['ideology'] == i]
            # The run the timeline ends in is cut by the fall, not by a retirement rule.
            runs = [x for r in g for x in r['runs'] if not x['ends_timeline']]
            stale = [x for x in runs if not x['forced']]
            zero = [x for x in stale if x['research'] == 0]
            anyzero = [x for x in runs if x['research'] == 0]
            med = lambda k: sorted(x[k] for x in runs)[len(runs) // 2] if runs else '-'
            noend = sum(1 for r in g if r['end_tick'] is None)
            print(f"| {t} | {i} | {len(g)} | {len(runs)} | {len(stale)} | {len(zero)} | {len(anyzero)} | {med('research')} | {med('shipments')} | {noend} |")
    for r in rows:
        for x in r['runs']:
            if not x['forced'] and not x['ends_timeline'] and x['research'] == 0:
                print(f"STALE-ZERO seed {r['seed']} {r['tier']} {r['ideology']} career run {x['career_run']}: {x}")


if __name__ == '__main__':
    main()
