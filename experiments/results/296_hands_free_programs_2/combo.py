"""combo.py BASE NEW FILE:n,n,... ...: copy set BASE to NEW without the listed top-level
statements (numbered as dropone.py numbers them) of each FILE."""
import os
import shutil
import sys

here = os.path.dirname(os.path.abspath(__file__))
base, new = sys.argv[1], sys.argv[2]
d = os.path.join(here, new)
if os.path.exists(d):
    shutil.rmtree(d)
shutil.copytree(os.path.join(here, base), d)
for spec in sys.argv[3:]:
    f, ns = spec.split(":")
    drop = {int(n) for n in ns.split(",")}
    lines = open(os.path.join(d, f), encoding="utf-8").read().splitlines()
    blocks, i = [], 0
    while i < len(lines):
        t = lines[i]
        if t.strip() and not t.startswith((" ", "\t", "#", "@")) and t.strip() != "else":
            j = i + 1
            while j < len(lines) and (lines[j].startswith((" ", "\t")) or lines[j].strip() == "else"):
                j += 1
            blocks.append((i, j))
            i = j
        else:
            i += 1
    gone = set()
    for n, (a, b) in enumerate(blocks):
        if n in drop:
            gone.update(range(a, b))
    kept = [l for k, l in enumerate(lines) if k not in gone]
    open(os.path.join(d, f), "w", encoding="utf-8", newline="\n").write("\n".join(kept) + "\n")
n = 0
for f in os.listdir(d):
    for l in open(os.path.join(d, f), encoding="utf-8"):
        if l.strip() and not l.lstrip().startswith(("#", "@")):
            n += 1
print(new, "lines", n)
