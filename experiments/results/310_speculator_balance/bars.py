"""310's bars: the Act 2 generalist's four speculator arms (no counters, engines only,
Promote only, both), from farmed `timelines --json` reads (`hh-sim farm`'s JSON lines, each
with its `career`).

usage: python bars.py NONE.jsonl ENG.jsonl PRO.jsonl BOTH.jsonl [--all] [--csv FILE]

Timelines count up to each seed's first win in any arm (307's convention; `--all`: every
timeline the four arms share). Measures, pooled over the counted timelines:

- **take share**: credits speculators took from launches (`market.take`: each launch's pay at
  its good's demand with no speculators, less what it paid) over the arm's launch credits;
- **income by source**: launches, commands (programs' credits), the rest (buildings,
  projects); launches must be the largest in every arm;
- **payback**: a counter's gain is the arm's credits earned less the no-counter arm's, paired
  by seed and timeline; its cost is what it spent: the engines' copies at buy prices (the
  fall's `spent`, `worth`) and their energy upkeep, and Promote's runs at the command's
  costs (3 credits, 2 energy), plus the research each run buys again (Market Awareness for
  the engines; Trade Promotion and Speculator Analysis for Promote) at Buy Science's 10
  credits a unit. Energy is priced at Buy Power's 2 credits a unit.
"""
import json, math, statistics as st, sys

ENERGY = 2.0           # credits a unit of energy (Buy Power: 40 credits for 20)
PROMOTE = (3.0, 2.0)   # a Promote's credits and energy (content/commands.json)
SCIENCE = 10.0         # credits a unit of science (Buy Science)
# Science of the counters' research, bought again each run (content/research.json): Market
# Awareness (the engines'), Trade Promotion (Promote's), Speculator Analysis (Promote's softener).
RESEARCH = (100.0, 600.0, 540.0)

args = [a for a in sys.argv[1:] if not a.startswith('--')]
every = '--all' in sys.argv
csv_path = sys.argv[sys.argv.index('--csv') + 1] if '--csv' in sys.argv else None
if csv_path in args:
    args.remove(csv_path)
ARMS = ['none', 'eng', 'pro', 'both']
NAMES = {'none': 'no counters', 'eng': 'engines only', 'pro': 'Promote only', 'both': 'both'}


def load(path):
    out = {}
    for line in open(path):
        line = line.strip()
        if not line:
            continue
        r = json.loads(line)
        out[r['seed']] = {fl['end']['number']: fl for fl in r['career']['falls']}
    return out


data = {a: load(p) for a, p in zip(ARMS, args)}
seeds = sorted(set.intersection(*[set(d) for d in data.values()]))


def f(x):
    return float(x)


def cost(arm, fl, research=True):
    m = fl['market']
    eng = fl['spent'].get('arbitrage_engine', {})
    bought = m.get('research_bought', [0, 0, 0])
    c = 0.0
    if arm in ('eng', 'both'):
        c += f(eng.get('worth', 0)) + f(m['engine_energy']) * ENERGY
        if research:
            c += bought[0] * RESEARCH[0] * SCIENCE
    if arm in ('pro', 'both'):
        c += m['promotes'] * (PROMOTE[0] + PROMOTE[1] * ENERGY)
        if research:
            c += (bought[1] * RESEARCH[1] + bought[2] * RESEARCH[2]) * SCIENCE
    return c


rows = []
for s in seeds:
    won = [n for a in data for n, fl in data[a][s].items() if fl['end']['outcome'] == 'won']
    first_win = min(won) if won else 10 ** 9
    shared = set.intersection(*[set(data[a][s]) for a in ARMS])
    for n in sorted(shared):
        if not every and n > first_win:
            continue
        row = {'seed': s, 'tl': n}
        for a in ARMS:
            fl = data[a][s][n]
            m = fl['market']
            cr, lc, cc = f(m['credits']), f(m['launch_credits']), f(m['command_credits'])
            row[a] = dict(credits=cr, launch=lc, command=cc, rest=cr - lc - cc, take=f(m['take']),
                          cost=cost(a, fl), bare=cost(a, fl, False), promotes=m['promotes'], engines=m['engines_peak'],
                          engine_copies=fl['spent'].get('arbitrage_engine', {}).get('copies', 0),
                          spec_mean=m['speculator_days'] / max(1, m['days']), spec_peak=m['speculators_peak'],
                          won=fl['end']['outcome'] == 'won')
        rows.append(row)


