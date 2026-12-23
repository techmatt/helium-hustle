//! (413) Each program line's last result this pass (docs/rules/programs-results.md, *This pass*): the
//! editor's grip tint. Display only: never saved, never in a fingerprint. A program moves
//! one line a day (430), so each `advance` below is one line.

use super::support::put;
use super::{logic_open, rules, set};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, Op, Reading, ResultKind as K};
use crate::{Action, Rules};

fn kinds(r: &Rules, g: &GameState) -> Vec<Option<K>> {
    crate::view::build(r, g).programs[0].results.iter().map(|x| x.as_ref().map(|v| v.kind)).collect()
}

fn one_processor(r: &Rules, g: &mut GameState) {
    r.apply(g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
}

/// The brief's case: a Build it can't afford fails (red), a Sell that runs succeeds (green);
/// the pass shows whole while the pointer waits at the top, and the next pass's first step
/// clears the rest.
#[test]
fn a_failing_build_and_a_selling_line_show_until_the_next_pass_starts() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    set(&mut g, "credits", "0");
    let build = Entry::new(Op::Build { building: "solar_panel".into(), up_to: None });
    put(&r, &mut g, vec![build, Entry::command("cloud_compute", 1), Entry::command("idle", 1)]).unwrap();
    assert_eq!(kinds(&r, &g), [None, None, None]);
    set(&mut g, "energy", "100");
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), None, None]);
    let v = crate::view::build(&r, &g);
    let short = v.programs[0].results[0].as_ref().and_then(|x| x.short.as_ref()).expect("says what it was short of");
    assert_eq!(short.resource, "credits");
    set(&mut g, "energy", "100");
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[0].entry, 0, "wrapped to the top");
    assert_eq!(kinds(&r, &g), [Some(K::Failed), Some(K::Success), Some(K::Success)], "the pass shows whole");
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), None, None], "a new pass: only its first line so far");
}

/// A trailing note: the step that passes it wraps and runs the top line, starting the new pass
/// at once, so the top line's fresh result stays and the old pass's go.
#[test]
fn a_wrap_through_a_trailing_note_keeps_the_new_passs_first_result() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    set(&mut g, "credits", "0");
    let build = Entry::new(Op::Build { building: "solar_panel".into(), up_to: None });
    let note = Entry::new(Op::Note { text: "the end".into() });
    put(&r, &mut g, vec![build, Entry::command("idle", 1), note]).unwrap();
    for _ in 0..2 {
        set(&mut g, "credits", "0");
        r.advance(&mut g, 1);
    }
    assert_eq!(kinds(&r, &g), [Some(K::Failed), Some(K::Success), None]);
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), None, None], "the new pass: the Build ran again, Idle not yet");
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), Some(K::Success), None], "the Build's result stays through its pass");
}

/// (425) A locked line at the bottom: the step that passes it wraps and runs the top line.
/// Its red stays (the wrap inside that step keeps what the step itself marked), and so does
/// every line's of a program that is locked throughout; a tab of `breakpoint` lines and notes
/// has no line to run.
#[test]
fn a_locked_last_line_stays_red_through_the_wrap() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    // Dream is not researched in a new game: its line is locked, passed over free.
    put(&r, &mut g, vec![Entry::command("idle", 1), Entry::command("dream", 1)]).unwrap();
    assert!(crate::view::build(&r, &g).programs[0].locked[1].is_some(), "Dream is locked");
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Success), None]);
    for _ in 0..3 {
        r.advance(&mut g, 1);
        assert_eq!(kinds(&r, &g), [Some(K::Success), Some(K::Failed)], "the locked line reads failed");
    }
    put(&r, &mut g, vec![Entry::command("dream", 1), Entry::command("dream", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), Some(K::Failed)], "every line locked: all red");
    let note = Entry::new(Op::Note { text: "x".into() });
    put(&r, &mut g, vec![Entry::new(Op::Breakpoint {}), note]).unwrap();
    r.advance(&mut g, 1);
    let status = crate::view::build(&r, &g).programs[0].status.clone().expect("a tab with a processor has a light");
    assert!(status.tip.contains("no lines to run"), "{}", status.tip);
}

