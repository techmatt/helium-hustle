"""Warning checks (CLAUDE.md, *Warning checks*). Prints one `<kind>: <text>` line per
tripped check and `no warnings` when clean; always exits 0 (warnings never gate).

    python scripts/warning_checks.py            the static checks, and parity, effects, tables and balance
                                                when the branch touched what they measure
    python scripts/warning_checks.py --all      every check, whatever was touched
    python scripts/warning_checks.py --no-parity --no-balance --no-effects  static checks only (no builds)
    python scripts/warning_checks.py --help     this text; an unknown argument prints it too

Its output can run past a terminal tail (a balance line per missed target): write it to
a file (`> out/<item>/warnings.txt`) and read that. After a Rust change it rebuilds the
test lanes' hh-sim (no release build since 320; seconds after `cargo test-fast`) and the
wasm before parity and balance: a cold wasm build takes minutes. Once built, it all takes
~40 s, the balance check ~30 s of it with the others beside it (471); `--no-parity --no-balance --no-effects`
builds and plays nothing.

Checks:
- parity: the golden game's fingerprint natively (`hh-sim golden`) and in wasm
  (`scripts/wasm-smoke.mjs`) both equal the pinned constants, and the pins agree.
  Builds the page's wasm (web/src/wasm, `web/scripts/build-wasm.mjs`) first; that
  script skips the build when its inputs are unchanged.
- tunables: numeric literals in hh-core rule code (not tests) other than those
  `scripts/warning_checks.json` allows: they belong in a config or content. Also an
  exception there that matches no literal (a stale one).
- platform-floats: a platform float function reaching hh-core past clippy (any
  call by name not through `libm::`, an `#[allow]` of the ban, the ban's `deny`
  removed, a name missing from clippy.toml).
- docs: a doc (README, CLAUDE.md, every web/*.md, every page under docs/) over 15 KB, or
  inside the 1 KB margin below it (over 14,336 bytes, `wc -c`); or `content/prose.md` (a
  generated file, exempt from the cap) out of date with `content/`, or its round trip not clean;
  or a relative link (or `#anchor`) in a doc outside experiments/ and reference/ that resolves
  to nothing, or a `docs/<page>.md` named in code, scripts or configs that doesn't exist, or
  a `page.md, *Section*` reference (docs, code, scripts) whose page has no heading or bold
  lead of that name (375: a split left the pointer behind); or (397, by hand before)
  `RULES_REVISION` with no row in docs/rules-history.md, the golden constants' revision
  (`GOLDEN_REVISION`) behind it, or the golden fingerprint moved since the branch left main
  with `RULES_REVISION` unmoved. A rules change with no bump at all is still a hand check.
  Or (572) a page under docs/ that no index links: docs/README.md, docs/rules/README.md,
  docs/tables/README.md or a rulings index (docs/rulings*.md).
- fmt: a Rust file `cargo fmt --all -- --check` would change (rustfmt.toml; ~1 s, no build):
  main drifted unnoticed until 362's one-commit `cargo fmt --all`.
- balance: each target the judge misses (`hh-sim balance` on experiments/balance.json,
  the judge's one home; its bands and thresholds are configs/sim/milestones.json's,
  described in docs/principles.md).
- effects: each unexcepted flag of the effect audit (`scripts/effect_audit.py`, on `hh-sim
  effect-rows`; docs/effect-audit.md): an effect that changes nothing, a multiplier on zero,
  shown text against its effect, a key or effect kind nothing reads or writes. An item that
  adds a flagged effect fixes it or lists it in scripts/effect_audit.json, with why.
- tables: a page of docs/tables/ (`scripts/design_tables.py`: talents, Earth Tech, achievements,
  ideology) out of date with its content; rerun that script. It reads the effect audit's rows,
  so `--no-effects` skips it too.
- text: a flag of docs/text-rules.md's rules on a string new or changed since the branch left
  main (`scripts/text_check.py`; one line a flag, ten at most, then the count), or its allow list unreadable. A flag Matt accepts goes in scripts/text_check.json, with why.
- qa: the last `npm run qa` in this tree (`out/qa/report.json`, if any) had a pass that
  never reached the ending (its `ended` false): qa stalled unnoticed from 071 to 082.
- human (off unless `--human`): the human floor (Matt, 147): the skilled player behind a
  logged human on a run-1 milestone, main quest or first project. Runs `hh-sim vs-human
  <log> --skilled` (the test lanes' build) over each log in the play-log folder (`HH_PLAYLOG_DIR`, else
  the synced `C:\\Code\\gdrive-sync\\helium-hustle\\playlogs`, else `out/playlogs`) that has a
  play record and no accelerator, and surfaces its `warning: human floor:` lines. Each log
  plays a skilled career as long as the human's: minutes, so on request only.
- checkpoints: a saved debug checkpoint (web/public/checkpoints/index.json) made on another rules
  revision, config, content, sim player or engine code than this tree's (`hh-sim checkpoints
  stale`, on the test lanes' build after a change to any of them; docs/checkpoints.md;
  the full lane rebuilds them, so this is a backstop). The expert's stored strategies are
  not checked: they leave routine work (Matt, 2026-12-03; docs/strategies.md).
- checks: one of the checks above crashed (its exception); the rest may not have run.

Not checked yet, Matt's to pick (thresholds would go in a config): resources at cap, buildings
or commands never used, idle stretches, simulation speed regression.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from simbuild import ROOT, base_commit, build_sim, target_dir

CORE = ROOT / "crates" / "hh-core"
SRC = CORE / "src"

FLOAT_FNS = [
    "powf", "powi", "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10",
    "sqrt", "cbrt", "hypot", "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan",
    "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "mul_add",
]

out = []


def warn(kind, text):
    out.append(f"{kind}: {text}")


def rel(p):
    return p.relative_to(ROOT).as_posix()


# A char literal (not a lifetime): 'a', '\n', '\x41', '\u{2014}'.
CHAR = r"'(\\u\{[0-9a-fA-F_]+\}|\\x[0-9a-fA-F]{2}|\\.|[^\\'])'"


def strip_code(text):
    """Blanks comments and string/char literals, keeping line numbers."""
    res = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            res.append(" " * (j - i))
            i = j
        elif text.startswith("/*", i):
            # Rust block comments nest.
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            res.append(re.sub(r"[^\n]", " ", text[i:j]))
            i = j
        elif c == "r" and re.match(r'r#*"', text[i:]):
            hashes = re.match(r"r(#*)\"", text[i:]).group(1)
            end = '"' + hashes
            j = text.find(end, i + 2 + len(hashes))
            j = n if j < 0 else j + len(end)
            res.append(re.sub(r"[^\n]", " ", text[i:j]))
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            j = min(j + 1, n)
            res.append(re.sub(r"[^\n]", " ", text[i:j]))
            i = j
        elif c == "'" and re.match(CHAR, text[i:]):
            m = re.match(CHAR, text[i:])
            res.append(" " * len(m.group(0)))
            i += len(m.group(0))
        else:
            res.append(c)
            i += 1
    return "".join(res)


def drop_cfg_test(code):
    """Blanks `#[cfg(test)] mod x { ... }` blocks."""
    m = re.search(r"#\[cfg\(test\)\]\s*mod\s+\w+\s*\{", code)
    while m:
        depth, j = 1, m.end()
        while j < len(code) and depth:
            depth += {"{": 1, "}": -1}.get(code[j], 0)
            j += 1
        code = code[: m.start()] + re.sub(r"[^\n]", " ", code[m.start():j]) + code[j:]
        m = re.search(r"#\[cfg\(test\)\]\s*mod\s+\w+\s*\{", code)
    return code


def rule_sources(stripped=True):
    """(path, text) for hh-core's non-test sources: comments, strings and
    `#[cfg(test)]` modules blanked; with `stripped=False`, the raw text (for
    the string-literal check)."""
    for p in sorted(SRC.rglob("*.rs")):
        if "tests" in p.relative_to(SRC).parts:
            continue
        raw = p.read_text(encoding="utf-8")
        yield p, drop_cfg_test(strip_code(raw)) if stripped else raw


SUFFIX = r"(?:_?(?:[iu](?:8|16|32|64|128|size)|f32|f64))?"
# A numeric literal: not part of a word, not a tuple index (`x.0`) but both
# bounds of a range (`0..365`), and a method call on a literal (`7.min(n)`).
NUM = re.compile(
    r"(?<!\w)(?<![\w)\]]\.)"
    r"(0x[0-9a-fA-F_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)"
    + SUFFIX + r"(?!\w)(?!\.\d)"
)
# A decimal in a string handed to a number parser: `Fx::parse("0.05")`.
STR_NUM = re.compile(r"(?:Fx::parse|\.parse::<[^>]+>)\(\s*\"\s*(-?\d[\d_]*(?:\.\d+)?)\s*\"")


def canonical(lit):
    lit = lit.replace("_", "")
    for prefix, base in (("0x", 16), ("0o", 8), ("0b", 2)):
        if lit.startswith(prefix):
            return str(int(lit[2:], base))
    return lit


def check_tunables(settings):
    t = settings["tunables"]
    allowed = set(t["allowed_literals"])
    exempt = set(t["exempt_files"])
    exceptions = {(e["file"], e["literal"]) for e in t["exceptions"]}
    used = set()  # the exceptions that suppressed a literal

    def report(f, ln, shown, lit):
        if lit in allowed:
            return
        if (f, lit) in exceptions:
            used.add((f, lit))
            return
        warn("tunables", f"{f}:{ln}: literal {shown} in rule code "
             "(move it to a config or content, or list it in scripts/warning_checks.json)")

    for p, code in rule_sources():
        f = rel(p)
        if f in exempt:
            continue
        for ln, line in enumerate(code.splitlines(), 1):
            # Attributes, and the rules revision itself (a version, not a tunable; a bump
            # needs no exception moved).
            if line.lstrip().startswith("#[") or re.match(r"\s*pub const RULES_REVISION\b", line):
                continue
            for m in NUM.finditer(line):
                report(f, ln, m.group(0), canonical(m.group(1)))
    for p, raw in rule_sources(stripped=False):
        f = rel(p)
        if f in exempt:
            continue
        for ln, line in enumerate(raw.splitlines(), 1):
            if line.lstrip().startswith("//"):
                continue
            for m in STR_NUM.finditer(line):
                report(f, ln, f'"{m.group(1)}"', m.group(1).replace("_", ""))
    for f, lit in sorted(exceptions - used):
        warn("tunables", f"{f}: exception for literal {lit} matches nothing "
             "(remove it from scripts/warning_checks.json)")


def check_floats():
    names = "|".join(FLOAT_FNS)
    # A method call by name (`x.powf(`), or a path to one, called or passed (`f64::ln`).
    call = re.compile(rf"(?<!libm::)(?:\.({names})\s*\(|\b(?:f32|f64)::({names})\b)")
    silence = re.compile(r"#!?\[\s*(allow|expect|warn)\s*\([^)]*clippy::(disallowed_\w+|style|all)\b")
    for p, code in rule_sources():
        f = rel(p)
        for ln, line in enumerate(code.splitlines(), 1):
            for m in call.finditer(line):
                warn("platform-floats", f"{f}:{ln}: `{m.group(0).rstrip('(').strip()}` (use crate::math, which calls libm)")
            if silence.search(line):
                warn("platform-floats", f"{f}:{ln}: an attribute silencing clippy's float/clock/hash-map ban")
            if re.search(r"\bnum_traits\b|\bextern\s+\"C\"|core::intrinsics|std::intrinsics", line):
                warn("platform-floats", f"{f}:{ln}: a float path around the ban ({line.strip()})")
    toml = (CORE / "clippy.toml").read_text(encoding="utf-8")
    for ty in ("f64", "f32"):
        for fn in FLOAT_FNS:
            if f'"{ty}::{fn}"' not in toml:
                warn("platform-floats", f"crates/hh-core/clippy.toml doesn't ban {ty}::{fn}")
    cargo = (CORE / "Cargo.toml").read_text(encoding="utf-8")
    if not re.search(r'disallowed_methods\s*=\s*"deny"', cargo):
        warn("platform-floats", "crates/hh-core/Cargo.toml no longer denies clippy::disallowed_methods")


_SIM = []


def sim_exe(kind):
    """hh-sim from the test lanes' build (simbuild.py), built once a run. None, warned under
    `kind`, if the build fails."""
    if not _SIM:
        exe, why = build_sim(timeout=1200)
        _SIM.extend([exe, why.splitlines()[-1:]])
    if _SIM[0] is None:
        warn(kind, f"hh-sim build failed: {_SIM[1]}")
    return _SIM[0]


def run(cmd, **kw):
    """Runs a tool; a missing one is a failed run (exit 127), never an exception."""
    exe = shutil.which(cmd[0]) or cmd[0]
    # A relative CARGO_TARGET_DIR would resolve against each tool's own directory (the wasm
    # build runs cargo in crates/hh-wasm, leaving a stray target there): pin it to the root.
    env = dict(os.environ)
    if env.get("CARGO_TARGET_DIR"):
        env["CARGO_TARGET_DIR"] = str(target_dir())
    try:
        return subprocess.run([exe, *cmd[1:]], cwd=ROOT, capture_output=True, text=True,
                              encoding="utf-8", errors="replace", env=env, **kw)
    except OSError as e:
        return subprocess.CompletedProcess(cmd, 127, "", f"{cmd[0]}: {e}")


def check_parity():
    core_tests = (SRC / "tests" / "mod.rs").read_text(encoding="utf-8")
    smoke = (ROOT / "scripts" / "wasm-smoke.mjs").read_text(encoding="utf-8")
    pin = lambda pat, text: (re.search(pat, text) or [None, None])[1]
    native_pin = pin(r'GOLDEN_FINGERPRINT: &str = "([0-9a-f]{16})"', core_tests)
    wasm_pin = pin(r"GOLDEN_FINGERPRINT = '([0-9a-f]{16})'", smoke)
    if native_pin is None or native_pin != wasm_pin:
        warn("parity", f"the golden pins disagree: hh-core {native_pin}, wasm-smoke {wasm_pin}")
    # The test lanes' build, as the balance check and set_golden.py: one build serves all.
    exe = sim_exe("parity")
    if exe:
        r = run([str(exe), "golden"])
        m = re.search(r"fingerprint ([0-9a-f]{16})", r.stdout)
        if r.returncode != 0 or not m:
            warn("parity", f"native golden run failed: {(r.stderr or r.stdout).strip().splitlines()[-1:]}")
        elif m.group(1) != native_pin:
            warn("parity", f"native golden fingerprint {m.group(1)}, pinned {native_pin} (a rules change without its golden update?)")
    # The page's build, web/src/wasm: build-wasm.mjs skips in under a second when a hash
    # of its inputs is unchanged, and needs only node and wasm-pack (no web/node_modules).
    b = run(["node", "web/scripts/build-wasm.mjs"])
    if b.returncode != 0:
        tail = (b.stderr.strip() or b.stdout.strip()).splitlines()[-2:]
        warn("parity", "wasm build failed: " + " ".join(tail))
        return
    s = run(["node", "scripts/wasm-smoke.mjs"])
    if s.returncode != 0:
        fails = [l for l in s.stdout.splitlines() if l.startswith("FAIL")] or s.stderr.strip().splitlines()[-1:]
        warn("parity", "native != wasm: " + "; ".join(l.removeprefix("FAIL ").strip() for l in fails))


DOC_CAP = 15 * 1024
DOC_MARGIN = 1024


def check_docs():
    """Each doc under about 15 KB (CLAUDE.md, *Docs rules*): over the cap is a warning,
    and so is a doc inside the 1 KB margin the rules ask to leave free."""
    docs = [ROOT / "README.md", ROOT / "CLAUDE.md", *sorted((ROOT / "web").glob("*.md")),
            *sorted((ROOT / "docs").rglob("*.md"))]
    for p in docs:
        n = p.stat().st_size
        if n > DOC_CAP:
            warn("docs", f"{rel(p)} is {n:,} B, over the 15 KB cap")
        elif n > DOC_CAP - DOC_MARGIN:
            warn("docs", f"{rel(p)} is {n:,} B, inside the 1 KB margin (trim it before adding)")
    prose = subprocess.run([sys.executable, str(ROOT / "scripts" / "prose.py"), "check"],
                           capture_output=True, text=True, encoding="utf-8")
    if prose.returncode != 0:
        warn("docs", f"content/prose.md: {prose.stdout.strip() or prose.stderr.strip()}")
    check_links()
    check_index()
    check_rules_docs()


def check_index():
    """A page under docs/ that no index page links (572), so nobody looking for it finds it."""
    root = ROOT / "docs"
    indexes = [root / "README.md", root / "rules" / "README.md", root / "tables" / "README.md", *root.glob("rulings*.md")]
    linked = set(indexes)
    for p in indexes:
        for target in re.findall(r"\]\(([^)\s#]+\.md)", p.read_text(encoding="utf-8")):
            linked.add((p.parent / target).resolve())
    for p in sorted(root.rglob("*.md")):
        if p.resolve() not in linked:
            warn("docs", f"{rel(p)} is in no index (docs/README.md, or its folder's)")


def check_rules_docs():
    """A rules revision without its history row or its golden constants, or a moved golden
    fingerprint without a bump (CLAUDE.md, *Warning checks*; docs/rules-changes.md)."""
    lib_rs, tests_rs = "crates/hh-core/src/lib.rs", "crates/hh-core/src/tests/mod.rs"
    num = lambda pat, text: (lambda m: m and m.group(1))(re.search(pat, text or ""))
    revision = lambda text: num(r"pub const RULES_REVISION: u32 = (\d+);", text)
    fingerprint = lambda text: num(r'GOLDEN_FINGERPRINT: &str = "([0-9a-f]{16})"', text)
    lib = (ROOT / lib_rs).read_text(encoding="utf-8")
    tests = (ROOT / tests_rs).read_text(encoding="utf-8")
    now = revision(lib)
    history = (ROOT / "docs" / "rules-history.md").read_text(encoding="utf-8")
    if now and not re.search(rf"^\| {now} \|", history, re.M):
        warn("docs", f"RULES_REVISION {now} has no row in docs/rules-history.md")
    golden = num(r"const GOLDEN_REVISION: u32 = (\d+);", tests)
    if now != golden:
        warn("docs", f"RULES_REVISION is {now}, the golden constants' {golden} (python scripts/set_golden.py)")
    base = base_commit()
    if base is None:
        return
    show = lambda path: (lambda r: r.stdout if r.returncode == 0 else None)(run(["git", "show", f"{base}:{path}"]))
    was, was_print = revision(show(lib_rs)), fingerprint(show(tests_rs))
    if was and was_print and was == now and was_print != fingerprint(tests):
        warn("docs", f"the golden fingerprint moved since main ({was_print} to {fingerprint(tests)}) but RULES_REVISION is still {now}")


def md_anchors(path):
    """GitHub-style anchors of a markdown file's headings."""
    out = set()
    for m in re.finditer(r"^#+\s+(.*)$", path.read_text(encoding="utf-8"), re.M):
        out.add(re.sub(r"[^\w\- ]", "", m.group(1).strip().lower()).replace(" ", "-"))
    return out


