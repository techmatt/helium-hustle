//! (463) `continue`, `break` and `breakpoint` (docs/rules/programs-blocks.md, *Continue and
//! break*). A program moves one line a day (430), so each `day` below is one costed line.

use super::support::{at, put_ok};
use super::{logic_open, outcomes, rules, set};
use crate::modules::{earth_tech, programs};
use crate::program_text::{complete, inline_lines, instructions, parse};
use crate::state::{Entry, GameState, LineOutcome as O, Op, Program};
use crate::{Action, Rules};

/// Sets program 0 to `text`, every line of which must read.
fn write(r: &Rules, g: &mut GameState, text: &str) {
    let p = parse(r, g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{text}: {:?}", p.lines);
    put_ok(r, g, p.entries);
}

/// A day with `credits` in stock; the line that took it.
fn day(r: &Rules, g: &mut GameState, credits: &str) -> usize {
    set(g, "credits", credits);
    set(g, "energy", "50");
    r.advance(g, 1);
    let ran = |o: &Option<O>| o.is_some_and(|o| o != O::Jumped);
    let lines: Vec<usize> = outcomes(g).iter().enumerate().filter(|(_, o)| ran(o)).map(|(i, _)| i).collect();
    // A loop line gets an outcome beside the day's line when its body goes round or ends:
    // of loop lines alone, the last is the day's.
    *lines
        .iter()
        .find(|&&i| !matches!(g.run.programs[0].entries[i].op, Op::While { .. } | Op::UntilDone {}) || lines.len() == 1)
        .unwrap_or(lines.last().unwrap())
}

fn days(r: &Rules, g: &mut GameState, credits: &[&str]) -> Vec<usize> {
    credits.iter().map(|c| day(r, g, c)).collect()
}

/// The brief's program: it restarts from its first line while Industry is below 1, then runs
/// its last line.
#[test]
fn a_top_level_continue_restarts_the_program() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    super::open_meta(&mut g);
    g.run.enabled_panels.insert(earth_tech::PANEL.into());
    write(&r, &mut g, "focus industry\nif industry tech level < 1\n  continue\nbuy land up to 120");
    assert_eq!(days(&r, &mut g, &["0"; 6]), [0, 1, 0, 1, 0, 1]);
    let first = earth_tech::thresholds(&r)[0];
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("industry".into(), first);
    earth_tech::advance(&r, &mut g);
    // The last check was true: one more restart, then on to the last line, and round again.
    assert_eq!(days(&r, &mut g, &["0"; 5]), [0, 1, 3, 0, 1]);
}

/// The wrap it stands for clears the pass's results and nothing else of the run.
#[test]
fn a_restart_is_the_wrap() {
    let r = rules();
    let mut g = logic_open(&r);
    write(&r, &mut g, "idle\ncontinue\nidle");
    let mut h = logic_open(&r);
    write(&r, &mut h, "idle");
    for _ in 0..3 {
        day(&r, &mut g, "0");
        day(&r, &mut h, "0");
        assert_eq!(outcomes(&g)[0], Some(O::Ran));
        assert_eq!(g.run.resources, h.run.resources);
        assert!(g.run.today.steps[&0].looped.is_none(), "no loop: no ↻");
    }
    // Nothing but free lines: the days idle, and nothing hangs.
    write(&r, &mut g, "# note\ncontinue\nidle");
    r.advance(&mut g, 3);
    assert!(at(&g) < 2, "never past the continue");
    write(&r, &mut g, "continue\nbreakpoint");
    r.advance(&mut g, 3);
    let tip = r.view(&g).programs[0].status.clone().unwrap().tip;
    assert!(tip.contains("no lines to run"), "{tip}");
}

