"""Move decided pickers and rejected redraws from the Drive art home into the Drive archive at
the same relative path. Every move is checked before any is made: no link under a source, no
existing destination. Usage: archive_art.py [--do]
"""
import os
import sys

ART = r"C:\Code\gdrive-sync\helium-hustle\art"
ARCH = r"C:\Code\gdrive-sync\helium-hustle\archive\art"

MOVES = [
    r"pickers\act2_card_r1",          # picked and shipped, 176
    r"pickers\first_contact_art_r1",  # empty; round wired 261
    r"pickers\first_contact_art_r2",  # wired 261
    r"pickers\new_buildings_art_r1",  # wired 275
    r"pickers\quinn_scenes_r1",       # empty; wired 215
    r"pickers\quinn_scenes_r2",       # empty; wired 215
    r"pickers\quinn_scenes_r3",       # wired 215
    r"pickers\quinn_young_r1",        # candidate 6 canonical (docs/rulings/art.md); raw stays as the reference
    r"pickers\scene_panels_r1",       # empty; shipped 172-175
    r"pickers\scene_panels_r2",       # picked and shipped, 175/176
    r"pickers\ship_art_r1",           # superseded by space_art (240), cut and wired 241
    r"pickers\space_art",             # picked, cut and wired 241
    r"pickers\swarm_art",             # 244 round; the crystal swarm shipped from first_contact_art_r2 (261)
    # rejected redraws (a redraw keeps the old one as <id>.try<n>.png)
    r"first_contact_art_r1\raw\countdown-1.try1.png",
    r"quinn_scenes_r1\raw\m_fall-1.try1.png",
    r"quinn_scenes_r1\raw\m_fall-2.try1.png",
    r"quinn_scenes_r1\raw\s2_5-1.try1.png",
    r"quinn_scenes_r1\raw\s2_5-3.try1.png",
    r"scene_panels_r1\raw\a1_end3-3.try1.png",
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