def check_links():
    """A relative markdown link (or its `#anchor`) in a tracked doc outside experiments/ and
    reference/ that resolves to nothing, and a `docs/<page>.md` path named in code, scripts
    or configs that doesn't exist (a split or renamed page leaves these behind)."""
    tracked = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True,
                             encoding="utf-8").stdout.split()
    for f in tracked:
        if not f.endswith(".md") or f.startswith(("experiments/", "reference/")):
            continue
        p = ROOT / f
        for m in re.finditer(r"\]\(([^)\s]+)\)", p.read_text(encoding="utf-8")):
            target = m.group(1)
            if re.match(r"[a-z]+:", target):
                continue
            path, _, anchor = target.partition("#")
            dest = (p.parent / path).resolve() if path else p
            if not dest.exists():
                warn("docs", f"{f}: link to a missing {target}")
            elif anchor and dest.suffix == ".md" and anchor not in md_anchors(dest):
                warn("docs", f"{f}: link to a missing anchor {target}")
    for f in tracked:
        if not f.startswith(("crates/", "scripts/", "web/src/", "web/scripts/", "configs/")):
            continue
        try:
            text = (ROOT / f).read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for name in sorted(set(re.findall(r"docs/[\w\-/]+\.md", text))):
            if not (ROOT / name).exists():
                warn("docs", f"{f}: names a missing {name}")
    check_sections(tracked)


