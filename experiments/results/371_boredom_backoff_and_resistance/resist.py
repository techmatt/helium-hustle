"""371: boredom resistance a farm of `timelines --json` careers reached.

    python resist.py CAREERS.jsonl [...]

Per file: the career's longest run (every run of every timeline, the run a fall cuts short
included) at its end, and the resistance cut it gives (rules 139: 0 at an idle run, linear to
`boredom_resistance_max` at the whole timeline), as the median and the max over careers; and
the cut in force at each timeline's start (the longest run of the timelines before it), mean
over careers, for timelines 2-8. The idle run is computed here from configs/baseline.json the
way `career::idle_run_days` does. Standard library.
"""
import json
import os
import statistics as st
import sys
from decimal import Decimal as D

ROOT = os.path.join(os.path.dirname(__file__), '..', '..', '..')


def config():
    c = json.load(open(os.path.join(ROOT, 'configs', 'baseline.json'), encoding='utf-8'))['modules']
    return c


def idle_days(c):
    b = c['boredom']['params']
    days, rates = b['phase_days'], [D(x) for x in b['phase_rates']]
    cap, esc = D(b['base_cap']), D(b['escalation_per_year'])
    year = c['economy']['params']['days_per_year']
    total = D(0)
    for i in range(len(rates) - 1):
        add = rates[i] * (days[i + 1] - days[i])
        if rates[i] > 0 and total + add >= cap:
            return days[i] + -(-(cap - total) // rates[i])
        total += add
    for k in range(1000):
        rate = rates[-1] * esc ** k
        if rate > 0 and total + rate * year >= cap:
            return days[-1] + k * year + -(-(cap - total) // rate)
        total += rate * year
    raise SystemExit('no idle run')


def main():
    c = config()
    idle = int(idle_days(c))
    t = c['timeline']['params']
    full = (t['arrival_year'] - t['start_year']) * c['economy']['params']['days_per_year']
    mx = float(c['career']['params']['boredom_resistance_max'])

    def cut(d):
        return 100 * mx * min(1, max(0, (d - idle) / (full - idle)))

    print(f'idle run {idle} days, whole timeline {full} days, max cut {mx:.0%}\n')
    print('| file | careers | longest run at the end (median, max days) | cut at the end (median, max) | mean cut at t2 / t4 / t6 / t8 start |')
    print('|---|---|---|---|---|')
    for path in sys.argv[1:]:
        ends, by_tl = [], {}
        for line in open(path, encoding='utf-8'):
            r = json.loads(line)
            car = r.get('career') or r
            best = 0
            for i, f in enumerate(car['falls']):
                by_tl.setdefault(i + 1, []).append(cut(best))
                runs = f['end']['chronicle']['runs'] if f['end'].get('chronicle') else []
                best = max([best] + [x['days'] for x in runs])
            ends.append(best)
        cuts = [cut(d) for d in ends]
        at = ' / '.join(f"{st.mean(by_tl[k]):.1f}%" if k in by_tl else '-' for k in (2, 4, 6, 8))
        print(f'| {os.path.basename(path)} | {len(ends)} | {st.median(ends):.0f}, {max(ends)} | '
              f'{st.median(cuts):.1f}%, {max(cuts):.1f}% | {at} |')


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    main()