/// Every line done, the block still goes round while its `continue` is reached; it ends on the
/// first pass that doesn't reach it.
#[test]
fn a_continue_holds_an_until_done() {
    let r = rules();
    let mut g = logic_open(&r);
    write(&r, &mut g, "until done:\n  idle\n  if credits < 100\n    continue\n  2x idle\nidle");
    assert_eq!(days(&r, &mut g, &["0"; 5]), [0, 1, 2, 1, 2]);
    assert_eq!(g.run.today.steps[&0].looped, None);
    assert_eq!(at(&g), 3, "on the continue: free, tomorrow's step passes it");
    assert_eq!(day(&r, &mut g, "500"), 1);
    assert_eq!(g.run.today.steps[&0].looped, Some(0), "went round: the ↻");
    assert_eq!(outcomes(&g)[4], Some(O::Jumped));
    assert_eq!(days(&r, &mut g, &["500"; 4]), [2, 4, 4, 5], "the block ended");
}

/// A failed line's mark goes with the pass a `continue` ends: the fresh pass starts clean.
#[test]
fn a_continue_starts_the_pass_afresh() {
    let r = rules();
    let mut g = logic_open(&r);
    write(&r, &mut g, "until done:\n  if credits < 100\n    build solar panel\n    continue\n  idle\nidle");
    assert_eq!(days(&r, &mut g, &["0"; 3]), [0, 1, 2]);
    assert!(g.run.programs[0].unfinished.contains(&0), "the build failed");
    assert_eq!(days(&r, &mut g, &["500"; 3]), [1, 4, 5]);
}

/// In a `while`, `continue` checks the condition, and an outer `while`'s, as going round does.
#[test]
fn a_continue_checks_its_while() {
    let r = rules();
    let mut g = logic_open(&r);
    write(&r, &mut g, "while credits < 100\n  if energy > 0\n    continue\n  idle\nidle");
    assert_eq!(days(&r, &mut g, &["0", "0", "0"]), [0, 1, 1]);
    assert_eq!(day(&r, &mut g, "500"), 4, "false: past the block");
    // The outer loop's condition turned false: both are left.
    write(&r, &mut g, "while credits < 100\n  until done:\n    if energy > 0\n      continue\n  idle\n2x idle");
    assert_eq!(days(&r, &mut g, &["0", "0", "0", "0"]), [0, 1, 2, 2]);
    assert_eq!(day(&r, &mut g, "500"), 5);
}

#[test]
fn a_break_leaves_the_innermost_loop() {
    let r = rules();
    let mut g = logic_open(&r);
    // An endless while, left by a break under an `if`; the skipped line shows jumped.
    write(&r, &mut g, "while energy > 0\n  if credits > 100\n    break\n  idle\n2x idle");
    assert_eq!(days(&r, &mut g, &["0", "0", "0", "0", "500"]), [0, 1, 3, 1, 3]);
    assert_eq!(days(&r, &mut g, &["500", "500"]), [1, 4]);
    assert_eq!(outcomes(&g)[3], Some(O::Jumped));
    // An inner block broken out of, its failed line's mark still the outer pass's.
    let text = "until done:\n  until done:\n    build solar panel\n    if energy > 0\n      break\n  idle\n2x idle";
    write(&r, &mut g, text);
    assert_eq!(days(&r, &mut g, &["0"; 5]), [0, 1, 2, 3, 5]);
    set(&mut g, "titanium", "20");
    assert_eq!(days(&r, &mut g, &["100000"; 5]), [1, 2, 3, 5, 6], "a clean outer pass ends it");
    // The last line of an outer body: the outer loop goes round.
    write(&r, &mut g, "while credits < 100\n  while energy > 0\n    idle\n    break\nidle");
    assert_eq!(days(&r, &mut g, &["0"; 5]), [0, 1, 2, 1, 2]);
    assert_eq!(day(&r, &mut g, "500"), 4);
}

/// What either skips counts neither way: the goal under it holds no enclosing block.
#[test]
fn lines_a_jump_skips_hold_no_block() {
    let r = rules();
    let mut g = logic_open(&r);
    let text =
        "until done:\n  while energy > 0\n    if credits < 100\n      break\n    build solar panel up to 50\nidle";
    write(&r, &mut g, text);
    assert_eq!(days(&r, &mut g, &["0"; 4]), [0, 1, 2, 5]);
    // In a body an `if` skipped, a goal past a jump the pass would take counts neither way; one
    // before it holds the block.
    let skipped = |first: &str, then: &str| {
        let mut g = logic_open(&r);
        let text =
            format!("until done:\n  if credits > 100\n{first}    if energy > 0\n      break\n{then}  idle\nidle");
        write(&r, &mut g, &text);
        days(&r, &mut g, &["0"; 4])
    };
    let goal = "    build solar panel up to 50\n";
    assert_eq!(skipped("", goal), [0, 1, 5, 6]);
    assert_eq!(skipped(goal, ""), [0, 1, 5, 1]);
}

