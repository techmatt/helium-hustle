"""mk.py BASE NEW [FILE 'OLD' 'NEW']...: copy set BASE to NEW, then replace OLD by NEW text in FILE
(each replacement must match exactly once). Run from out/296_hands_free_programs_2. A FILE
with OLD == '+' appends NEW as lines; OLD == '=' replaces the whole file."""
import os
import shutil
import sys

here = os.path.dirname(os.path.abspath(__file__))
base, new = os.path.join(here, sys.argv[1]), os.path.join(here, sys.argv[2])
edits = sys.argv[3:]
assert len(edits) % 3 == 0, "edits come in threes"
plan = {}
for i in range(0, len(edits), 3):
    f, old, rep = edits[i], edits[i + 1].replace("\\n", "\n"), edits[i + 2].replace("\\n", "\n")
    path = os.path.join(base, f)
    text = plan.get(f, open(path, encoding="utf-8").read() if os.path.exists(path) else "")
    if old == "+":
        text = text + rep + "\n"
    elif old == "=":
        text = rep + "\n"
    else:
        n = text.count(old)
        assert n == 1, f"{f}: {old!r} matches {n} times"
        text = text.replace(old, rep)
    plan[f] = text
if os.path.exists(new):
    shutil.rmtree(new)
shutil.copytree(base, new)
for f, text in plan.items():
    open(os.path.join(new, f), "w", encoding="utf-8", newline="\n").write(text)
print("made", sys.argv[2], "with", len(plan), "files changed")
