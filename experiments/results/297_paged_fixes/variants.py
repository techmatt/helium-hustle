"""Builds the generalist's ablation binaries (297): each a one-row change to cases.rs,
built release, copied to out/297_paged_fixes/bin/gen_<name>.exe; cases.rs restored after.
Run from the worktree root: python out/297_paged_fixes/variants.py"""
import os
import shutil
import subprocess

CASES = "crates/hh-sim/src/agents/generalist/cases.rs"
orig = open(CASES, encoding="utf-8").read()

CORTEX_NEW = '"logic-root", "logistics-head", "serenity-cap", "rhetoric-income",'
PG = 'Case::Build { building: "proving_grounds", upto: 12,'
ET1 = '    Case::TrackFirst { upgrade: "total_mobilization",'
ET2 = '    Case::TrackFirst { upgrade: "aegis_program",'

def nocortex(s):
    # The old order: the three back in their sector places.
    s = s.replace(CORTEX_NEW, '"rhetoric-income",')
    s = s.replace('"rhetoric-promote", "logic-rational",', '"rhetoric-promote", "logic-root", "logic-rational",')
    s = s.replace('"logistics-steady", "logistics-gather",', '"logistics-steady", "logistics-head", "logistics-gather",')
    s = s.replace('"logistics-titanium", "serenity-humanist",', '"logistics-titanium", "serenity-cap", "serenity-humanist",')
    return s

def nopg(s):
    return s.replace(PG, 'Case::Build { building: "proving_grounds", upto: 0,')

def noet(s):
    return s.replace(ET1, '    // ' + ET1.strip()).replace(ET2, '    // ' + ET2.strip())

def intro10(s):
    return s.replace('command: "introspect", share: 25,', 'command: "introspect", share: 10,')

VARIANTS = {"nocortex": nocortex, "nopg": nopg, "noet": noet, "intro10": intro10}
env = dict(os.environ, CARGO_BUILD_JOBS="3")
try:
    for name, f in VARIANTS.items():
        s = f(orig)
        assert s != orig, name
        open(CASES, "w", encoding="utf-8", newline="\n").write(s)
        subprocess.run(["cargo", "build", "--release", "-p", "hh-sim"], check=True, env=env)
        shutil.copy("target/release/hh-sim.exe", f"out/297_paged_fixes/bin/gen_{name}.exe")
        print("BUILT", name, flush=True)
finally:
    open(CASES, "w", encoding="utf-8", newline="\n").write(orig)
print("EXIT 0")
