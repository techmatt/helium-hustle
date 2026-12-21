"""Tracked images under experiments/results that no tracked text file names (by file name or
by stem): what dropping the unneeded screenshots from HEAD would save per checkout.
Run from the repo root: python unreferenced_shots.py
"""
import collections
import os
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
IMG = (".png", ".jpg", ".jpeg", ".webp", ".gif")
files = subprocess.run(["git", "ls-files"], capture_output=True, text=True, encoding="utf-8",
                       check=True).stdout.splitlines()
imgs = [f for f in files if f.startswith("experiments/results/") and f.lower().endswith(IMG)]
text = []
for f in files:
    if f.lower().endswith(IMG + (".wasm", ".ico", ".woff2", ".jsonl")):
        continue
    try:
        with open(f, encoding="utf-8", errors="ignore") as fh:
            text.append(fh.read())
    except OSError:
        pass
blob = "\n".join(text)
tot = collections.Counter()
by_item = collections.Counter()
for f in imgs:
    size = os.path.getsize(f)
    name = f.rsplit("/", 1)[1]
    named = name in blob
    tot["named" if named else "unnamed"] += size
    tot["n_named" if named else "n_unnamed"] += 1
    if not named:
        by_item[f.split("/")[2]] += size
print(f"{len(imgs)} images, {(tot['named'] + tot['unnamed']) / 2**20:.1f} MB")
print(f"named by file name in a tracked text file: {tot['n_named']}, {tot['named'] / 2**20:.1f} MB")
print(f"named nowhere: {tot['n_unnamed']}, {tot['unnamed'] / 2**20:.1f} MB")
print("named nowhere, by item (MB):")
for item, v in by_item.most_common(25):
    print(f"  {v / 2**20:6.1f}  {item}")