# (618) A reference may wrap a line, before the section's name or inside it, in a comment too.
SECTION_REF = re.compile(r"([\w./\-]+\.md)\)?,?\s+(?:(?://[/!]?|#)\s*)?\*([^*]{2,80}?)\*")


def md_sections(path, cache={}):
    """A page's section names, lowercased: its headings and its bold paragraph leads."""
    if path not in cache:
        text = path.read_text(encoding="utf-8")
        names = {m.group(1).strip().lower() for m in re.finditer(r"^#+\s+(.*)$", text, re.M)}
        names |= {re.sub(r"\s+", " ", m.group(1)).strip().lower() for m in re.finditer(r"\*\*(.+?)\*\*", text, re.S)}
        cache[path] = names
    return cache[path]


def check_sections(tracked):
    """(375) A `page.md, *Section*` reference (in a doc, code or a script) whose page exists but
    has no heading or bold lead of that name: a split moved the section and left the pointer."""
    for f in tracked:
        if f.startswith(("experiments/", "reference/", "web/public/", "content/")):
            continue
        if not f.endswith((".md", ".rs", ".ts", ".tsx", ".py", ".mjs")):
            continue
        try:
            text = (ROOT / f).read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        base = (ROOT / f).parent
        for m in SECTION_REF.finditer(text):
            title = re.sub(r"\s*\n\s*(?://[/!]?|#)?\s*", " ", m.group(2))
            name, section = m.group(1), title.strip().strip("`").lower()
            dirs = [base, ROOT, ROOT / "docs", ROOT / "docs" / "rules", ROOT / "docs" / "rulings"]
            page = next((d / name for d in dirs if (d / name).is_file()), None)
            if page is None:
                continue
            if not any(s.startswith(section) or section in s for s in md_sections(page.resolve())):
                line = text.count("\n", 0, m.start()) + 1
                warn("docs", f"{f}:{line}: {name}, *{title}*: no such section in {rel(page.resolve())}")


