"""Main-quest progress, paired by seed: python measure.py A.jsonl B.jsonl

Act 1: the career day the Telescope (Act 1's last main quest) completed. Act 2: each
timeline's main (story) quests by the calendar year each was done (the timeline's own clock:
a retirement skips years, so years are the game's "day" there). Per quest: seeds where B got
it earlier (or got it at all where A did not), later, or tied (same year, or neither)."""
import json
import sys

sys.stdout.reconfigure(encoding='utf-8', newline='\n')
MAIN2 = ['qexperiments_service', 'qartificial_cognition', 'qfeed_the_yards', 'qearths_armada', 'qfirst_encounter', 'qsilenced']
NONE = 10**9


def load(path):
    out = {}
    for line in open(path, encoding='utf-8'):
        line = line.strip()
        if not line.startswith('{'):
            continue
        d = json.loads(line)
        d = d.get('career', d)
        falls = d['falls']
        q = {('telescope_day', 0): d['ticks'] - sum(f['ticks'] for f in falls)}
        for f in falls:
            n = f['end']['number'] if f.get('end') else 0
            for name, year in f['done']:
                if name in MAIN2:
                    q.setdefault((name, n), year)
        out[d['seed']] = q
    return out


def main():
    a, b = load(sys.argv[1]), load(sys.argv[2])
    seeds = sorted(set(a) & set(b))
    keys = sorted({k for s in seeds for k in list(a[s]) + list(b[s])}, key=lambda k: (k[1], (['telescope_day'] + MAIN2).index(k[0])))
    print(f'{len(seeds)} paired seeds; A={sys.argv[1]} B={sys.argv[2]}')
    print(f"{'quest':28s} {'tl':>2s}  {'A got':>5s} {'B got':>5s}  {'A med':>6s} {'B med':>6s}  B earlier  B later  ties")
    tot = [0, 0, 0]
    for k in keys:
        va = [a[s].get(k, NONE) for s in seeds]
        vb = [b[s].get(k, NONE) for s in seeds]
        w = sum(1 for x, y in zip(va, vb) if y < x)
        l = sum(1 for x, y in zip(va, vb) if y > x)
        t = len(seeds) - w - l
        tot = [tot[0] + w, tot[1] + l, tot[2] + t]
        med = lambda v: (sorted(v)[len(v) // 2] if sorted(v)[len(v) // 2] < NONE else '-')
        print(f"{k[0]:28s} {k[1]:2d}  {sum(x < NONE for x in va):5d} {sum(x < NONE for x in vb):5d}  {med(va)!s:>6s} {med(vb)!s:>6s}  {w:9d} {l:8d} {t:5d}")
    print(f"all quests: B earlier {tot[0]}, B later {tot[1]}, ties {tot[2]}")


main()
