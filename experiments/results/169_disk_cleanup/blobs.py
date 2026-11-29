"""Largest blobs in history of the main checkout, with the commit that added each path."""
import subprocess, sys
REPO = r"C:\Code\helium-hustle"
def git(*a, inp=None):
    return subprocess.run(["git", "-C", REPO, *a], input=inp, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
objs = git("rev-list", "--objects", "--all")
lines = [l for l in objs.splitlines() if l]
paths = {}
for l in lines:
    sha, _, p = l.partition(" ")
    paths.setdefault(sha, p)
info = git("cat-file", "--batch-check=%(objecttype) %(objectname) %(objectsize) %(objectsize:disk)", inp="\n".join(paths) + "\n")
blobs = []
for l in info.splitlines():
    t, sha, size, disk = l.split()
    if t == "blob":
        blobs.append((int(disk), int(size), sha, paths[sha]))
blobs.sort(reverse=True)
print(f"blobs: {len(blobs)}, total on-disk {sum(b[0] for b in blobs)/1e6:.1f} MB, raw {sum(b[1] for b in blobs)/1e6:.1f} MB")
head = set(git("ls-tree", "-r", "--name-only", "HEAD").splitlines())
# by top-level dir of path
agg = {}
for d, s, sha, p in blobs:
    k = "/".join(p.split("/")[:3])
    agg[k] = agg.get(k, 0) + d
print("\nOn-disk by path prefix (top 15):")
for k, v in sorted(agg.items(), key=lambda x: -x[1])[:15]:
    print(f"  {v/1e6:7.1f} MB  {k}")
print("\nLargest 25 blobs (disk, raw, in HEAD?, path, adding commit):")
for d, s, sha, p in blobs[:25]:
    c = git("log", "--all", "--diff-filter=A", "--format=%h %ad %s", "--date=short", "-1", "--", p).strip()[:90]
    print(f"  {d/1e6:6.2f} {s/1e6:6.2f} {'Y' if p in head else 'n'} {p}\n        {c}")