def check_balance():
    """The judge's cells (experiments/balance.json) against the targets in
    configs/sim/milestones.json: `hh-sim balance` prints the `balance:` lines.
    Its cost: docs/experiments-costs.md."""
    exe = sim_exe("balance")
    if exe is None:
        return
    r = run([str(exe), "balance"], timeout=300)
    if r.returncode != 0:
        warn("balance", f"hh-sim balance failed: {(r.stderr or r.stdout).strip().splitlines()[-1:]}")
        return
    for line in r.stdout.splitlines():
        if line.startswith("balance: "):
            out.append(line)


def playlog_dir():
    """Where the web's play logs go: `scripts/playlogs.py`'s `default_dir` (the order
    web/vite.config.ts's `playlogDir` uses)."""
    import playlogs
    return Path(playlogs.default_dir()).resolve()


def check_human():
    """The human floor: `hh-sim vs-human LOG --skilled` over each recorded, unaccelerated
    log; its `warning: human floor:` lines, by log."""
    d = playlog_dir()
    logs = sorted(p for p in d.glob("*.jsonl") if not p.name.startswith("bot_")) if d.exists() else []
    logs = [p for p in logs if '"kind":"record_start"' in p.read_text(encoding="utf-8", errors="replace")]
    if not logs:
        return
    exe = sim_exe("human")
    if exe is None:
        return
    for p in logs:
        r = run([str(exe), "vs-human", str(p), "--skilled"], timeout=1800)
        if r.returncode != 0:
            # An accelerated log is a usage error: no human's pace, so no floor.
            if "accelerator" not in (r.stderr + r.stdout):
                warn("human", f"{p.name}: vs-human --skilled failed: {(r.stderr or r.stdout).strip().splitlines()[-1:]}")
            continue
        for line in r.stdout.splitlines():
            if line.startswith("warning: human floor: "):
                warn("human", f"{p.name}: {line[len('warning: human floor: '):]}")


