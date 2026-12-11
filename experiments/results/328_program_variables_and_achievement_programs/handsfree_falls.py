"""328 (amendment 11731): the hands-free set's first mothership fall per seed, three arms, paired.

    python experiments/results/328_program_variables_and_achievement_programs/handsfree_falls.py

Reads the farmed `handsfree --timelines 8` records (kept in out/keep/328_farm/hf_*.jsonl; copy
them to out/328_program_variables_and_achievement_programs/farm/). Never = 9.
"""
import json, re, statistics
def firsts(p):
    d = {}
    for l in open(p, encoding="utf-8"):
        if not l.strip(): continue
        r = json.loads(l); f = None
        for tl in r["text"].splitlines():
            m = re.match(r"\s*t(\d+)\s", tl)
            if m and f is None and re.search(r"\bw3 won\b", tl): f = int(m.group(1))
        d[r["seed"]] = 9 if f is None else f
    return d
F = "out/328_program_variables_and_achievement_programs/farm/"
n, o, m = firsts(F+"hf_new.jsonl"), firsts(F+"hf_327.jsonl"), firsts(F+"hf_main.jsonl")
print("seed new 327 main"); [print(s, n[s], o[s], m[s]) for s in sorted(n)]
for name, b in (("327", o), ("main", m)):
    d = [n[s]-b[s] for s in n]
    print(f"new - {name}: {statistics.mean(d):+.2f} (SE {statistics.stdev(d)/len(d)**.5:.2f})")
