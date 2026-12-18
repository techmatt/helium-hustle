"""Tables for farmed career reads (370's tab.py, 378's left.py, moved here in 382).

    python scripts/tab.py careers BASE.jsonl ARM.jsonl [...] [--from 2]  # farm `timelines`/`handsfree --json` reads, paired by seed
    python scripts/tab.py ck DIR [--base NAME]                            # `<key>__<arm>.json` files from `timelines --from`
    python scripts/tab.py runs ARM.jsonl [...] [--from 2]                # where a timeline's time goes, run by run
    python scripts/tab.py left ARM.jsonl [...] [--from 2]                # ship funding: credits left in unfinished ships

`runs`, per arm and per run number within a timeline: how many timelines reached it, its mean
days, credits earned and launches, and how many ended in a forced retirement; then the share of
a timeline's days spent in runs (the rest is retirement gaps). `left`, per timeline: credits
earned and paid to ships, credits left in ships still unbuilt at the timeline's end (and their
share of the paid), the ships built in all, and the credits left by type. Both read
`timelines --json` farms (a record's `career`).

`careers` and `ck`:

Per arm: careers (or checkpoints), timelines won, careers felling the mothership, median first
fall (of the careers that fell it; in `ck` mode counted from the checkpoint), waves won a
timeline, Earth Tech made a timeline (k), runs a timeline, mean run days (runs ended by a
retirement), the longest run, timelines of at most two runs, Domes and Gardens the player
bought a timeline (its own buy actions: a hands-free set's program buys don't count, so those
read 0 there); then each against the base arm paired on seed or checkpoint: timelines won,
waves and Earth Tech a timeline, mean run days (mean difference and its SE). Careers read
timelines `--from` (default 2: timeline 1 is a certain loss) through their last; `ck` mode reads
every timeline. A hands-free career stops at its first win, so its per-timeline means cover
fewer timelines than a generalist's. Standard library.
"""
import collections
import glob
import json
import math
import os
import statistics as st
import sys

from falls import first_fall


def timeline(f):
    e = f['end']
    runs = e['chronicle']['runs'] if e.get('chronicle') else []
    days = [r['days'] for r in runs if r['ended'] == 'forced_retirement' or r['ended'] == 'retired']
    # A timeline of at most two runs: boredom never (or once) forced a retirement before the arrival.
    arrival = 1 if f['runs'] <= 2 else 0
    spent = f.get('spent', {})
    return {
        'won': 1 if e['outcome'] == 'won' else 0,
        'waves': sum(1 for b in e['battles'] if b['outcome'] == 'won'),
        'et': float(e['earth_tech_made']) / 1000,
        'runs': f['runs'],
        'days': days,
        'longest': max([r['days'] for r in runs] or [0]),
        'arrival_runs': arrival,
        'domes': spent.get('recreation_dome', {}).get('copies', 0),
        'gardens': spent.get('meditation_garden', {}).get('copies', 0),
    }


def career(c, first):
    falls = c['falls'][first - 1:]
    # Counted from `first`, not the timeline's number: `ck` checkpoints count from the checkpoint.
    fall = first_fall(enumerate((f['end']['outcome'] for f in falls), first))
    return [timeline(f) for f in falls], fall


def summarize(items):
    """items: key -> (timelines, first fall or None)."""
    tls = [t for v in items.values() for t in v[0]]
    if not tls:
        return None
    days = [d for t in tls for d in t['days']]
    falls = sorted(v[1] for v in items.values() if v[1] is not None)
    return {
        'n': len(items),
        'tls': len(tls),
        'won': sum(t['won'] for t in tls),
        'felling': len(falls),
        'first': st.median(falls) if falls else None,
        'waves': st.mean(t['waves'] for t in tls),
        'et': st.mean(t['et'] for t in tls),
        'runs': st.mean(t['runs'] for t in tls),
        'run_days': st.mean(days) if days else float('nan'),
        'longest': max(t['longest'] for t in tls),
        'arrival': sum(t['arrival_runs'] for t in tls),
        'domes': st.mean(t['domes'] for t in tls),
        'gardens': st.mean(t['gardens'] for t in tls),
    }


def per_key(v):
    tls = v[0]
    days = [d for t in tls for d in t['days']]
    return {
        'won': sum(t['won'] for t in tls),
        'waves': st.mean(t['waves'] for t in tls) if tls else 0,
        'et': st.mean(t['et'] for t in tls) if tls else 0,
        'run_days': st.mean(days) if days else None,
    }


def paired(base, arm, k):
    d = []
    for key, v in arm.items():
        if key in base:
            a, b = per_key(v)[k], per_key(base[key])[k]
            if a is not None and b is not None:
                d.append(a - b)
    if len(d) < 2:
        return '-'
    se = st.stdev(d) / math.sqrt(len(d))
    return f"{st.mean(d):+.2f} ({se:.2f})" if k in ('won', 'waves') else f"{st.mean(d):+.0f} ({se:.0f})"