def check_qa():
    """The last qa run's passes each reached the ending (web/scripts/qa.mjs writes
    `ended` per pass; a report from before 089 has none and is skipped)."""
    p = ROOT / "out" / "qa" / "report.json"
    if not p.exists():
        return
    passes = json.loads(p.read_text(encoding="utf-8")).get("passes", [])
    short = [x for x in passes if x.get("ended") is False]
    if short:
        tags = ", ".join(f"seed {x['seed']} {x['width']} {x['theme']}" for x in short)
        warn("qa", f"{len(short)} of {len(passes)} qa passes never reached the ending ({tags}): {rel(p)}")


# What each heavy check measures: it runs only when the branch (commits since it left
# main, and the work tree) touched one of these, or with --all. An item that changed
# none of them would read main's numbers, at the cost of an hh-sim and a wasm build.
PARITY_PATHS = ("crates/hh-core/", "crates/hh-wasm/", "content/", "scenarios/", "configs/baseline.json", "configs/battle.json",
                "scripts/wasm-smoke.mjs", "web/scripts/build-wasm.mjs", "Cargo.")
EFFECT_PATHS = ("crates/hh-core/", "crates/hh-sim/src/effect_", "crates/hh-sim/src/gates.rs", "content/",
                "configs/baseline.json", "configs/battle.json", "scripts/effect_audit")
