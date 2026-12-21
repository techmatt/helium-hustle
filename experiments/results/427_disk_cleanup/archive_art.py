"""Move decided pickers and rejected redraws from the Drive art home into the Drive archive at
the same relative path (298's script, this pass's list). Every move is checked before any is
made: no link under a source, no existing destination. Usage: archive_art.py [--do]
"""
import os
import sys

ART = r"C:\Code\gdrive-sync\helium-hustle\art"
ARCH = r"C:\Code\gdrive-sync\helium-hustle\archive\art"

MOVES = [
    r"pickers\act2_pictures_r1",     # picked and wired, 304
    r"pickers\act2_pictures_r2",     # the armada redraw, wired 304
    r"pickers\atlas_slides_r1",      # wired 314
    r"pickers\first_fall_swarm_r1",  # picked and shipped, 357
    # rejected redraws (a redraw keeps the old one as <id>.try<n>.png)
    r"act2_pictures_r1\raw\a2_end2-1.try1.png",
    r"act2_pictures_r1\raw\a2_end2-3.try1.png",
    r"act2_pictures_r1\raw\a2_wake-4.try1.png",
    r"act2_pictures_r1\raw\armada-launch.try1.png",
    r"act2_pictures_r1\raw\resonator-listening.try1.png",
    r"act2_pictures_r1\raw\resonator-strike.try1.png",
    r"act2_pictures_r2\raw\armada-escort.try1.png",
    r"act2_pictures_r2\raw\armada-maiden.try1.png",
    r"atlas_slides_r1\raw\atlas_2-hall.try1.png",
]


def is_link(p):
    return os.path.islink(p) or os.path.isjunction(p)


def walk(p):
    if os.path.isfile(p):
        return os.path.getsize(p), 1, []
    total, n, links = 0, 0, []
    for root, dirs, files in os.walk(p, followlinks=False):
        for name in dirs + files:
            q = os.path.join(root, name)
            if is_link(q):
                links.append(q)
            elif name in files:
                total += os.path.getsize(q)
                n += 1
    return total, n, links


bad, total, files = [], 0, 0
for rel in MOVES:
    src, dst = os.path.join(ART, rel), os.path.join(ARCH, rel)
    if not os.path.exists(src) or is_link(src):
        bad.append("missing or a link: " + src)
        continue
    size, n, links = walk(src)
    bad += ["link: " + l for l in links]
    if os.path.lexists(dst):
        bad.append("exists: " + dst)
    total += size
    files += n
    print(f"{size / 1e6:6.1f} MB {n:4d} files  {rel}")
print(len(MOVES), "moves,", files, "files,", round(total / 1e6, 1), "MB")
if bad:
    raise SystemExit("refusing:\n" + "\n".join(bad))
if "--do" in sys.argv:
    for rel in MOVES:
        src, dst = os.path.join(ART, rel), os.path.join(ARCH, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        os.rename(src, dst)
        print("moved", rel)