HEAD = ('| arm | n | timelines won | felling | first fall | waves/tl | ET/tl (k) | runs/tl | run days | longest | '
        'tls of ≤2 runs | Domes | Gardens | won vs base | waves vs base | ET vs base | run days vs base |')


def table(arms, base_name):
    print(HEAD)
    print('|' + '---|' * (HEAD.count('|') - 1))
    base = arms.get(base_name)
    for name, items in arms.items():
        s = summarize(items)
        if s is None:
            continue
        first = f"t{s['first']:g}" if s['first'] is not None else '-'
        vs = ['-'] * 4 if (base is None or name == base_name) else [paired(base, items, k) for k in ('won', 'waves', 'et', 'run_days')]
        print(f"| {name} | {s['n']} | {s['won']} of {s['tls']} | {s['felling']} | {first} | {s['waves']:.2f} | {s['et']:.0f} | "
              f"{s['runs']:.1f} | {s['run_days']:.0f} | {s['longest']} | {s['arrival']} | {s['domes']:.1f} | {s['gardens']:.1f} | "
              + ' | '.join(vs) + ' |')


def records(path):
    for line in open(path, encoding='utf-8'):
        if not line.strip():
            continue
        r = json.loads(line)
        yield r.get('career') or r


def runs_table(paths, first):
    print('| arm | run | timelines | days | credits | launches | forced |')
    print('|---|---|---|---|---|---|---|')
    for path in paths:
        name = os.path.basename(path).rsplit('.', 1)[0]
        by_run = {}
        in_runs = []
        for c in records(path):
            for f in c['falls'][first - 1:]:
                e = f['end']
                rs = e['chronicle']['runs'] if e.get('chronicle') else []
                for r in rs:
                    by_run.setdefault(r['run'], []).append(r)
                if e.get('days'):
                    in_runs.append(sum(r['days'] for r in rs) / e['days'])
        for n, rs in sorted(by_run.items()):
            forced = sum(1 for r in rs if r['ended'] == 'forced_retirement')
            print(f"| {name} | {n} | {len(rs)} | {st.mean(r['days'] for r in rs):.0f} | "
                  f"{st.mean(float(r['credits']) for r in rs):.0f} | {st.mean(r['shipments'] for r in rs):.1f} | {forced} |")
        if in_runs:
            print(f"| {name} | share of a timeline in runs | {len(in_runs)} | {st.mean(in_runs):.0%} | | | |")


def left_table(paths, first):
    for path in paths:
        name = os.path.basename(path).rsplit('.', 1)[0]
        n = 0
        earned = paid = left = 0.0
        built = collections.Counter()
        left_by = collections.Counter()
        for c in records(path):
            for f in c['falls'][first - 1:]:
                s = f['ship_funding']
                n += 1
                earned += float(s['earned'])
                paid += float(s['paid'].get('credits', 0))
                for k, v in s['left'].items():
                    left += float(v)
                    left_by[k] += float(v)
                built.update(s['built'])
        if not n:
            continue
        share = f"{100 * left / paid:.0f}%" if paid else '-'
        print(f"{name}: {n} timelines; earned {earned / n:.0f}, paid to ships {paid / n:.0f}, left in ships {left / n:.0f} "
              f"({share}) a timeline; built {dict(sorted(built.items()))}; left by type "
              f"{ {k: round(v / n) for k, v in sorted(left_by.items())} }")


def main():
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    a = sys.argv[1:]
    first = 2
    base_name = None
    if '--from' in a:
        i = a.index('--from')
        first = int(a[i + 1])
        del a[i:i + 2]
    if '--base' in a:
        i = a.index('--base')
        base_name = a[i + 1]
        del a[i:i + 2]
    arms = {}
    if len(a) < 2 or a[0] not in ('careers', 'ck', 'runs', 'left'):
        print(__doc__)
        sys.exit(0 if a and a[0] in ('-h', '--help') else 1)
    if a[0] == 'runs':
        return runs_table(a[1:], first)
    if a[0] == 'left':
        return left_table(a[1:], first)
    if a[0] == 'careers':
        for path in a[1:]:
            name = os.path.basename(path).rsplit('.', 1)[0]
            items = {}
            for line in open(path, encoding='utf-8'):
                if not line.strip():
                    continue
                r = json.loads(line)
                # `timelines --json` farms carry `career`; `handsfree --json` its `falls` at the top.
                items[r['seed']] = career(r.get('career') or r, first)
            arms[name] = items
        base_name = base_name or next(iter(arms))
    else:
        first = 1
        for path in sorted(glob.glob(os.path.join(a[1], '*.json'))):
            key, arm = os.path.basename(path)[:-5].rsplit('__', 1)
            try:
                c = json.load(open(path, encoding='utf-8'))
            except ValueError:
                continue
            arms.setdefault(arm, {})[key] = career(c, first)
        base_name = base_name or 'base'
        arms = dict(sorted(arms.items(), key=lambda kv: (kv[0] != base_name, kv[0])))
    table(arms, base_name)


if __name__ == '__main__':
    main()