TABLE_PATHS = (*EFFECT_PATHS, "scripts/design_tables.py", "docs/tables/")
BALANCE_PATHS = ("crates/hh-core/", "crates/hh-sim/", "content/", "scenarios/", "configs/",
                 "experiments/balance.json", "Cargo.")

CHECKPOINT_PATHS = (*BALANCE_PATHS, "web/public/checkpoints/")


def touched():
    """Paths changed since the branch left main, committed or not; None when git
    can't say (then every check runs)."""
    git = lambda *a: run(["git", *a])
    base = base_commit()
    if base is None:
        return None
    diff = git("diff", "--name-only", base)
    new = git("ls-files", "--others", "--exclude-standard")
    if diff.returncode != 0 or new.returncode != 0:
        return None
    return set(diff.stdout.split()) | set(new.stdout.split())


def wanted(flag, paths, changed):
    if flag in sys.argv[1:]:
        return False
    if "--all" in sys.argv[1:] or changed is None:
        return True
    return any(p.startswith(paths) for p in changed)


FLAGS = ("--all", "--no-parity", "--no-balance", "--no-effects", "--human")


def check_effects():
    """The effect audit's unexcepted flags (docs/effect-audit.md), on the test lanes' hh-sim."""
    import effect_audit
    exe = sim_exe("effects")
    if exe is None:
        return
    try:
        shown, _ = effect_audit.flags(effect_audit.read_rows(exe=exe))
    except Exception as e:  # the checks after this one still run
        warn("effects", f"the effect audit failed: {type(e).__name__}: {e}")
        return
    for kind, source, text in shown:
        warn("effects", f"{kind}: {source}: {text}")


