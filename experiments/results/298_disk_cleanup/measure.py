"""Measure disk use by location without following junctions or symlinks.

Usage: python measure.py <label>   -> writes out/298_disk_cleanup/sizes_<label>.json
Each link is reported (not followed); Drive homes are measured at their real home.
"""
import json
import os
import sys

LINKS = []


def walk(path, depth=0, breakdown=None, prefix=""):
    """Return (bytes, files). If breakdown is a dict, fill per-child sizes up to depth."""
    total = 0
    files = 0
    try:
        it = os.scandir(path)
    except OSError as e:
        return 0, 0
    with it:
        for e in it:
            try:
                if e.is_junction() or e.is_symlink():
                    LINKS.append(e.path)
                    continue
                if e.is_dir(follow_symlinks=False):
                    sub = {} if (breakdown is not None and depth > 0) else None
                    b, f = walk(e.path, depth - 1, sub)
                    if breakdown is not None:
                        breakdown[e.name + "/"] = {"bytes": b, "files": f, **({"children": sub} if sub else {})}
                    total += b
                    files += f
                else:
                    s = e.stat(follow_symlinks=False).st_size
                    total += s
                    files += 1
                    if breakdown is not None and s > 5_000_000:
                        breakdown[e.name] = {"bytes": s, "files": 1}
            except OSError:
                pass
    return total, files


ROOTS = {
    "main": r"C:\Code\helium-hustle",
    "worktrees": r"C:\Code\helium-hustle-worktrees\helium-hustle",
    "drive": r"C:\Code\gdrive-sync\helium-hustle",
    "control": r"C:\Code\helium-hustle-control",
}

if __name__ == "__main__":
    label = sys.argv[1]
    depth = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    out = {}
    for k, p in ROOTS.items():
        bd = {}
        b, f = walk(p, depth, bd)
        out[k] = {"path": p, "bytes": b, "files": f, "children": bd}
    out["links"] = LINKS
    with open(f"out/298_disk_cleanup/sizes_{label}.json", "w", encoding="utf-8", newline="\n") as fh:
        json.dump(out, fh, indent=1)

    def show(name, node, ind, maxd):
        if node["bytes"] < 1_000_000 and ind > 0:
            return
        print(f"{'  ' * ind}{name:50s} {node['bytes'] / 1e6:10.1f} MB {node['files']:8d} files")
        if ind < maxd:
            for cn, c in sorted(node.get("children", {}).items(), key=lambda kv: -kv[1]["bytes"]):
                show(cn, c, ind + 1, maxd)

    for k in ROOTS:
        show(k + " " + ROOTS[k], out[k], 0, depth)
    print("links:", *LINKS, sep="\n  ")
