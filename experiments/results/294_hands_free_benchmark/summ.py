"""Summarize `hh-sim handsfree` outputs (run without --quiet): per file, over timelines 2
on (timeline 1 is mostly Act 1's generalist), the mean wave-1 ratio, the yards and ship tech
multipliers at wave 1, and the mean fleet strength at the arrival ("str"). The fleet is the
steadier read: the battle's ratio moves ±0.3 a timeline with intel and the draws.

python experiments/results/294_hands_free_benchmark/summ.py OUTPUT ...
"""
import re
import sys

for f in sys.argv[1:]:
    ratios, yards, fleets, tech = [], [], [], []
    for line in open(f, encoding='utf-8', errors='replace'):
        m = re.match(r't(\d+) ', line)
        if not m or int(m.group(1)) < 2:
            continue
        w = re.search(r'w1 (?:won|lost) x([\d.]+) \(fill ([\d.]+) yards x([\d.]+) tech x([\d.]+)', line)
        s = re.search(r'str (\d+)', line)
        if w:
            ratios.append(float(w.group(1)))
            yards.append(float(w.group(3)))
            tech.append(float(w.group(4)))
        if s:
            fleets.append(int(s.group(1)))
    n = len(ratios) or 1
    print(f"{f}: n {len(ratios)} ratio {sum(ratios)/n:.3f} yards {sum(yards)/n:.4f} tech {sum(tech)/n:.4f} fleet {sum(fleets)/max(len(fleets),1):.1f}")
