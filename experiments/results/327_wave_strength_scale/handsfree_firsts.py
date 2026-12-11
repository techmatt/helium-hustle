"""327: hands-free's first mothership fall from farmed `hh-sim handsfree --timelines 8` text lines.

    python experiments/results/327_wave_strength_scale/handsfree_firsts.py FILE...

A timeline's line reads `tN ... | w1 won ... w2 won ... w3 won ...`; the mothership is the last
wave (w3), so the first fall is the first timeline whose line has `w3 won`. Never = 9.
Also counts each wave's wins and losses over every timeline.
"""
import json
import re
import statistics
import sys
from collections import Counter


def read(path):
    firsts, waves = [], Counter()
    for line in open(path, encoding='utf-8'):
        if not line.strip():
            continue
        first = None
        for tl in json.loads(line)['text'].splitlines():
            m = re.match(r'\s*t(\d+)\s', tl)
            if not m:
                continue
            for w, o in re.findall(r'\bw(\d) (won|lost)\b', tl):
                waves[f'w{w} {o}'] += 1
            if first is None and re.search(r'\bw3 won\b', tl):
                first = int(m.group(1))
        firsts.append(9 if first is None else first)
    return firsts, waves


for p in sys.argv[1:]:
    f, w = read(p)
    fell = sum(x < 9 for x in f)
    print(f'{p}: fell {fell}/{len(f)}, median {statistics.median(f)}, mean {sum(f) / len(f):.2f}; '
          + ', '.join(f'{k} {v}' for k, v in sorted(w.items())))
