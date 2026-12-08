"""Make a hands-free program-set variant: a copy of a set's folder with text replaced.

python experiments/results/294_hands_free_benchmark/variants.py BASE OUT FILE OLD NEW [FILE OLD NEW ...]

BASE is a set's folder (configs/sim/handsfree), OUT the new folder (under out/), FILE a
program file in it; OLD must occur exactly once. `@@` in OLD or NEW is a newline.
Compare sets with cmp.sh beside this script.
"""
import os
import shutil
import sys

base, out = sys.argv[1], sys.argv[2]
shutil.rmtree(out, ignore_errors=True)
shutil.copytree(base, out)
args = sys.argv[3:]
for i in range(0, len(args), 3):
    f, a, b = args[i:i + 3]
    a = a.replace('@@', '\n')
    b = b.replace('@@', '\n')
    p = os.path.join(out, f)
    s = open(p, encoding='utf-8').read()
    assert s.count(a) == 1, (f, a)
    open(p, 'w', encoding='utf-8', newline='\n').write(s.replace(a, b))
print(out)
