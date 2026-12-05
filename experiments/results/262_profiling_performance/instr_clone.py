"""262's temporary clone timers, after instr.py: in `Rules::peek`, times the state copy and
(as extra copies, for the split) its large parts. Revert as instr.py says."""
import pathlib, sys

root = pathlib.Path.cwd()
f = root / "crates/hh-core/src/rules.rs"
s = f.read_text(encoding="utf-8")
old = """    pub(crate) fn peek(&self, g: &GameState) -> GameState {
        let mut h = g.clone();"""
new = """    pub(crate) fn peek(&self, g: &GameState) -> GameState {
        crate::prof::time(120, "c career.log", || g.career.log.clone());
        crate::prof::time(121, "c career (all)", || g.career.clone());
        crate::prof::time(122, "c run", || g.run.clone());
        crate::prof::time(123, "c saga", || g.saga.clone());
        crate::prof::time(124, "c saga.history", || g.saga.history.clone());
        crate::prof::time(125, "c saga.timeline", || g.saga.timeline.clone());
        crate::prof::time(126, "c rng", || g.rng.clone());
        crate::prof::time(127, "c run.activity", || g.run.activity.clone());
        let mut h = crate::prof::time(119, "c state (peek)", || g.clone());"""
if s.count(old) != 1:
    sys.exit("peek anchor")
f.write_bytes(s.replace(old, new).encode("utf-8"))
print("ok")
