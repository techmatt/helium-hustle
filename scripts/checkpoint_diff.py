"""Whether rebuilt debug checkpoints still hold the same games: each file of
web/public/checkpoints/ in this tree against the same file at another commit.

    python scripts/checkpoint_diff.py          against HEAD (before committing a rebuild)
    python scripts/checkpoint_diff.py REV      against another commit

The checkpoints rebuild after any edit to a sim player's sources, a comment included, and a
diff of their one-line files says nothing. This prints `same games` when nothing but the
version stamps moved (STAMPS), else each file's first differing keys. Always exits 0 on a
finished comparison; ~2 s, builds nothing.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIR = "web/public/checkpoints"
# What a file was made with, not what happened in it.
STAMPS = {"player_code", "content_code", "rules_code", "config_hash", "rules_revision"}


def diff(a, b, path=""):
    """The paths at which two JSON values differ, the stamps aside."""
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k in STAMPS:
                continue
            if k in a and k in b:
                yield from diff(a[k], b[k], f"{path}/{k}")
            else:
                yield f"{path}/{k} (only {'before' if k in a else 'now'})"
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from diff(x, y, f"{path}[{i}]")
    elif a != b:
        yield path or "/"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, check=True).stdout


def main():
    if any(a in ("-h", "--help") for a in sys.argv[1:]):
        print(__doc__)
        return
    rev = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
    try:
        listed = git("ls-tree", "--name-only", rev, f"{DIR}/").decode().split()
    except subprocess.CalledProcessError as e:
        sys.exit(e.stderr.decode().strip())
    before = {n.rsplit("/", 1)[1] for n in listed if n.endswith(".json")}
    now = {p.name for p in (ROOT / DIR).glob("*.json")}
    moved = 0
    for name in sorted(before | now):
        if name not in before or name not in now:
            print(f"{name}: only {'before' if name in before else 'now'}")
            moved += 1
            continue
        old = json.loads(git("show", f"{rev}:{DIR}/{name}"))
        paths = list(diff(old, json.loads((ROOT / DIR / name).read_text(encoding="utf-8"))))
        if paths:
            moved += 1
            print(f"{name}: {len(paths)} differ: {', '.join(paths[:4])}")
    print(f"{moved} of {len(before | now)} files moved" if moved else f"same games ({len(now)} files, {rev})")


if __name__ == "__main__":
    main()