def check_tables():
    """The design tables (docs/tables/) out of date with their content, on the same hh-sim."""
    import design_tables
    import effect_audit
    exe = sim_exe("tables")
    if exe is None:
        return
    try:
        lines = design_tables.stale(effect_audit.read_rows(exe=exe))
    except Exception as e:  # the checks after this one still run
        warn("tables", f"scripts/design_tables.py failed: {type(e).__name__}: {e}")
        return
    for line in lines:
        warn("tables", line)


TEXT_PATHS = ("content/", "docs/text-rules.md", "scripts/text_", "scripts/prose.py", "scripts/engine_text.py",
              "crates/hh-core/src/view")
TEXT_LINES = 10


def check_text(effects):
    """The text check's flags on strings new or changed since main; rule 13, which needs the
    cards' effect lines, only with `effects` (their hh-sim build is made then anyway)."""
    import text_check
    try:
        found, _, _ = text_check.check(sim_exe("text") if effects else None)
    except Exception as e:  # the checks after this one still run
        warn("text", f"scripts/text_check.py failed: {type(e).__name__}: {e}")
        return
    for key, n, what in found[:TEXT_LINES]:
        warn("text", f"{key}: rule {n}: {what}")
    if len(found) > TEXT_LINES:
        warn("text", f"{len(found) - TEXT_LINES} more flags on new or changed strings (python scripts/text_check.py)")


