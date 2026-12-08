"""For each top-level folder in the Drive art home: size, newest mtime, and where the repo names it."""
import os
import subprocess
import sys
import time

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
ART = r"C:\Code\gdrive-sync\helium-hustle\art"


def size_mtime(p):
    b, m = 0, 0
    for root, dirs, files in os.walk(p):
        dirs[:] = [d for d in dirs if not os.path.islink(os.path.join(root, d))
                   and not os.path.isjunction(os.path.join(root, d))]
        for f in files:
            st = os.stat(os.path.join(root, f), follow_symlinks=False)
            b += st.st_size
            m = max(m, st.st_mtime)
    return b, m


for e in sorted(os.scandir(ART), key=lambda e: e.name):
    if not e.is_dir(follow_symlinks=False) or e.is_junction():
        print("SKIP", e.name)
        continue
    b, m = size_mtime(e.path)
    g = subprocess.run(["git", "grep", "-l", "-F", f"{e.name}/", "--", ":!experiments/results/*/*.png"],
                       capture_output=True, text=True).stdout.split()
    outside = [x for x in g if f"/{e.name}" not in x and e.name not in x.split("/")[2:3]]
    print(f"{e.name:26s} {b / 1e6:7.1f} MB  newest {time.strftime('%m-%d', time.localtime(m))}  "
          f"refs {len(g):3d}: {' '.join(sorted(set(x.split('/')[0] + '/' + (x.split('/')[2] if x.startswith('experiments/results') else x.split('/')[1] if '/' in x else '') for x in g)))[:150]}")
