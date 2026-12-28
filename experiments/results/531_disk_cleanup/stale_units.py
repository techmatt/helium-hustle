"""Delete superseded cargo build units from the main checkout's target/. A unit
(build/<crate>/<hash>) is superseded when all its files are older than CUT and its crate has at
least as many units newer than CUT, on the same side (host or wasm32). Refuses if any link is
found, or while a cargo or rustc runs. Cargo rebuilds a unit it misses.
Usage: python stale_units.py "YYYY-MM-DD HH:MM" [--do]
"""
import os
import subprocess
import sys
import time

TARGET = r"C:\Code\helium-hustle\target"
CUT = time.mktime(time.strptime(sys.argv[1], "%Y-%m-%d %H:%M"))
DO = "--do" in sys.argv


def scan(path, files, dirs, links):
    for e in os.scandir(path):
        if e.is_junction() or e.is_symlink():
            links.append(e.path)
        elif e.is_dir(follow_symlinks=False):
            dirs.append(e.path)
            scan(e.path, files, dirs, links)
        else:
            s = e.stat(follow_symlinks=False)
            files.append((e.path, s.st_size, s.st_mtime))


def building():
    out = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True).stdout.lower()
    return [n for n in ("cargo.exe", "rustc.exe", "wasm-pack.exe") if f'"{n}"' in out]


assert not os.path.islink(TARGET) and not os.path.isjunction(TARGET)
stale, links = [], []
for side in ("release", r"wasm32-unknown-unknown\release"):
    build = os.path.join(TARGET, side, "build")
    for crate in sorted(os.listdir(build)):
        old, new = [], []
        for h in os.listdir(os.path.join(build, crate)):
            files, dirs = [], []
            unit = os.path.join(build, crate, h)
            scan(unit, files, dirs, links)
            newest = max((f[2] for f in files), default=os.path.getmtime(unit))
            (old if newest < CUT else new).append((unit, files, dirs))
        if len(new) >= len(old) or crate.startswith("hh-") and new:
            stale += old
        else:
            print("kept, no newer copy:", side, crate, len(old), "old,", len(new), "new")
total = sum(f[1] for u in stale for f in u[1])
print(f"{len(stale)} superseded units, {total / 1e6:.1f} MB")
if links:
    raise SystemExit("refusing, links found:\n" + "\n".join(links))
if DO:
    if building():
        raise SystemExit(f"refusing: running {building()}")
    failed = []
    for unit, files, dirs in stale:
        for f, _, _ in files:
            try:
                os.unlink(f)
            except OSError as ex:
                failed.append(f"{f}: {ex}")
        for d in sorted(dirs, key=len, reverse=True) + [unit]:
            try:
                os.rmdir(d)
            except OSError as ex:
                failed.append(f"{d}: {ex}")
    print("failed:", len(failed), *failed[:20], sep="\n")
