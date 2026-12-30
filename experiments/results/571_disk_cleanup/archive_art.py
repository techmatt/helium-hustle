"""Move decided pickers and rejected redraws from the Drive art home into the Drive archive, at the
same relative path. Every move is checked before any is made: no link in or under a source, no
existing destination. Lists only, unless --do.
Usage: python archive_art.py [--do] <path under art/> ...   e.g. pickers/act2_pictures_r3
"""
import os
import sys
from pathlib import Path

HOME = Path(r"C:\Code\gdrive-sync\helium-hustle")
ART, ARCHIVE = HOME / "art", HOME / "archive" / "art"


def walk(path, links):
    """(bytes, files) under a path; links are collected, never followed."""
    if path.is_symlink() or path.is_junction():
        links.append(str(path))
        return 0, 0
    if path.is_file():
        return path.stat().st_size, 1
    sizes = [walk(p, links) for p in path.iterdir()]
    return sum(s for s, _ in sizes), sum(n for _, n in sizes)


rels = [a for a in sys.argv[1:] if a != "--do"]
bad, total, files = [], 0, 0
for rel in rels:
    src, dst = ART / rel, ARCHIVE / rel
    if ".." in Path(rel).parts or Path(rel).is_absolute() or not os.path.lexists(src):
        bad.append(f"not a path under art/: {rel}")
        continue
    links = []
    size, n = walk(src, links)
    bad += [f"link: {p}" for p in links]
    if os.path.lexists(dst):
        bad.append(f"exists: {dst}")
    total, files = total + size, files + n
    print(f"{size / 1e6:6.1f} MB {n:4d} files  {rel}")
print(f"{len(rels)} moves, {files} files, {total / 1e6:.1f} MB")
if bad:
    raise SystemExit("refusing:\n" + "\n".join(bad))
if "--do" in sys.argv:
    for rel in rels:
        (ARCHIVE / rel).parent.mkdir(parents=True, exist_ok=True)
        os.rename(ART / rel, ARCHIVE / rel)
        print("moved", rel)
