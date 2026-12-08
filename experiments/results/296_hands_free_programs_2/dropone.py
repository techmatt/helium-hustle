"""dropone.py BASE FILE...: for each top-level statement (with its indented body) of each FILE
in set BASE, make set D_<stem>_<n> without it, and write list_drop.txt for abl.sh. Notes,
directives and blank lines are kept."""
import os
import shutil
import sys

here = os.path.dirname(os.path.abspath(__file__))
base = sys.argv[1]
out = []
for f in sys.argv[2:]:
    lines = open(os.path.join(here, base, f), encoding="utf-8").read().splitlines()
    # Statement blocks: a top-level line (not a note, directive or blank) and the indented lines after it.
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
    stem = os.path.splitext(f)[0]
    for n, (a, b) in enumerate(blocks):
        name = f"D_{stem}_{n}"
        d = os.path.join(here, name)
        if os.path.exists(d):
            shutil.rmtree(d)
        shutil.copytree(os.path.join(here, base), d)
        kept = lines[:a] + lines[b:]
        open(os.path.join(d, f), "w", encoding="utf-8", newline="\n").write("\n".join(kept) + "\n")
        out.append(f"{name[2:]} {name}   # {' / '.join(x.strip() for x in lines[a:b])}")
open(os.path.join(here, "list_drop.txt"), "w", encoding="utf-8", newline="\n").write(
    "\n".join(o.split("   #")[0] for o in out) + "\n"
)
print("\n".join(out))