/// A `break` with no loop is an error on its line; both open with Conditional Logic, never in
/// braces, and `breakpoint` is open from the start.
#[test]
fn where_each_line_may_stand() {
    let r = rules();
    let mut g = logic_open(&r);
    let p = parse(&r, &g, "break\nif credits > 0\n  break\nwhile credits > 0\n  break\ncontinue\ncontinue now");
    let status: Vec<&str> = p.lines.iter().map(|l| l.status).collect();
    assert_eq!(status, ["red", "ok", "red", "ok", "ok", "ok", "red"]);
    assert!(p.lines[0].reason.as_ref().unwrap().starts_with("a break needs a while or until done"));
    assert_eq!(p.entries[0].op, Op::Unparsed { text: "break".into() });
    put_ok(&r, &mut g, p.entries.clone());
    let errors = r.view(&g).programs[0].errors.clone();
    assert_eq!(errors[0], p.lines[0].reason, "Blocks shows it too");
    let refused = Action::SetProgram { program: 0, entries: vec![Entry::new(Op::Break {})] };
    assert!(r.apply(&mut g, &refused).is_err());
    for code in ["break", "idle; continue"] {
        assert!(inline_lines(code).unwrap_err().contains("no continue or break"), "{code}");
    }
    assert_eq!(inline_lines("breakpoint").unwrap(), [Entry::new(Op::Breakpoint {})]);
    let new = r.new_game(1);
    for op in [Op::Continue {}, Op::Break {}] {
        assert_eq!(programs::locked(&r, &new, &Entry::new(op)).as_deref(), Some(programs::IF_LOCKED));
    }
    assert_eq!(programs::locked(&r, &new, &Entry::new(Op::Breakpoint {})), None);
    // Locked, a `continue` is passed over like any locked line.
    let mut new = r.new_game(1);
    put_ok(&r, &mut new, vec![Entry::new(Op::Continue {}), Entry::command("idle", 1)]);
    assert_eq!(day(&r, &mut new, "0"), 1);
}

/// The instruction list offers `break` only where one reads, and Tab completes each word.
#[test]
fn the_list_and_completion_offer_them() {
    let r = rules();
    let g = logic_open(&r);
    let text = "while credits > 0\n  idle\nidle";
    let offered = |cursor: usize| -> Vec<String> {
        let groups = instructions(&r, &g, text, cursor);
        let flow = &groups.last().unwrap().items;
        flow.iter().map(|i| i.text.clone()).filter(|t| t.contains("break") || t == "continue").collect()
    };
    assert_eq!(offered(0), ["continue", "break", "breakpoint"], "on the while line: into its body");
    assert_eq!(offered(1), ["continue", "break", "breakpoint"]);
    assert_eq!(offered(2), ["continue", "breakpoint"]);
    let rest = |text: &str, line: usize| complete(&r, &g, text, line).map(|c| c.insert);
    assert_eq!(rest("while credits > 0\n  bre", 1).as_deref(), Some("ak"));
    assert_eq!(rest("while credits > 0\n  break", 1), None);
    assert_eq!(rest("bre", 0).as_deref(), Some("akpoint"));
    assert_eq!(rest("break", 0).as_deref(), Some("point"));
    assert_eq!(rest("cont", 0).as_deref(), Some("inue"));
}

