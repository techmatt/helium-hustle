//! `while` blocks and nesting (311; docs/rules/programs-blocks.md, and programs.md, *Running*).
//! A program moves one line a day whatever its processors (430), so each `advance` below is one
//! line.

use super::{f, logic_open, outcomes, rules, set};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::{Action, Rules};

fn rich() -> Condition {
    Condition { first: Clause::new(Reading::Amount { resource: "credits".into() }, Cmp::Gt, f("1000")), rest: None }
}

fn poor() -> Condition {
    Condition { first: Clause::new(Reading::Amount { resource: "credits".into() }, Cmp::Lt, f("1000")), rest: None }
}

fn wh(c: Condition) -> Entry {
    Entry::new(Op::While { when: c })
}

fn idle(n: u32) -> Entry {
    Entry::command("idle", n)
}

fn put(r: &Rules, g: &mut GameState, entries: Vec<Entry>) {
    super::support::put(r, g, entries).unwrap();
}

/// One day (one step) with credits set first: rich or poor.
fn day(r: &Rules, g: &mut GameState, rich: bool) {
    set(g, "credits", if rich { "1000000" } else { "0" });
    r.advance(g, 1);
}

fn at(g: &GameState) -> (u32, u32) {
    (g.run.programs[0].entry, g.run.programs[0].step)
}

#[test]
fn a_false_while_skips_its_body_in_its_one_step() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1).indent(), idle(1)]);
    day(&r, &mut g, false);
    assert_eq!(outcomes(&g)[..3], [Some(O::False), Some(O::Jumped), Some(O::Jumped)]);
    assert_eq!(at(&g), (3, 0));
}

#[test]
fn a_while_checks_after_each_step_and_goes_round_from_its_bodys_end() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1).indent(), idle(1)]);
    // True: its step, into the body.
    day(&r, &mut g, true);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    assert_eq!(at(&g), (1, 0));
    day(&r, &mut g, true);
    assert_eq!(at(&g), (2, 0));
    // Still true at the body's end: back to the body's first line, not the while.
    day(&r, &mut g, true);
    assert_eq!(at(&g), (1, 0));
    let s = r.view(&g).programs[0].status.clone().unwrap();
    assert_eq!(s.looping, Some(0));
    assert!(s.tip.contains("looping: while credits > 1000 (line 1)"), "{}", s.tip);
    // False after a body line: out at once, past the body, mid-body or not.
    day(&r, &mut g, false);
    assert_eq!(at(&g), (3, 0));
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, None, "no loop today");
    day(&r, &mut g, false);
    assert_eq!(at(&g), (0, 0));
}

#[test]
fn a_while_checked_again_in_its_body_shows_that_check_today() {
    // 322: the gutter read "not run" on a `while` whose body looped all day.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1)]);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    // Went round: its condition held at the body's end.
    assert_eq!(outcomes(&g)[0], Some(O::True));
    // Turned false after a body step: out, and the while reads false today.
    day(&r, &mut g, false);
    assert_eq!(at(&g), (2, 0));
    assert_eq!(outcomes(&g)[0], Some(O::False));
}

#[test]
fn the_loop_mark_follows_its_while_through_an_edit() {
    // 322: the tab's ↻ kept a pre-edit line index.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1).indent()]);
    for _ in 0..3 {
        day(&r, &mut g, true);
    }
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(0));
    let mut entries = g.run.programs[0].entries.clone();
    entries.insert(0, idle(1));
    let from = vec![None, Some(0), Some(1), Some(2)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!(g.run.today.steps[&0].looped, Some(1), "moved with its line");
    // Its line gone, the mark goes with it.
    let entries = vec![idle(1), idle(1)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from: vec![Some(0), Some(2)] }).unwrap();
    assert_eq!(g.run.today.steps[&0].looped, None);
}

#[test]
fn a_repeat_in_a_while_is_checked_after_each_run() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(rich()), idle(3).indent(), idle(1)]);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    assert_eq!(at(&g), (1, 1), "one of three runs done");
    // A failed or done run still takes its step; here the condition turns false: the
    // pass ends after this run, not after all three.
    day(&r, &mut g, false);
    assert_eq!(at(&g), (2, 0));
    assert_eq!(g.run.programs[0].repeats[&1].done, 2);
    // Back in, the repeat starts a fresh pass.
    day(&r, &mut g, false);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    assert_eq!(at(&g), (1, 1));
    assert_eq!(g.run.programs[0].repeats[&1].done, 1);
}

#[test]
fn an_empty_while_waits_on_its_own_line() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![idle(1), wh(poor()), idle(1)]);
    day(&r, &mut g, false);
    for _ in 0..3 {
        day(&r, &mut g, false);
        assert_eq!(at(&g), (1, 0), "waiting");
        assert_eq!(outcomes(&g)[1], Some(O::True));
    }
    day(&r, &mut g, true);
    assert_eq!(at(&g), (2, 0));
}

#[test]
fn an_empty_wait_shows_as_looping() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![wh(poor()), idle(1)]);
    day(&r, &mut g, false);
    day(&r, &mut g, false);
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(0));
}

