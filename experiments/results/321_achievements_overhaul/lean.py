"""321: Lean Fleet's read: each career's cheapest fleet (as it met wave 1, in ship points) in a
timeline whose wave 3 it won, from farmed `hh-sim timelines --json` lines.

    python experiments/results/321_achievements_overhaul/lean.py FILE.jsonl
"""
import json
import sys


def main():
    careers = [json.loads(line)['career'] for line in open(sys.argv[1], encoding='utf-8') if line.strip()]
    cheapest, all_costs = [], []
    for c in careers:
        cost = {t: float(v) for k, t, v in c['bests'] if k == 'lean_fleet'}
        won3 = [i + 1 for i, f in enumerate(c['falls'])
                if any(b['wave'] == 3 and b['outcome'] == 'won' for b in (f.get('battles') or []))]
        costs = [cost[t] for t in won3 if t in cost]
        all_costs += costs
        if costs:
            cheapest.append(min(costs))
    cheapest.sort()
    print(f'{len(careers)} careers, {len(cheapest)} won wave 3; cheapest winning fleet per career:')
    print(' '.join(f'{x:.0f}' for x in cheapest))
    print('every wave-3 win:', ' '.join(f'{x:.0f}' for x in sorted(all_costs)))


if __name__ == '__main__':
    main()
