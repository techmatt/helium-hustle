"""321: the fixed program entries' read, from farmed `hh-sim handsfree --trace` lines (saved
programs play from Act 2's first run with no hand action: a fixed-program player).

    python experiments/results/321_achievements_overhaul/handsfree.py FILE.jsonl

Per run (the last trace line of each run): its length in days, credits earned, Earth Tech
made, science on hand, science made in the run (trace lines from 321's last commit on;
0 in older ones); and credits earned by day 300 (the trace's checkpoint nearest day 365).
Then each career's best of each, and their quantiles.
"""
import json
import re
import sys

LINE = re.compile(r't(\d+) run (\d+) day (\d+) \(calendar day \d+\): credits [\d.]+ \(earned ([\d.]+)\), science ([\d.]+)(?: \(made ([\d.]+)\))?, ET made ([\d.]+)')


def quant(xs, q):
    xs = sorted(xs)
    i = (len(xs) - 1) * q
    lo = int(i)
    hi = min(lo + 1, len(xs) - 1)
    return xs[lo] + (xs[hi] - xs[lo]) * (i - lo)


def main():
    rows = [json.loads(line) for line in open(sys.argv[1], encoding='utf-8') if line.strip()]
    keys = ['days', 'credits', 'et', 'science', 'science_made', 'credits_by_300']
    best = {k: [] for k in keys}
    for row in rows:
        runs = {}
        for m in LINE.finditer(row['text']):
            t, run, day, earned, sci, made, et = m.groups()
            r = runs.setdefault((int(t), int(run)), {})
            r['days'] = max(r.get('days', 0), int(day))
            r['credits'] = max(r.get('credits', 0), float(earned))
            r['et'] = max(r.get('et', 0), float(et))
            r['science'] = max(r.get('science', 0), float(sci))
            r['science_made'] = max(r.get('science_made', 0), float(made or 0))
            if int(day) <= 300:
                r['credits_by_300'] = max(r.get('credits_by_300', 0), float(earned))
        for k in keys:
            vals = [r.get(k, 0) for r in runs.values()]
            best[k].append(max(vals) if vals else 0)
        print(f"seed {row['seed']}: {len(runs)} runs; best " + ', '.join(f'{k} {best[k][-1]:.0f}' for k in keys))
    print(f'{len(rows)} careers; per-career best: min p25 p50 p75 p90 max')
    for k in keys:
        xs = best[k]
        print(f'{k:16} ' + ' '.join(f'{x:10.0f}' for x in [min(xs), quant(xs, .25), quant(xs, .5), quant(xs, .75), quant(xs, .9), max(xs)]))


if __name__ == '__main__':
    main()
