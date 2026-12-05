"""TEMP 262, after instr.py: sim players read the full view, and keel_etas is timed."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[2]
edits = [
    ("crates/hh-sim/src/main.rs", "    let r = hh_sim::run(&args);", "    hh_sim::agents::set_full_view(true);\n    let r = hh_sim::run(&args);"),
    ("crates/hh-core/src/view/swarm.rs", "    let etas = battle::fleet::keel_etas(", "    let etas = crate::prof::time(118, \"keel_etas\", || battle::fleet::keel_etas("),
    ("crates/hh-core/src/view/swarm.rs", "sw.points, output_per_year.mul_ratio(1, dpy));", "sw.points, output_per_year.mul_ratio(1, dpy)));"),
]
for f, a, b in edits:
    p = root / f
    s = p.read_text(encoding="utf-8")
    if s.count(a) != 1:
        sys.exit(f"{f}: {a!r}")
    p.write_bytes(s.replace(a, b).encode("utf-8"))
print("ok")