/// An edit: a line edited into another loses its result; one kept keeps it.
#[test]
fn an_edited_line_loses_its_result() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    put(&r, &mut g, vec![Entry::command("idle", 1), Entry::command("idle", 1), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(kinds(&r, &g), [Some(K::Success), Some(K::Success), None]);
    let entries = vec![Entry::command("idle", 1), Entry::command("cloud_compute", 1), Entry::command("idle", 1)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from: vec![Some(0), Some(1), Some(2)] }).unwrap();
    assert_eq!(kinds(&r, &g), [Some(K::Success), None, None]);
}

/// (458) A repeat's count raised mid-pass, or its row indented, keeps the pass's result: the
/// failed day still counts.
#[test]
fn a_changed_count_keeps_the_passs_result() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    put(&r, &mut g, vec![Entry::command("buy_ice", 3), Entry::command("idle", 1)]).unwrap();
    set(&mut g, "energy", "100");
    g.run.resources.insert("credits".into(), crate::Fx::ZERO);
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Failed), None]);
    let entries = vec![Entry::command("buy_ice", 4), Entry::command("idle", 1)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from: vec![Some(0), Some(1)] }).unwrap();
    assert_eq!(kinds(&r, &g), [Some(K::Failed), None]);
}

/// (328) A count from a variable: the pass's runs are out of the variable's value.
#[test]
fn a_variable_count_is_the_runs_a_partial_counts() {
    let r = rules();
    let mut g = logic_open(&r);
    super::open_meta(&mut g);
    one_processor(&r, &mut g);
    r.apply(&mut g, &Action::SetVariable { name: "BATCH".into(), value: crate::Fx::from_int(3) }).unwrap();
    let line = Entry { var: Some("BATCH".into()), ..Entry::command("buy_ice", 1) };
    put(&r, &mut g, vec![line, Entry::command("idle", 1)]).unwrap();
    let price = crate::content::content().command("buy_ice").unwrap().costs["credits"];
    g.run.resources.insert("credits".into(), price);
    set(&mut g, "energy", "100");
    r.advance(&mut g, 3);
    let v = crate::view::build(&r, &g);
    let res = v.programs[0].results[0].as_ref().expect("the Buy ran");
    assert_eq!((res.kind, res.ran, res.count), (K::Partial, Some(1), Some(3)));
}

/// Display only: a save leaves the results out and a fingerprint never sees them.
#[test]
fn results_are_never_saved_and_move_no_fingerprint() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    put(&r, &mut g, vec![Entry::command("idle", 1), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(kinds(&r, &g), [Some(K::Success), None]);
    let mut cleared = g.clone();
    cleared.run.programs[0].results = Default::default();
    assert_eq!(g.fingerprint(), cleared.fingerprint());
    let json = g.to_json();
    assert!(!json.contains("results"), "a save holds no results");
    let back = GameState::from_json(&json).unwrap();
    assert_eq!(kinds(&r, &back), [None, None]);
}

/// A repeated Buy that runs once of three is partial; blocks have no result; Restart clears.
#[test]
fn a_part_done_repeat_is_partial_blocks_have_none_and_restart_clears() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    let rich = Condition {
        first: Clause::new(Reading::Amount { resource: "credits".into() }, Cmp::Ge, crate::Fx::ZERO),
        rest: None,
    };
    put(&r, &mut g, vec![Entry::new(Op::If { when: rich }), Entry::command("buy_ice", 3).indent()]).unwrap();
    // Credits for one Buy Ice only.
    let price = crate::content::content().command("buy_ice").unwrap().costs["credits"];
    g.run.resources.insert("credits".into(), price);
    set(&mut g, "energy", "100");
    r.advance(&mut g, 4);
    let v = crate::view::build(&r, &g);
    let res = v.programs[0].results[1].as_ref().expect("the Buy ran");
    assert_eq!((res.kind, res.ran, res.count), (K::Partial, Some(1), Some(3)));
    assert_eq!(kinds(&r, &g)[0], None, "an `if` never has a result");
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    assert_eq!(kinds(&r, &g), [None, None]);
}
