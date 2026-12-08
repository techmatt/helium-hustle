"""297's second variants: nofringe (Fringe ticked only until its first row is reached),
pg20 (20 Proving Grounds). Each built release to out/297_paged_fixes/bin/gen_<name>.exe;
sources restored after. Run from the worktree root."""
import os
import shutil
import subprocess

GEN = "crates/hh-sim/src/agents/generalist.rs"
CASES = "crates/hh-sim/src/agents/generalist/cases.rs"
orig = {p: open(p, encoding="utf-8").read() for p in (GEN, CASES)}

FRINGE_OLD = "        want.extend(et.tracks.iter().filter(|t| t.locked.is_none() && !t.passive).map(|t| t.id));\n"
FRINGE_NEW = (
    "        if !reached(\"fringe_first\") || want.is_empty() {\n"
    "            want.extend(et.tracks.iter().filter(|t| t.locked.is_none() && !t.passive).map(|t| t.id));\n"
    "        }\n"
)

def nofringe(files):
    assert FRINGE_OLD in files[GEN]
    files[GEN] = files[GEN].replace(FRINGE_OLD, FRINGE_NEW)

def pg20(files):
    old = 'Case::Build { building: "proving_grounds", upto: 12,'
    assert old in files[CASES]
    files[CASES] = files[CASES].replace(old, 'Case::Build { building: "proving_grounds", upto: 20,')

env = dict(os.environ, CARGO_BUILD_JOBS="4")
try:
    for name, f in {"nofringe": nofringe, "pg20": pg20}.items():
        files = dict(orig)
        f(files)
        for p, s in files.items():
            open(p, "w", encoding="utf-8", newline="\n").write(s)
        subprocess.run(["cargo", "build", "--release", "-p", "hh-sim"], check=True, env=env)
        shutil.copy("target/release/hh-sim.exe", f"out/297_paged_fixes/bin/gen_{name}.exe")
        print("BUILT", name, flush=True)
finally:
    for p, s in orig.items():
        open(p, "w", encoding="utf-8", newline="\n").write(s)
print("EXIT 0")
