"""Recursively delete a folder without ever following a link: every junction/symlink under it
is found by os.scandir first and removed as a link (os.rmdir / os.unlink) before the walk.
Usage: rmtree_safe.py <path> [--do]"""
import os, sys

def scan(p, links, files, dirs):
    with os.scandir(p) as it:
        for e in it:
            if e.is_junction() or e.is_symlink():
                links.append(e)
            elif e.is_dir(follow_symlinks=False):
                dirs.append(e.path)
                scan(e.path, links, files, dirs)
            else:
                files.append((e.path, e.stat(follow_symlinks=False).st_size))

root = os.path.abspath(sys.argv[1])
assert not (os.path.islink(root) or os.path.isjunction(root)), "root is a link"
links, files, dirs = [], [], []
scan(root, links, files, dirs)
print(f"{root}: {len(files)} files, {sum(s for _, s in files)/1e6:.1f} MB, {len(dirs)} dirs, {len(links)} links")
for l in links:
    print("  link:", l.path)
if "--do" in sys.argv:
    for l in links:
        (os.rmdir if l.is_junction() or l.is_dir() else os.unlink)(l.path)
    failed = []
    for f, _ in files:
        try:
            os.unlink(f)
        except OSError as ex:
            failed.append(f"{f}: {ex}")
    for d in sorted(dirs, key=len, reverse=True):
        try:
            os.rmdir(d)
        except OSError:
            pass
    try:
        os.rmdir(root)
    except OSError:
        pass
    print("failed:", len(failed))
    print("\n".join(failed[:20]))
