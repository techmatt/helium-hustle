"""Summarize out/298_disk_cleanup/blobs.txt: history-only vs at-HEAD, by extension, top blobs with adding commit."""
import collections
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
REPO = r"C:\Code\helium-hustle"
head = {l.split()[2] for l in subprocess.run(["git", "-C", REPO, "ls-tree", "-r", "HEAD"],
                                            capture_output=True, text=True).stdout.splitlines()}
assert len(head) > 1000, len(head)
rows = []
for line in open("out/298_disk_cleanup/blobs.txt", encoding="utf-8"):
    p = line.rstrip("\n").split(" ", 5)
    rows.append((p[1], int(p[2]), int(p[3]), p[4] if len(p) > 4 else ""))
tot = collections.Counter()
ext = collections.Counter()
top_dir = collections.Counter()
for sha, size, disk, path in rows:
    k = "head" if sha in head else "history-only"
    tot[k] += disk
    e = path.rsplit(".", 1)[-1].lower() if "." in path.rsplit("/", 1)[-1] else "(none)"
    ext[(k, e)] += disk
    top_dir[(k, "/".join(path.split("/")[:2]))] += disk
print({k: f"{v / 1e6:.1f} MB" for k, v in tot.items()})
print("by extension (on-disk, MB):")
for (k, e), v in ext.most_common(12):
    print(f"  {k:13s} {e:8s} {v / 1e6:7.1f}")
print("by top dir:")
for (k, d), v in top_dir.most_common(12):
    print(f"  {k:13s} {d:45s} {v / 1e6:7.1f}")
print("top 12 blobs with the commit that added them:")
for sha, size, disk, path in rows[:12]:
    c = subprocess.run(["git", "-C", REPO, "log", "--all", "--diff-filter=A", "--format=%h %ad %s", "--date=short",
                        "-1", "--", path], capture_output=True, text=True).stdout.strip()[:90]
    print(f"  {size / 1e6:5.2f} MB {'HEAD' if sha in head else 'gone'} {path}\n      added {c}")