def check_fmt():
    """Rust files `cargo fmt --check` would change (CLAUDE.md: leave it clean)."""
    r = subprocess.run(["cargo", "fmt", "--all", "--", "--check", "-l"], cwd=ROOT, capture_output=True,
                       text=True, encoding="utf-8", errors="replace")
    # rustfmt prints absolute paths (Windows: `\\?\C:\...`): keep the part from `crates/`.
    paths = [line.strip().replace("\\", "/") for line in r.stdout.splitlines() if line.strip()]
    files = sorted({p[p.find("crates/"):] if "crates/" in p else p for p in paths})
    if files:
        warn("fmt", f"`cargo fmt --all` would change {len(files)} file(s): {', '.join(files)}")
    elif r.returncode != 0:
        warn("fmt", f"`cargo fmt --all -- --check` failed: {r.stderr.strip()[:200]}")


def check_checkpoints():
    """Saved debug checkpoints not made on this tree's rules, content and player, by their hashes
    and not the revision alone (495; docs/checkpoints.md), on the test lanes' hh-sim."""
    exe = sim_exe("checkpoints")
    if exe is None:
        return
    r = run([str(exe), "checkpoints", "stale"])
    said = r.stdout.strip()
    if r.returncode != 0 or said != "current":
        warn("checkpoints", f"the saved debug checkpoints: {said or r.stderr.strip()[:300]}; "
                            "the full lane (`cargo test-all`) rebuilds them, to commit")


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    args = sys.argv[1:]
    # `--help` (or any unknown argument) prints the usage and runs nothing: an unknown
    # flag used to be ignored, so `--help` ran every check, builds included.
    if any(a not in FLAGS for a in args):
        bad = [a for a in args if a not in FLAGS and a not in ("-h", "--help")]
        if bad:
            print(f"unknown argument {' '.join(bad)}; nothing was checked\n")
        print(__doc__)
        return
    try:
        settings = json.loads((ROOT / "scripts" / "warning_checks.json").read_text(encoding="utf-8"))
        changed = touched()
        # Parity first, alone: it makes both builds. Balance then only plays (most of the
        # script's time), so the one-thread checks run beside it (471).
        if wanted("--no-parity", PARITY_PATHS, changed):
            check_parity()
        with ThreadPoolExecutor(1) as pool:
            balance = None
            if wanted("--no-balance", BALANCE_PATHS, changed) and sim_exe("balance"):
                balance = pool.submit(check_balance)
            check_tunables(settings)
            check_floats()
            check_docs()
            check_fmt()
            if wanted("", TEXT_PATHS, changed):
                check_text("--no-effects" not in args)
            check_qa()
            if wanted("--no-balance", CHECKPOINT_PATHS, changed):
                check_checkpoints()
            if wanted("--no-effects", EFFECT_PATHS, changed):
                check_effects()
            if wanted("--no-effects", TABLE_PATHS, changed):
                check_tables()
            if balance:
                balance.result()
        if "--human" in args:
            check_human()
    except Exception as e:  # a broken check is itself a warning; never gate
        warn("checks", f"scripts/warning_checks.py failed: {type(e).__name__}: {e}")
    finally:
        for line in out:
            print(line)
        if not out:
            print("no warnings")


if __name__ == "__main__":
    main()