def mean(xs):
    return sum(xs) / len(xs) if xs else float('nan')


def se(xs):
    return st.stdev(xs) / math.sqrt(len(xs)) if len(xs) > 1 else float('nan')


n = len(rows)
print(f"seeds {len(seeds)}, timelines counted {n} ({'all shared' if every else 'up to each seed first win'})")
print()
print('| arm | credits/tl | launches | commands | rest | launch share | take share (SE) | speculators mean / peak | engines peak | promotes/tl | won |')
print('|---|---|---|---|---|---|---|---|---|---|---|')
for a in ARMS:
    r = [x[a] for x in rows]
    cr = sum(x['credits'] for x in r)
    lc = sum(x['launch'] for x in r)
    cc = sum(x['command'] for x in r)
    rest = sum(x['rest'] for x in r)
    take = sum(x['take'] for x in r)
    per = [x['take'] / x['launch'] for x in r if x['launch'] > 0]
    largest = 'yes' if lc > cc and lc > rest else 'NO'
    print(f"| {NAMES[a]} | {cr / n:,.0f} | {lc / n:,.0f} | {cc / n:,.0f} | {rest / n:,.0f} | {100 * lc / cr:.1f}% ({largest} largest) | "
          f"{100 * take / lc:.1f}% ({100 * se(per):.1f}) | {mean([x['spec_mean'] for x in r]):.1f} / {max(x['spec_peak'] for x in r)} | "
          f"{max(x['engines'] for x in r)} | {mean([x['promotes'] for x in r]):,.0f} | {sum(x['won'] for x in r)} |")
print()
print('| counter (arm vs no counters) | gain/tl (SE) | cost/tl (research in it) | gain / cost (gain less 1 SE) | without research | take share cut |')
print('|---|---|---|---|---|---|')
for a in ('eng', 'pro', 'both'):
    gains = [x[a]['credits'] - x['none']['credits'] for x in rows]
    costs = [x[a]['cost'] for x in rows]
    bare = [x[a]['bare'] for x in rows]
    g, c, b = mean(gains), mean(costs), mean(bare)
    lt = lambda arm: sum(x[arm]['take'] for x in rows) / sum(x[arm]['launch'] for x in rows)
    ratio = g / c if c > 0 else float('nan')
    print(f"| {NAMES[a]} | {g:,.0f} ({se(gains):,.0f}) | {c:,.0f} ({c - b:,.0f}) | {ratio:.2f} ({(g - se(gains)) / c if c else float('nan'):.2f}) | "
          f"{g / b if b else float('nan'):.2f} | {100 * (lt('none') - lt(a)):.1f} pts |")
print()
print('| tl | n | take share none / eng / pro / both | speculators mean (none) |')
print('|---|---|---|---|')
for t in sorted({x['tl'] for x in rows}):
    r = [x for x in rows if x['tl'] == t]
    sh = ' / '.join(f"{100 * sum(x[a]['take'] for x in r) / max(1, sum(x[a]['launch'] for x in r)):.1f}%" for a in ARMS)
    print(f"| {t} | {len(r)} | {sh} | {mean([x['none']['spec_mean'] for x in r]):.1f} |")

if csv_path:
    with open(csv_path, 'w') as out:
        out.write('seed,tl,' + ','.join(f'{a}_{k}' for a in ARMS for k in ('credits', 'launch', 'command', 'take', 'cost', 'spec_mean', 'engines', 'promotes')) + '\n')
        for x in rows:
            out.write(f"{x['seed']},{x['tl']}," + ','.join(f"{x[a][k]:.0f}" if isinstance(x[a][k], float) else str(x[a][k])
                                                          for a in ARMS for k in ('credits', 'launch', 'command', 'take', 'cost', 'spec_mean', 'engines', 'promotes')) + '\n')
