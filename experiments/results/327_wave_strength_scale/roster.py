"""327: Full Roster's read: each career's most distinct ship classes the player built in one
timeline (the Ships group's completions in each fall's chronicle pins), and the classes Earth's
yards built in that timeline's fleet as it met wave 1.

    python experiments/results/327_wave_strength_scale/roster.py FILE.jsonl
"""
import json
import sys


def main():
    careers = [json.loads(line)['career'] for line in open(sys.argv[1], encoding='utf-8') if line.strip()]
    best = []
    for c in careers:
        top = (0, 0)
        for f in c['falls']:
            mine = {p['id'][5:] for p in (f['end'].get('chronicle') or {}).get('pins') or []
                    if p.get('kind') == 'project' and p.get('id', '').startswith('ship_')}
            yards = set(f['end'].get('fleet') or [])
            top = max(top, (len(mine), len(yards)))
        best.append(top)
    best.sort()
    print(f'{len(careers)} careers; (most classes the player built in a timeline, classes in that fleet):')
    print(' '.join(f'{a}/{b}' for a, b in best))
    for n in (2, 3, 4):
        print(f'  at least {n} classes in a timeline: {sum(a >= n for a, _ in best)}')


if __name__ == '__main__':
    main()
