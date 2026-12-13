"""Copies the golden game's constants from `hh-sim golden` into the two pins
(crates/hh-core/src/tests/mod.rs and scripts/wasm-smoke.mjs), as the README's
*Rules changes* asks after an intended play change. Prints what it set. Builds the test
lanes' hh-sim first (`cargo build --profile test --bin hh-sim`, as the lanes resolve it),
then runs it: seconds after `cargo test-fast`, longer after a content edit on a busy box
(337: ~2 min).

    python scripts/set_golden.py
"""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def sim_exe():
    """The test profile's hh-sim (it builds into target/debug), under CARGO_TARGET_DIR if set."""
    t = os.environ.get("CARGO_TARGET_DIR")
    target = (Path(t) if os.path.isabs(t) else ROOT / t) if t else ROOT / "target"
    return target / "debug" / ("hh-sim.exe" if os.name == "nt" else "hh-sim")


def main():
    if sys.argv[1:]:  # `--help` (or any argument) prints this and writes nothing
        print(__doc__)
        return
    # The test lanes' build (320), not --release: after `cargo test-fast` it is already built
    # (an incremental rebuild after a content edit, where release recompiles hh-core whole),
    # and the golden game takes about a second in it. `--workspace` resolves features as the
    # lanes do, so the binary is the one they built.
    build = subprocess.run(["cargo", "build", "-q", "--workspace", "--profile", "test", "--bin", "hh-sim"],
                           cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if build.returncode != 0:
        sys.exit(f"hh-sim build failed: {build.stderr.strip()}")
    out = subprocess.run([str(sim_exe()), "golden"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    m = re.search(r"revision (\d+) fingerprint ([0-9a-f]{16}) content ([0-9a-f]{16}) config ([0-9a-f]{16})", out.stdout)
    if out.returncode != 0 or not m:
        sys.exit(f"hh-sim golden failed: {out.stderr.strip() or out.stdout.strip()}")
    rev, fp, content, config = m.groups()
    edits = {
        ROOT / "crates" / "hh-core" / "src" / "tests" / "mod.rs": [
            (r"const GOLDEN_REVISION: u32 = \d+;", f"const GOLDEN_REVISION: u32 = {rev};"),
            (r'const GOLDEN_FINGERPRINT: &str = "[0-9a-f]{16}";', f'const GOLDEN_FINGERPRINT: &str = "{fp}";'),
            (r'const GOLDEN_CONTENT_HASH: &str = "[0-9a-f]{16}";', f'const GOLDEN_CONTENT_HASH: &str = "{content}";'),
            (r'const GOLDEN_CONFIG_HASH: &str = "[0-9a-f]{16}";', f'const GOLDEN_CONFIG_HASH: &str = "{config}";'),
        ],
        ROOT / "scripts" / "wasm-smoke.mjs": [
            (r"const GOLDEN_REVISION = \d+;", f"const GOLDEN_REVISION = {rev};"),
            (r"const GOLDEN_FINGERPRINT = '[0-9a-f]{16}';", f"const GOLDEN_FINGERPRINT = '{fp}';"),
            (r"const GOLDEN_CONTENT_HASH = '[0-9a-f]{16}';", f"const GOLDEN_CONTENT_HASH = '{content}';"),
            (r"const GOLDEN_CONFIG_HASH = '[0-9a-f]{16}';", f"const GOLDEN_CONFIG_HASH = '{config}';"),
        ],
    }
    for path, subs in edits.items():
        text = path.read_text(encoding="utf-8")
        for pat, new in subs:
            text, n = re.subn(pat, new, text)
            if n != 1:
                sys.exit(f"{path.relative_to(ROOT)}: expected one match for {pat}")
        path.write_text(text, encoding="utf-8", newline="\n")
    print(f"golden: revision {rev} fingerprint {fp} content {content} config {config}")


if __name__ == "__main__":
    main()
