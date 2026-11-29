"""Condense a sweep.sh output: one line per spec, seed:1.3/1.4/research each."""
import sys

cur = None
out = []
for l in open(sys.argv[1]):
    if l.startswith("=="):
        if cur:
            print(cur, " ".join(out))
        cur, out = l[3:].strip(), []
    elif l.startswith("|"):
        c = [x.strip() for x in l.split("|")]
        out.append(f"{c[1]}:{c[3]}/{c[4]}/r{c[7]}")
if cur:
    print(cur, " ".join(out))
