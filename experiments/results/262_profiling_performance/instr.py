"""262's temporary timers: copies prof.rs.txt to crates/hh-core/src/prof.rs and wraps the
statements below (each must appear once) in `crate::prof::time(slot, name, || ...)`, plus
every `let` and call-valued field of `view::build_for`. hh-sim prints the report to stderr.
Run from the repo root on a clean tree; revert with `git checkout -- crates` and delete
crates/hh-core/src/prof.rs. Every edit is checked before any is written."""
import pathlib, re, shutil, sys

root = pathlib.Path.cwd()
here = pathlib.Path(__file__).resolve().parent

# (file, statement as written, timer name). A `let x = e;` times `e`; a call statement `f(..);` times the call.
WRAP = [
    ("crates/hh-core/src/rules.rs", "            self.tick(g);", "tick (advance)"),
    ("crates/hh-core/src/rules.rs", "        let mut h = g.clone();\n        match a {", "apply: state clone"),
    ("crates/hh-core/src/rules.rs", "        economy::fold_flow_average(self, g);", "t fold_flow_average"),
    ("crates/hh-core/src/rules.rs", "        let start = g.run.resources.clone();", "t start clone"),
    ("crates/hh-core/src/rules.rs", "            boredom::grow(self, g);", "t boredom::grow"),
    ("crates/hh-core/src/rules.rs", "        demand::update(self, g);", "t demand::update"),
    ("crates/hh-core/src/rules.rs", "        let free_energy = economy::produce_free(self, g);", "t produce_free"),
    ("crates/hh-core/src/rules.rs", "        programs::run(self, g);", "t programs::run"),
    ("crates/hh-core/src/rules.rs", "        economy::resolve(self, g, free_energy);", "t economy::resolve"),
    ("crates/hh-core/src/rules.rs", "        projects::drain(self, g);", "t projects::drain"),
    ("crates/hh-core/src/rules.rs", "        programs::note_day_net(g, &start);", "t note_day_net"),
    ("crates/hh-core/src/rules.rs", "        economy::clamp(self, g);", "t economy::clamp"),
    ("crates/hh-core/src/rules.rs", "        events::check(self, g);", "t events::check"),
    ("crates/hh-core/src/rules.rs", "        achievements::check(g);", "t achievements"),
    ("crates/hh-core/src/rules.rs", "            ideology::track(self, g);", "t ideology::track"),
    ("crates/hh-core/src/rules.rs", "        timeline::tick(self, g);", "t timeline::tick"),
    ("crates/hh-core/src/rules.rs", "        events::trim_activity(self, g);", "t trim_activity"),
    ("crates/hh-core/src/modules/timeline.rs", "    super::earth_tech::day(r, g);", "tl earth_tech::day"),
    ("crates/hh-core/src/modules/timeline.rs", "    crate::chronicle::day(r, g, false);", "tl chronicle::day"),
    ("crates/hh-core/src/modules/timeline.rs", "    super::scouts::day(r, g);\n    let t = g.saga.timeline.as_ref().expect(\"started above\");", "tl scouts::day"),
    ("crates/hh-core/src/view.rs", "    let mut next = r.peek(g);", "v next (peek)"),
]
SLOT0 = 0

def wrap(stmt, k, name):
    head = stmt.split("\n")[0]
    rest = stmt[len(head):]
    m = re.match(r"^(\s*)let (mut )?(\w+) = (.*);$", head)
    if m:
        return f"{m.group(1)}let {m.group(2) or ''}{m.group(3)} = crate::prof::time({k}, {name!r}, || {m.group(4)});".replace("'", '"') + rest
    m = re.match(r"^(\s*)(.*);$", head)
    return f"{m.group(1)}crate::prof::time({k}, {name!r}, || {m.group(2)});".replace("'", '"') + rest

files = {}
def text(f):
    if f not in files:
        files[f] = (root / f).read_text(encoding="utf-8")
    return files[f]

k = SLOT0
for f, stmt, name in WRAP:
    s = text(f)
    if s.count(stmt) != 1:
        sys.exit(f"{f}: {stmt!r} found {s.count(stmt)} times")
    files[f] = s.replace(stmt, wrap(stmt, k, name))
    k += 1

# view::build_for's parts
f = "crates/hh-core/src/view.rs"
s = text(f)
a = s.index("pub(crate) fn build_for(r: &Rules, g: &GameState, skip: bool) -> View {")
b = s.index("\n}\n", a)
out = []
for ln in s[a:b].split("\n"):
    m = re.match(r"^(    let (\w+) = )(.*);$", ln)
    if m and m.group(2) not in ("c", "same_run") and "crate::prof" not in ln:
        ln = f'{m.group(1)}crate::prof::time({k}, "v {m.group(2)}", || {m.group(3)});'
        k += 1
    m = re.match(r"^(        (\w+): )(.*\(.*\)),$", ln)
    if m and not m.group(3).startswith(("Fx::", "g.")):
        ln = f'{m.group(1)}crate::prof::time({k}, "v {m.group(2)}", || {m.group(3)}),'
        k += 1
    out.append(ln)
files[f] = s[:a] + "\n".join(out) + s[b:]
assert k <= 128, k

lib = "crates/hh-core/src/lib.rs"
s = text(lib)
assert s.count("pub mod battle;\n") == 1
files[lib] = s.replace("pub mod battle;\n", "pub mod battle;\npub mod prof;\n")
main = "crates/hh-sim/src/main.rs"
s = text(main)
anchor = "    match hh_sim::run(&args) {"
assert s.count(anchor) == 1
files[main] = s.replace(anchor, "    let r = hh_sim::run(&args);\n    eprint!(\"{}\", hh_core::prof::report());\n    match r {")

for f, s in files.items():
    (root / f).write_bytes(s.encode("utf-8"))
shutil.copy(here / "prof.rs.txt", root / "crates/hh-core/src/prof.rs")
print("ok", k, "timers")
