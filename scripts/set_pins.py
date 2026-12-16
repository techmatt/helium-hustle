"""Copies the sim players' pinned fingerprints into crates/hh-sim/tests/cli.rs
from the games the pinning tests just wrote under out/hh-sim-tests/, as the
README's *Rules changes* asks after a change that moves play (`set_golden.py`
does the golden game). Run the tests first, failing pins and all:

    cargo test-all -p hh-sim
    python scripts/set_pins.py

Sets `PINNED` (the ladder's players, from ladder/games.jsonl), `HANDSOFF_PIN`
(handsoff/games.jsonl; these two written by slow-lane tests: `cargo test-all` runs
them) and `GENERALIST_PIN` (generalist/games.jsonl) and `ECON_PIN` (the expert's,
econ/games.jsonl). A pin whose games file is missing is left as is and named.
Prints what it set, each games file's modification time, and a warning for a file
older than the newest read by more than STALE_S (a run that didn't write it: the
ladder's and hands-off files after a `cargo test-fast`, or a test-all that panicked
first), whose pin it still copies.
"""

import datetime
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLI = ROOT / "crates" / "hh-sim" / "tests" / "cli.rs"
GAMES = ROOT / "out" / "hh-sim-tests"
# One test run writes its games files within seconds of each other (a built
# `cargo test-all` takes ~30 s); a file this much older than the newest is an
# earlier run's.
STALE_S = 600
# name -> its games file's modification time, for the files read.
MTIMES = {}


def games(name):
    p = GAMES / name / "games.jsonl"
    if not p.exists():
        print(f"{name}: no {p.relative_to(ROOT)}, pin left as is")
        return None
    MTIMES[name] = p.stat().st_mtime
    t = datetime.datetime.fromtimestamp(MTIMES[name])
    print(f"{name}: {p.relative_to(ROOT)} written {t:%Y-%m-%d} {t.hour % 12 or 12}:{t:%M:%S}{'am' if t.hour < 12 else 'pm'}")
    return [json.loads(l) for l in p.read_text(encoding="utf-8").splitlines() if l.strip()]


def warn_stale():
    if not MTIMES:
        return
    newest = max(MTIMES.values())
    for name, t in MTIMES.items():
        if newest - t > STALE_S:
            print(f"warning: {name}'s games.jsonl is {round((newest - t) / 60)} min older than "
                  "the newest read: rerun cargo test-all first (its pin was copied anyway)")


def sub_one(text, pat, new, what):
    text, n = re.subn(pat, lambda _: new, text, flags=re.S)
    if n != 1:
        sys.exit(f"cli.rs: expected one {what}")
    return text


def main():
    if sys.argv[1:]:  # `--help` (or any argument) prints this and writes nothing
        print(__doc__)
        return
    text = CLI.read_text(encoding="utf-8")
    ladder = games("ladder")
    if ladder:
        rows = "".join(f'    ("{g["cell"]["agent"]}", {g["seed"]}, "{g["fingerprint"]}"),\n' for g in ladder)
        text = sub_one(text, r"const PINNED: &\[\(&str, u64, &str\)\] = &\[\n.*?\n\];",
                       "const PINNED: &[(&str, u64, &str)] = &[\n" + rows + "];", "PINNED")
        print("PINNED:\n" + rows.rstrip())
    handsoff = games("handsoff")
    if handsoff:
        fp = handsoff[0]["fingerprint"]
        text = sub_one(text, r'const HANDSOFF_PIN: &str = "[0-9a-f]{16}";', f'const HANDSOFF_PIN: &str = "{fp}";', "HANDSOFF_PIN")
        print(f"HANDSOFF_PIN: {fp}")
    for name, pin in (("generalist", "GENERALIST_PIN"), ("econ", "ECON_PIN")):
        played = games(name)
        if played:
            fp = played[0]["fingerprint"]
            text = sub_one(text, rf'const {pin}: &str = "[0-9a-f]{{16}}";', f'const {pin}: &str = "{fp}";', pin)
            print(f"{pin}: {fp}")
    CLI.write_text(text, encoding="utf-8", newline="\n")
    warn_stale()


if __name__ == "__main__":
    main()
