"""What a change removed from the page and who still names it: test ids, exported names and
`content/panels.json` ids that stood at a revision and don't now. A report, not a gate: always exits 0
(an old write-up's script may stay broken by choice), builds nothing, a few seconds.

    python scripts/gone.py         since the branch left main
    python scripts/gone.py REV     since REV

A test id a template builds counts by its fixed start (`slot-${n}` is `slot-`). The places looked in are
web/scripts, scripts and experiments/results (their `.mjs`, and their `.py` for a panels row). A common word
(`open`, `start`) can be named there as something else: read the line. Fields of the engine's view: scripts/unused_web.py.
"""

import json
import re
import subprocess
import sys

from simbuild import ROOT, base_commit

PANELS = "content/panels.json"
FOLDERS = ("web/scripts", "scripts", "experiments/results")
SHOWN = 5  # lines a name


def git(*args):
    r = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode not in (0, 1):  # `grep` exits 1 on no match
        sys.exit(f"gone: git {args[0]}: {r.stderr.strip()}")
    return r.stdout


def names(code, panels):
    """{name: what it is} in the page's code and its text rows."""
    out = {}
    for m in re.finditer(r"data-testid=(?:\"([^\"]+)\"|\{`([^`$]+))", code):
        out[m.group(1) or m.group(2)] = "test id"
    for m in re.finditer(r"^export (?:async )?(?:const|let|function|type|interface|class) (\w+)", code, flags=re.M):
        out[m.group(1)] = "export"
    return out | {row["id"]: "panels row" for row in json.loads(panels) if "id" in row}


def then(rev):
    files = [f for f in git("ls-tree", "-r", "--name-only", rev, "web/src").split("\n") if f.endswith((".ts", ".tsx"))]
    return names("\n".join(git("show", f"{rev}:{f}") for f in files), git("show", f"{rev}:{PANELS}"))


def now():
    files = [p for p in (ROOT / "web" / "src").rglob("*") if p.suffix in (".ts", ".tsx") and "wasm" not in p.parts]
    code = "\n".join(p.read_text(encoding="utf-8") for p in files)
    return names(code, (ROOT / PANELS).read_text(encoding="utf-8"))


def main(argv):
    sys.stdout.reconfigure(encoding="utf-8")
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        print(__doc__)
        return 0 if argv == ["--help"] else 2
    rev = argv[0] if argv else base_commit()
    if rev is None:
        sys.exit("gone: no base commit (name a revision)")
    here = now()
    gone = {n: kind for n, kind in then(rev).items() if n not in here}
    named = 0
    for name, kind in sorted(gone.items()):
        word = [] if name.endswith("-") else ["-w"]
        ends = ("mjs", "py") if kind == "panels row" else ("mjs",)
        looked_in = [f"{d}/*.{end}" for d in FOLDERS for end in ends]
        hits = git("grep", "--untracked", "-n", "-F", *word, "-e", name, "--", *looked_in).splitlines()
        if hits:
            named += 1
            print(f"{name} ({kind}):")
            print("".join(f"  {h[:160]}\n" for h in hits[:SHOWN]), end="")
            if len(hits) > SHOWN:
                print(f"  and {len(hits) - SHOWN} more")
    print(f"{len(gone)} removed since {rev[:10]}, {named} still named")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
