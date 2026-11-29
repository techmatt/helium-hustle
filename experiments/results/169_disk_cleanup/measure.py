"""Measure disk use without following links. Usage: python measure.py <label>
Writes out/169_disk_cleanup/sizes_<label>.json and prints a table."""
import json, os, sys

def walk(path):
    """Return (bytes, files, links) for path, never following junctions/symlinks."""
    total = files = 0
    links = []
    stack = [path]
    while stack:
        p = stack.pop()
        try:
            it = os.scandir(p)
        except OSError:
            continue
        with it:
            for e in it:
                try:
                    if e.is_symlink() or e.is_junction():
                        links.append(e.path)
                        continue
                    if e.is_dir(follow_symlinks=False):
                        stack.append(e.path)
                    else:
                        total += e.stat(follow_symlinks=False).st_size
                        files += 1
                except OSError:
                    pass
    return total, files, links

def children(path):
    out = {}
    for e in os.scandir(path):
        if e.is_symlink() or e.is_junction():
            out[e.name + " (link)"] = 0
        elif e.is_dir(follow_symlinks=False):
            out[e.name] = walk(e.path)[0]
        else:
            out[e.name] = e.stat(follow_symlinks=False).st_size
    return out

MAIN = r"C:\Code\helium-hustle"
WT = r"C:\Code\helium-hustle-worktrees\helium-hustle"
DRIVE = r"C:\Code\gdrive-sync\helium-hustle"

res = {}
res["main_children"] = children(MAIN)
for sub in ["web", "crates", "experiments", "target", ".git", "reference"]:
    p = os.path.join(MAIN, sub)
    if os.path.isdir(p):
        res["main/" + sub] = children(p)
res["main_links"] = walk(MAIN)[2]
res["drive"] = children(DRIVE)
res["drive_archive"] = children(os.path.join(DRIVE, "archive")) if os.path.isdir(os.path.join(DRIVE, "archive")) else {}
res["worktrees"] = children(WT)
res["wt_links"] = walk(WT)[2]
# node_modules / target / out anywhere under main (top two levels)
extra = {}
for root in [MAIN]:
    for d in ["web/node_modules", "web/dist", "web/src/wasm", "out", "target", "crates/hh-wasm/pkg", "web/test-results", "web/playwright-report"]:
        p = os.path.join(root, d)
        if os.path.isdir(p):
            extra[d] = walk(p)[0]
res["main_build"] = extra
label = sys.argv[1]
with open(os.path.join(os.path.dirname(__file__), f"sizes_{label}.json"), "w") as f:
    json.dump(res, f, indent=1)

def mb(n): return f"{n/1e6:,.1f} MB"
for k, v in res.items():
    if isinstance(v, dict):
        print(f"== {k}: total {mb(sum(v.values()))}")
        for n, s in sorted(v.items(), key=lambda x: -x[1])[:15]:
            print(f"   {mb(s):>12}  {n}")
    else:
        print(f"== {k}: {v}")
