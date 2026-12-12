"""335: paired first-fall difference (never = 9) between two reads of the same seeds, B less A,
with its standard error, and the paired wave-1 strength difference (medians over timelines
3-8 per career). `timelines --json` records, or handsfree farm records with `hf:`.

    python experiments/results/335_skilled_launches_and_fleet_funding/paired.py A.jsonl B.jsonl
"""
import json
import re
import statistics
import sys


def read(arg):
    hf = arg.startswith('hf:')
    path = arg[3:] if hf else arg
    out = {}
    for line in open(path, encoding='utf-8'):
        r = json.loads(line)
        if hf:
            first = r['score'] if r['score'] <= 8 else 9
            st = [float(x.group(2)) for x in (re.match(r'^t(\d+) .*?\| fleet \d+ ships str (\d+)', ln) for ln in r['text'].splitlines())
                  if x and int(x.group(1)) >= 3]
        else:
            first, st = 9, []
            for f in r['career']['falls']:
                e = f['end']
                if e['outcome'] == 'won' and first == 9:
                    first = e['number']
                if e['number'] >= 3:
                    st.append(float(e['fleet_strength']))
        out[r['seed']] = (first, statistics.median(st) if st else float('nan'))
    return out


a, b = read(sys.argv[1]), read(sys.argv[2])
seeds = sorted(set(a) & set(b))
d = [b[s][0] - a[s][0] for s in seeds]
ds = [b[s][1] - a[s][1] for s in seeds]
se = statistics.stdev(d) / len(d) ** 0.5 if len(d) > 1 else float('nan')
ses = statistics.stdev(ds) / len(ds) ** 0.5 if len(ds) > 1 else float('nan')
print(f"{len(seeds)} seeds: first fall {statistics.mean(d):+.2f} (SE {se:.2f}); "
      f"wave-1 strength {statistics.mean(ds):+.1f} (SE {ses:.1f})")
