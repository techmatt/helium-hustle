"""Move shipped pickers and the rejected adversary round 1 from the Drive art home into the
Drive archive at the same relative path. Every move is checked before any is made: no link
under a source, no existing destination. Usage: archive_art.py [--do]
"""
import os, sys

ART = r"C:\Code\gdrive-sync\helium-hustle\art"
ARCH = r"C:\Code\gdrive-sync\helium-hustle\archive\art"

MOVES = [
    r"pickers\adversary_art_r1",   # rejected round, r2 picked (159, shipped 160)
    r"pickers\adversary_art_r2",   # shipped 160
    r"pickers\ideology_art_r2",    # shipped 157
    r"adversary_art_r1",           # rejected round's originals; nothing ships from it
]

def is_link(p):
    return os.path.islink(p) or os.path.isjunction(p)

def walk(p):
    total, links = 0, []
    for root, dirs, files in os.walk(p, followlinks=False):
        for n in dirs + files:
            q = os.path.join(root, n)
            if is_link(q):
                links.append(q)
            elif n in files:
                total += os.path.getsize(q)
    return total, links

bad, total = [], 0
for rel in MOVES:
    src, dst = os.path.join(ART, rel), os.path.join(ARCH, rel)
    if not os.path.isdir(src) or is_link(src):
        bad.append("not a plain dir: " + src)
        continue
    size, links = walk(src)
    bad += ["link: " + l for l in links]
    if os.path.lexists(dst):
        bad.append("exists: " + dst)
    total += size
    print(f"{size/1e6:6.1f} MB  {rel}")
print(len(MOVES), "moves,", round(total / 1e6, 1), "MB")
if bad:
    raise SystemExit("refusing:\n" + "\n".join(bad))
if "--do" in sys.argv:
    for rel in MOVES:
        src, dst = os.path.join(ART, rel), os.path.join(ARCH, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        os.rename(src, dst)
        print("moved", rel)
