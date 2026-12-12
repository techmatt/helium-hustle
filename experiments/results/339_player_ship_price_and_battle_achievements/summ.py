"""339: one row per farmed read: own ships a timeline, the first mothership fall, Earth's ships at
it, the yards' share, and (handsfree) the battle entries' bests; paired first fall against a base.

    python summ.py BASE.jsonl [ARM.jsonl ...]     # handsfree text records or timelines --json

Own ships a timeline: the player's ships in the fleet as it meets wave 1 (handsfree `own N`;
timelines `fleet.own_ships`), every timeline of every career. First fall and ships at it: 337's
`falls.py` (a career with no fall counts as timeline 9). Bests: each career's `bests:` entry.
"""
import json
import math
import os
import re
import statistics as st
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FALLS = os.path.join(HERE, '..', '337_fewer_stronger_ships_and_counters', 'falls.py')


def falls(path):
    out = subprocess.run([sys.executable, FALLS, path, '--json'], capture_output=True, text=True, check=True).stdout
    return {r['seed']: r for r in json.loads(out)}


def own_per_timeline(path):
    own, bests, earned = [], {}, {}
    for ln in open(path, encoding='utf-8'):
        rec = json.loads(ln)
        if rec.get('cmd') == 'handsfree':
            text = rec['text']
            own += [int(x) for x in re.findall(r'\| fleet \d+ ships .*? own (\d+) \|', text)]
            m = re.search(r'bests: (.*)', text)
            if m:
                for name, val in re.findall(r'(\w+)\*? ([\d.]+)/', m.group(1)):
                    bests.setdefault(name, []).append(float(val))
            m = re.search(r'achievements: (.*)', text)
            if m:
                for name in re.findall(r'(\w+) t\d+ r\d+ d\d+', m.group(1)):
                    earned[name] = earned.get(name, 0) + 1
            # Iron Wall's standing: the best share of ships kept in a won wave 2 (0 when none).
            kept = [int(a) / int(b) for a, b in re.findall(r'w2 won x[\d.]+ kept (\d+)/(\d+)', text) if int(b)]
            bests.setdefault('iron_wall', []).append(max(kept, default=0.0))
        else:
            kept = []
            for t in rec['career']['falls']:
                fl = t.get('fleet') or {}
                own.append(fl.get('own_ships') or 0)
                # The ruling's measure (amendment #11590): Earth's warships' share of the fleet's
                # strength at the arrival.
                y, p = float(fl.get('units_yard') or 0), float(fl.get('units_player') or 0)
                if y + p > 0:
                    bests.setdefault('yard_strength', []).append(round(y / (y + p), 3))
                kept += [b['ships_left'] / len(b['start']['ships']) for b in t['end']['battles']
                         if b['wave'] == 2 and b['outcome'] == 'won' and b['start']['ships']]
            bests.setdefault('iron_wall', []).append(max(kept, default=0.0))
            for a in rec['career'].get('achievements') or []:
                name = a['id'] if isinstance(a, dict) else str(a)
                earned[name] = earned.get(name, 0) + 1
    return own, bests, earned


def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else None


def row(name, path):
    rs = falls(path)
    own, bests, earned = own_per_timeline(path)
    fl = [r['fall'] or 9 for r in rs.values()]
    fell = [r for r in rs.values() if r['fall']]
    w1 = [r['ships_w1'] for r in fell]
    share = [1 - r['own'] / r['ships_w1'] for r in fell if r['own'] is not None and r['ships_w1']]
    print(f"{name}: own a timeline mean {st.mean(own):.2f} median {st.median(own)} (n {len(own)}, "
          f"timelines with one {sum(1 for o in own if o) / len(own):.0%}); fell {len(fell)}/{len(rs)}, "
          f"first fall median t{st.median(fl)} mean {st.mean(fl):.2f}, t2 {fl.count(2)}; "
          f"ships at the fall median {st.median(w1) if w1 else '-'}; yards {st.median(share) if share else float('nan'):.1%} "
          f"(mean {st.mean(share) if share else float('nan'):.1%})")
    for key in ('yard_strength', 'iron_wall', 'full_roster', 'overwhelming_force', 'lean_fleet'):
        if key in bests or key in earned:
            b = bests.get(key, [])
            print(f"    {key}: earned {earned.get(key, 0)}; best p50 {q(b, .5)} p75 {q(b, .75)} p90 {q(b, .9)}")
    return rs


def main():
    base = row(os.path.basename(sys.argv[1]), sys.argv[1])
    for p in sys.argv[2:]:
        arm = row(os.path.basename(p), p)
        d = [(arm[s]['fall'] or 9) - (base[s]['fall'] or 9) for s in base if s in arm]
        if len(d) > 1:
            print(f"  paired first fall vs base {st.mean(d):+.2f} (SE {st.stdev(d) / math.sqrt(len(d)):.2f}, n {len(d)})")


if __name__ == '__main__':
    main()
