"""The pack by blob: at HEAD against history-only, by top folder, and the largest history-only
blobs with the commit that added each. Run from the repo root: python blobs.py
"""
import collections
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")


def git(*args, stdin=None):
    return subprocess.run(["git", *args], capture_output=True, text=True, encoding="utf-8",
                          input=stdin, check=True).stdout


head = {l.split()[2] for l in git("ls-tree", "-r", "HEAD").splitlines()}
objs = git("rev-list", "--objects", "--all")
batch = git("cat-file", "--batch-check=%(objecttype) %(objectname) %(objectsize) %(objectsize:disk) %(rest)",
            stdin=objs)
rows = []
for line in batch.splitlines():
    p = line.split(" ", 4)
    if p[0] == "blob":
        rows.append((p[1], int(p[2]), int(p[3]), p[4] if len(p) > 4 else ""))
tot, top = collections.Counter(), collections.Counter()
for sha, size, disk, path in rows:
    k = "head" if sha in head else "history-only"
    tot[k] += disk
    top[(k, "/".join(path.split("/")[:2]))] += disk
print({k: f"{v / 1e6:.1f} MB" for k, v in tot.items()}, len(rows), "blobs")
print("by top folder (packed, MB):")
for (k, d), v in top.most_common(10):
    print(f"  {k:13s} {d:45s} {v / 1e6:7.1f}")
print("largest history-only blobs (packed MB, path, adding commit):")
gone = sorted((r for r in rows if r[0] not in head), key=lambda r: -r[2])[:12]
for sha, size, disk, path in gone:
    c = git("log", "--all", "--diff-filter=A", "--format=%h %ad %s", "--date=short", "-1", "--", path).strip()
    print(f"  {disk / 1e6:5.2f}  {path}  <- {c[:70]}")
print("largest blobs at HEAD (packed MB, path, adding commit):")
for sha, size, disk, path in sorted((r for r in rows if r[0] in head), key=lambda r: -r[2])[:8]:
    c = git("log", "--diff-filter=A", "--format=%h %ad %s", "--date=short", "-1", "--", path).strip()
    print(f"  {disk / 1e6:5.2f}  {path}  <- {c[:70]}")
