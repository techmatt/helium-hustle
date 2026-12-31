"""The test lanes' hh-sim for the scripts that run it (`git grep simbuild
scripts`): where Cargo puts it, and its build; and the repo's root, the branch's base and a
low-priority start for any script. Imported, not run.

The lanes' build (320; `--profile test`, into target/debug), not --release: after `cargo
test-fast` it is already built (an incremental rebuild after a content edit, where release
recompiles hh-core whole), and it plays as release does. `xtask build-sim` builds it as the
lanes do (`--workspace`'s features, the build cache's path), so the binary is the one they built.
"""

import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def base_commit():
    """Where the branch left main, None if git can't say."""
    r = subprocess.run(["git", "merge-base", "HEAD", "main"], cwd=ROOT, capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def target_dir():
    """Cargo's target dir: CARGO_TARGET_DIR (a relative one taken from the root), else target/."""
    t = os.environ.get("CARGO_TARGET_DIR")
    if not t:
        return ROOT / "target"
    return Path(t) if os.path.isabs(t) else ROOT / t


def start(cmd, **options):
    """`cmd` started at below-normal priority."""
    if os.name != "nt":
        cmd = ["nice", "-n", "10", *cmd]
    return subprocess.Popen(cmd, creationflags=getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0), **options)


def build_sim(timeout=None):
    """Builds hh-sim: (its path, "") or, on a failed build or a missing cargo, (None, the
    build's stderr)."""
    # A relative CARGO_TARGET_DIR is pinned to the root, as `target_dir` reads it.
    env = dict(os.environ)
    if env.get("CARGO_TARGET_DIR"):
        env["CARGO_TARGET_DIR"] = str(target_dir())
    cargo = shutil.which("cargo") or "cargo"
    try:
        b = subprocess.run([cargo, "run", "-q", "-p", "xtask", "--", "build-sim"], cwd=ROOT,
                           capture_output=True, text=True, encoding="utf-8", errors="replace", env=env, timeout=timeout)
    except OSError as e:
        return None, f"cargo: {e}"
    if b.returncode != 0:
        return None, (b.stderr or b.stdout).strip()
    return target_dir() / "debug" / ("hh-sim.exe" if os.name == "nt" else "hh-sim"), ""