#[test]
fn a_body_of_free_lines_idles_while_true_and_ends_when_false() {
    let r = rules();
    let mut g = logic_open(&r);
    let note = Entry::new(Op::Note { text: "later".into() }).indent();
    put(&r, &mut g, vec![idle(1), wh(rich()), note, idle(1)]);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    assert_eq!(at(&g), (2, 0));
    // True: nothing in the body costs a step, so the day idles, going round.
    day(&r, &mut g, true);
    assert_eq!(g.run.today.steps.get(&0).map_or(0, |t| t.taken), 0);
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(1));
    // False: going round checks the while, so the pointer leaves the body.
    day(&r, &mut g, false);
    assert_eq!(outcomes(&g)[3], Some(O::Ran));
    assert_eq!(at(&g), (0, 0));
}

#[test]
fn blocks_nest_an_if_and_a_while_in_a_while() {
    let r = rules();
    let mut g = logic_open(&r);
    // 0 while rich
    // 1   if poor
    // 2     idle
    // 3   else
    // 4     idle
    // 5   while rich
    // 6     idle
    // 7 idle
    put(
        &r,
        &mut g,
        vec![
            wh(rich()),
            Entry::new(Op::If { when: poor() }).indent(),
            idle(1).indent().indent(),
            Entry::new(Op::Else {}).indent(),
            idle(1).indent().indent(),
            wh(rich()).indent(),
            idle(1).indent().indent(),
            idle(1),
        ],
    );
    day(&r, &mut g, true);
    assert_eq!(at(&g), (1, 0));
    // The if is false: into the else's body.
    day(&r, &mut g, true);
    assert_eq!(at(&g), (4, 0));
    day(&r, &mut g, true);
    assert_eq!(at(&g), (5, 0));
    // The inner while: true, then round its own body.
    day(&r, &mut g, true);
    assert_eq!(at(&g), (6, 0));
    day(&r, &mut g, true);
    assert_eq!(at(&g), (6, 0));
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(5));
    // False: the outer while is checked first and left, the inner with it.
    day(&r, &mut g, false);
    assert_eq!(at(&g), (7, 0));
}

#[test]
fn the_inner_while_ending_sends_the_outer_round() {
    let r = rules();
    let mut g = logic_open(&r);
    let dawn =
        Condition { first: Clause::new(Reading::Amount { resource: "credits".into() }, Cmp::Gt, f("10")), rest: None };
    // 0 while credits > 10
    // 1   idle
    // 2   while credits > 1000
    // 3     idle
    // 4 idle
    put(&r, &mut g, vec![wh(dawn), idle(1).indent(), wh(rich()).indent(), idle(1).indent().indent(), idle(1)]);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    day(&r, &mut g, true);
    assert_eq!(at(&g), (3, 0));
    // Credits 500: the inner one ends, the outer still holds: round the outer body.
    set(&mut g, "credits", "500");
    r.advance(&mut g, 1);
    assert_eq!(at(&g), (1, 0));
    assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(0));
}

#[test]
fn several_processors_move_through_a_while_a_line_a_day() {
    let r = rules();
    let mut g = logic_open(&r);
    super::support::own(&mut g, "data_center", 3);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 3 }).unwrap();
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1).indent(), idle(1)]);
    // 430: the while is checked once and costs the day, whatever the processors.
    set(&mut g, "credits", "1000000");
    r.advance(&mut g, 1);
    assert_eq!(g.run.today.steps[&0].taken, 1);
    assert_eq!(at(&g), (1, 0));
    // Each body line runs three times on its day; the body's end goes round to line 1.
    r.advance(&mut g, 1);
    assert_eq!(g.run.today.steps[&0].taken, 3);
    assert_eq!(at(&g), (2, 0));
    r.advance(&mut g, 1);
    assert_eq!(at(&g), (1, 0));
    // False: line 1 runs, the check after the day sends the pointer past the body.
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    assert_eq!(outcomes(&g)[0], Some(O::False));
    assert_eq!(at(&g), (3, 0));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[3], Some(O::Ran));
    assert_eq!(at(&g), (0, 0));
}

#[test]
fn a_locked_while_passes_over_its_body_free() {
    let r = rules();
    // Program logic, but not Conditional Logic: `while` is locked, as `if` is.
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    put(&r, &mut g, vec![wh(rich()), idle(1).indent(), idle(1)]);
    assert!(r.view(&g).programs[0].locked[0].as_deref().is_some_and(|w| w.contains("Conditional Logic")));
    day(&r, &mut g, true);
    assert_eq!(outcomes(&g)[2], Some(O::Ran));
    assert_eq!(g.run.today.steps[&0].taken, 1);
}

#[test]
fn a_while_reads_and_writes_as_text_nested() {
    let r = rules();
    let g = logic_open(&r);
    let text = "while credits < 3000\n  if energy < 20%\n    idle\n  else\n    sell cloud compute\nintrospect\n";
    let p = crate::program_text::parse(&r, &g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    assert_eq!(p.entries.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 1, 2, 1, 2, 0]);
    assert_eq!(crate::program_text::to_text(&p.entries), text);
    // Four-space indents read the same.
    let wide = text.replace("    ", "        ").replace("\n  ", "\n    ");
    assert_eq!(crate::program_text::parse(&r, &g, &wide).entries, p.entries);
}