/// A `break` in an old save (the pause, before 463) is the new `break`: with no loop it loads as
/// text with its error, and one in a saved inline load likewise. The program loads whole,
/// plays, loads from the Library and takes an edit.
#[test]
fn a_saved_break_with_no_loop_loads_as_an_error() {
    let r = rules();
    let mut g = logic_open(&r);
    write(&r, &mut g, "idle\nbreakpoint\nwhile energy > 0\n  breakpoint\n  2x idle\nload {idle; breakpoint} into B");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Old".into() }).unwrap();
    let json = serde_json::to_string(&g).unwrap();
    assert_eq!(serde_json::from_str::<GameState>(&json).unwrap(), g, "a program that fits is read as it is");
    let old = json.replace("breakpoint\"", "break\"").replace("; breakpoint", "; break");
    let mut g: GameState = serde_json::from_str(&old).unwrap();
    let ops = |g: &GameState| g.run.programs[0].entries.iter().map(|e| e.op.clone()).collect::<Vec<_>>();
    assert_eq!(ops(&g)[1], Op::Unparsed { text: "break".into() });
    assert_eq!(ops(&g)[3], Op::Break {});
    assert_eq!(ops(&g)[5], Op::Unparsed { text: "load {idle; break} into B".into() });
    let errors = r.view(&g).programs[0].errors.clone();
    assert!(errors[1].as_ref().unwrap().starts_with("a break needs"), "{errors:?}");
    assert!(errors[5].as_ref().unwrap().contains("no continue or break"), "{errors:?}");
    assert_eq!(days(&r, &mut g, &["0"; 4]), [0, 2, 0, 2]);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(ops(&g).len(), 6);
    let mut fixed = g.run.programs[0].entries.clone();
    fixed[1].op = Op::Breakpoint {};
    put_ok(&r, &mut g, fixed);
    assert_eq!(days(&r, &mut g, &["0"; 2]), [0, 2]);
    assert_eq!(g.run.today.breakpoints.0, [(0, 1)], "it pauses");
}

/// Edits around the pointer: whichever line is added, taken out or moved while it stands in a
/// loop, the pointer is on a line and the next days play.
#[test]
fn an_edit_in_a_loop_leaves_a_legal_pointer() {
    let r = rules();
    let text = "until done:\n  idle\n  if credits < 100\n    continue\n  while energy > 0\n    idle\n    break\nidle";
    let mut start = logic_open(&r);
    write(&r, &mut start, text);
    let lines = start.run.programs[0].entries.clone();
    let legal = |g: &mut GameState, what: &str| {
        let ok = |p: &Program| (p.entry as usize) < p.entries.len();
        assert!(ok(&g.run.programs[0]), "{what}");
        for _ in 0..4 {
            day(&r, g, "500");
            assert!(ok(&g.run.programs[0]), "{what}");
        }
    };
    for stop in 1..12 {
        let mut g = start.clone();
        for d in 0..stop {
            set(&mut g, "credits", if d < 5 { "0" } else { "500" });
            r.advance(&mut g, 1);
        }
        for k in 0..lines.len() {
            // Taken out, where the rest still stands.
            let mut without = lines.clone();
            without.remove(k);
            let from = (0..lines.len() as u32).filter(|&i| i != k as u32).map(Some).collect();
            let mut h = g.clone();
            if r.apply(&mut h, &Action::EditProgram { program: 0, entries: without, from }).is_ok() {
                legal(&mut h, &format!("day {stop}, line {k} out"));
            }
            // A jump put in above it.
            for op in [Op::Continue {}, Op::Break {}, Op::Breakpoint {}] {
                let what = format!("day {stop}, {op:?} at {k}");
                let mut with = lines.clone();
                with.insert(k, Entry { op, depth: lines[k].depth, var: None });
                let from = (0..lines.len() as u32 + 1)
                    .map(|i| match i.cmp(&(k as u32)) {
                        std::cmp::Ordering::Less => Some(i),
                        std::cmp::Ordering::Equal => None,
                        std::cmp::Ordering::Greater => Some(i - 1),
                    })
                    .collect();
                let mut h = g.clone();
                if r.apply(&mut h, &Action::EditProgram { program: 0, entries: with, from }).is_ok() {
                    let p = &h.run.programs[0];
                    assert!((p.entry as usize) < p.entries.len(), "{what}");
                    for _ in 0..4 {
                        set(&mut h, "credits", "500");
                        r.advance(&mut h, 1);
                    }
                }
            }
        }
    }
}
