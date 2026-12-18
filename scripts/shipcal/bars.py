"""Progression bars from a farm's `timelines --json` records (a line a seed, the career under
`career`; `hh-sim timelines --json` alone prints one bare career): timeline 1's wave-1 wins, the
first wave-1 win's timeline, the first mothership fall's timeline (share in timelines 3-6,
mean and median of those that fall), each share with its binomial SE. 319's bars.py
(experiments/results/319_battle_overhaul/), unchanged but for reading UTF-8 and taking the first
fall from scripts/falls.py's `first_fall`. Handsfree text
records: 331's bars_hf.py (experiments/results/331_handsfree_retune_and_skilled_fallback/); a read's falls and own ships, both
shapes: scripts/falls.py.

usage: python scripts/shipcal/bars.py FILE.jsonl [FILE.jsonl ...]
"""
import json, math, os, statistics, sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from falls import first_fall  # scripts/falls.py


def share(k, n):
    p = k / n if n else 0.0
    return f"{k}/{n} = {100 * p:.0f}% (SE {100 * math.sqrt(p * (1 - p) / n) if n else 0:.1f})"


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ('-h', '--help'):
        print(__doc__)
        return 0 if len(sys.argv) > 1 else 1
    for path in sys.argv[1:]:
        careers = [(r.get('career') or r) for r in (json.loads(l) for l in open(path, encoding='utf-8') if l.strip())]
        n = len(careers)
        t1_wins, first_w1, first_ms = 0, [], []
        for c in careers:
            fw1 = None
            for f in c['falls']:
                e = f['end']
                won = {b['wave'] for b in e['battles'] if b['outcome'] == 'won'}
                if e['number'] == 1 and 1 in won:
                    t1_wins += 1
                if 1 in won and fw1 is None:
                    fw1 = e['number']
            first_w1.append(fw1)
            first_ms.append(first_fall((f['end']['number'], f['end']['outcome']) for f in c['falls']))
        print(f"== {path}: {n} careers, {careers[0]['agent'] if careers else '?'}")
        print("timeline 1 wave-1 wins:", share(t1_wins, n))
        print("first wave-1 win in timeline 2 or 3:", share(sum(1 for x in first_w1 if x in (2, 3)), n),
              "| by timeline:", {k: first_w1.count(k) for k in sorted(set(first_w1), key=lambda v: (v is None, v or 0))})
        print("mothership first falls in timelines 3-6:", share(sum(1 for x in first_ms if x and 3 <= x <= 6), n),
              "| by timeline:", {k: first_ms.count(k) for k in sorted(set(first_ms), key=lambda v: (v is None, v or 0))})
        fell = [x for x in first_ms if x]
        if fell:
            sd = statistics.pstdev(fell)
            print(f"  of {len(fell)} that fall: mean {statistics.mean(fell):.2f} (SE {sd / math.sqrt(len(fell)):.2f}), median {statistics.median(fell)}")
    return 0


if __name__ == '__main__':
    sys.exit(main())
