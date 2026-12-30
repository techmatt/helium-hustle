"""Fresh seeds from the seed ledger, docs/seeds.md.

    python scripts/seeds.py next N [--take] [--doc FILE]
    python scripts/seeds.py find SEED

`next` prints FIRST-LAST, the N seeds from the ledger's `Next free: NNNN`. With `--take` it also moves
that number to LAST + 1 in the ledger and changes nothing else: the item still writes its range
in its write-up and its row in the ledger. Every seed below *Next free* counts as spent.
`--doc` reads another file (a test copy). Ported from AIComplete's `scripts/bench/seeds.py`.

`find` prints each read that played SEED, a row of the ledger's tables (`TABLES`) a line, oldest first;
it stops at a row whose seeds it can't read. The pages older than those are prose, not searched.
"""

import os
import re
import sys

DOCS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs")
DOC = os.path.join(DOCS, "seeds.md")
# The pages that hold the ledger's tables, oldest first.
TABLES = ["seeds-5291-6548.md", "seeds.md"]
TABLES_FROM = 5291
HEAD = "| Seeds | Item |"
LEDGER = re.compile(r"Next free: (\d+)")


def next_range(text, n):
    """(first, last, the ledger's match) for `n` seeds out of `text`."""
    found = list(LEDGER.finditer(text))
    if len(found) != 1:
        sys.exit(f"the ledger needs one 'Next free: NNNN' line, found {len(found)}")
    m = found[0]
    first = int(m.group(1))
    return first, first + n - 1, m


def rows(page):
    """Each row of a page's table: its seed ranges, and its text, with the command it means when it says
    "the same"."""
    with open(os.path.join(DOCS, page), encoding="utf-8") as f:
        lines = f.read().splitlines()
    start = next((i for i, line in enumerate(lines) if line.startswith(HEAD)), None)
    if start is None:
        sys.exit(f"docs/{page}: no table starting {HEAD!r}")
    base = ""
    for n, line in enumerate(lines[start + 2:], start + 3):
        if not line.startswith("|"):
            return
        spans = []
        for part in line.split("|")[1].split(","):
            m = re.fullmatch(r"(\d+)(?:-(\d+))?", part.strip())
            if not m:
                sys.exit(f"docs/{page}:{n}: can't read the seeds {part.strip()!r}")
            spans.append((int(m[1]), int(m[2] or m[1])))
        command = line.split("|")[5].strip()
        same = command.startswith("the same")
        base = base if same else command
        yield spans, f"{line} (the same as: {base})" if same else line


def find(seed):
    found = [line for page in TABLES for spans, line in rows(page) if any(a <= seed <= b for a, b in spans)]
    print("\n".join(found) or f"no row covers {seed}")
    if seed < TABLES_FROM:
        print(f"(seeds under {TABLES_FROM} are mostly in the older pages, prose: docs/seeds-*.md)")


def main(argv):
    if len(argv) == 2 and argv[0] == "find" and argv[1].isdigit():
        sys.stdout.reconfigure(encoding="utf-8")
        return find(int(argv[1]))
    doc = DOC
    if "--doc" in argv:
        i = argv.index("--doc")
        if i + 1 == len(argv):
            sys.exit("--doc needs a value")
        doc = argv[i + 1]
        del argv[i:i + 2]
    take = "--take" in argv
    argv = [a for a in argv if a != "--take"]
    if len(argv) != 2 or argv[0] != "next" or not argv[1].isdigit() or int(argv[1]) < 1:
        sys.exit(__doc__)
    with open(doc, encoding="utf-8") as f:
        text = f.read()
    first, last, m = next_range(text, int(argv[1]))
    print(f"{first}-{last}")
    if take:
        text = text[:m.start(1)] + str(last + 1) + text[m.end(1):]
        with open(doc, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"ledger: next free {last + 1}", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1:])
