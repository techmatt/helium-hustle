"""What the page carries and nothing uses: fields of `web/src/engine.ts`'s interfaces no code
reads, and classes in `web/src/style.css` no code names. A list to check by hand, not a
verdict: always exits 0, builds nothing, ~2 s.

    python scripts/unused_web.py         both lists
    python scripts/unused_web.py --help  this text

engine.ts mirrors hh-core's `View` by hand (README, *Layout*), so a field that lost its last
reader stays unseen (450 found ten, one grep at a time). A field counts as read when web/src names it
after a dot, in quotes or in a destructuring pattern (in engine.ts itself, after a dot), comments
aside. `(scripts)` marks one that web/scripts or scripts/*.mjs name so, `(hh-sim)` or `(tests)`
one that crates/hh-sim or hh-core's tests name after a dot or in quotes, so the engine side
stays; `(write-ups)` one an item's script under experiments/results names so, which dropping it would break. Names shared by several interfaces hide each other: a field is listed only when no code
reads that name at all.

A class counts as used when its name stands as a word in web/src's code, web/index.html or
web/scripts, or when a template builds it: a literal piece ending or starting in `-` beside
a `${`, as in `chip-${kind}`. Those are left out, so a dead class of such a family is not listed.
"""

import re
import sys

from simbuild import ROOT

WEB = ROOT / "web"


def read(paths):
    """The files' text, comments blanked (`//` after a colon is a URL's)."""
    text = "\n".join(p.read_text(encoding="utf-8") for p in paths)
    return re.sub(r"/\*(?!\.\w+['\"]).*?\*/|(?<!:)//[^\n]*", "", text, flags=re.S)


def code_files():
    """The page's code and the browser drivers', the generated wasm glue aside."""
    src = [p for p in (WEB / "src").rglob("*") if p.suffix in (".ts", ".tsx") and "wasm" not in p.parts]
    return src + sorted((WEB / "scripts").rglob("*.mjs")) + [WEB / "index.html"]


def names_read(code):
    """Names after a dot, in quotes, or in braces on one line before `=`, `:` or `)` (a destructuring)."""
    braces = " ".join(re.findall(r"\{([^{}\n]*)\}\s*(?:=|:|\))", code))
    return set(re.findall(r"\.(\w+)", code)) | set(re.findall(r"['\"](\w+)['\"]", code)) | set(re.findall(r"\w+", braces))


def unread_fields():
    engine = WEB / "src" / "engine.ts"
    files = [p for p in code_files() if p != engine]
    page = [p for p in files if WEB / "src" in p.parents]
    # engine.ts's own functions may read a field: after a dot.
    words = names_read(read(page)) | set(re.findall(r"\.(\w+)", read([engine])))
    crates = ROOT / "crates"
    rust = {
        "(hh-sim)": (crates / "hh-sim").rglob("*.rs"),
        "(tests)": (crates / "hh-core" / "src" / "tests").rglob("*.rs"),
    }
    marks = {"(scripts)": names_read(read([p for p in files if p not in page] + sorted((ROOT / "scripts").glob("*.mjs"))))}
    marks["(write-ups)"] = names_read(read(sorted((ROOT / "experiments" / "results").rglob("*.mjs"))))
    marks |= {k: set(re.findall(r'[."](\w+)', read(v))) for k, v in rust.items()}
    text = engine.read_text(encoding="utf-8")
    owner = None
    for n, line in enumerate(text.split("\n"), 1):
        m = re.match(r"export (?:interface|type) (\w+)", line)
        if m:
            owner = m.group(1)
        elif line.startswith("}"):
            owner = None
        elif owner and (f := re.match(r"  (\w+)\??:", line)) and f.group(1) not in words:
            yield f"engine.ts:{n} {owner}.{f.group(1)}{''.join(f' {k}' for k, v in marks.items() if f.group(1) in v)}"


def unused_classes():
    css = read([WEB / "src" / "style.css"])
    selectors = re.findall(r"([^{};]+)\{", css)
    classes = sorted({c for s in selectors for c in re.findall(r"\.(-?[A-Za-z_][\w-]*)", s)})
    code = read(code_files())
    names = set(re.findall(r"[\w-]+", code))
    starts = set(re.findall(r"([A-Za-z][\w-]*-)\$\{", code)) | set(re.findall(r"['\"`]([A-Za-z][\w-]*-)['\"`] \+", code))
    ends = set(re.findall(r"\}(-[\w-]+)", code))
    for c in classes:
        if c not in names and not any(c.startswith(s) for s in starts) and not any(c.endswith(e) for e in ends):
            yield f".{c}"


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if sys.argv[1:]:
        print(__doc__)
        return
    for title, found in (("View fields no code reads:", unread_fields()), ("Classes no code names:", unused_classes())):
        rows = list(found)
        print(title, "none" if not rows else "")
        for r in rows:
            print(f"  {r}")


if __name__ == "__main__":
    main()
