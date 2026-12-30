//! (413) Each program line's last result this pass (docs/rules/programs-results.md, *This pass*): the
//! editor's grip tint. Display only: never saved, never in a fingerprint. A program moves
//! one line a day (430), so each `advance` below is one line.

use super::support::{put, var};
use super::{all_lines_open, logic_open, rules, set};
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
    assert!(status.words().contains("no lines to run"), "{}", status.words());
}

fn notes(r: &Rules, g: &GameState) -> Vec<Option<K>> {
    crate::view::build(r, g).programs[0].kept.iter().map(|x| x.as_ref().map(|v| v.kind)).collect()
}

fn unaffordable_build() -> Entry {
    Entry::new(Op::Build { building: "solar_panel".into(), up_to: None })
}

/// (543) A failed line's note outlives the wrap (one through a trailing note too), is updated by
/// the same trouble again, and goes when the line succeeds.
#[test]
fn a_failed_lines_note_stays_until_it_runs_again() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    let day = |g: &mut GameState, titanium: &str| {
        set(g, "energy", "100");
        set(g, "credits", "10000");
        set(g, "titanium", titanium);
        r.advance(g, 1);
    };
    let note = Entry::new(Op::Note { text: "the end".into() });
    put(&r, &mut g, vec![Entry::command("idle", 1), unaffordable_build(), note]).unwrap();
    day(&mut g, "0");
    assert_eq!(notes(&r, &g), [None; 3]);
    day(&mut g, "2");
    let had = |g: &GameState| {
        let v = crate::view::build(&r, g);
        v.programs[0].kept[1].as_ref().and_then(|x| x.short.as_ref()).map(|s| s.had)
    };
    let first = had(&g).expect("says what it had");
    day(&mut g, "0");
    assert_eq!(kinds(&r, &g), [Some(K::Success), None, None], "a new pass");
    assert_eq!(notes(&r, &g), [None, Some(K::Failed), None], "its note stays past the wrap");
    let mut bare = g.clone();
    bare.run.programs[0].results = Default::default();
    assert_eq!((bare.fingerprint(), bare.to_json()), (g.fingerprint(), g.to_json()), "never saved");
    day(&mut g, "4");
    assert_eq!(had(&g), Some(first + crate::Fx::from_int(2)), "the same trouble again: its numbers now");
    day(&mut g, "0");
    day(&mut g, "10000");
    assert_eq!(kinds(&r, &g)[1], Some(K::Success));
    assert_eq!(notes(&r, &g), [None; 3], "a success clears it");
}

/// (543) A repeated line's day in full clears the trouble of the day before.
#[test]
fn a_repeats_good_day_clears_its_note() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    put(&r, &mut g, vec![Entry::command("buy_ice", 3), Entry::command("idle", 1)]).unwrap();
    let mut seen = Vec::new();
    for credits in ["0", "1000", "0"] {
        set(&mut g, "energy", "100");
        set(&mut g, "credits", credits);
        r.advance(&mut g, 1);
        seen.push(notes(&r, &g)[0]);
    }
    assert_eq!(seen, [Some(K::Failed), None, Some(K::Partial)]);
}

/// (543) Every round of an `until done:` keeps it, and so does a day a false `if` jumps the line.
#[test]
fn a_note_stays_through_loop_rounds_and_a_jump() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    let until = Entry::new(Op::UntilDone {});
    let body = |e: Entry| Entry { depth: 1, ..e };
    let up_to = Entry::new(Op::Build { building: "solar_panel".into(), up_to: Some(50) });
    put(&r, &mut g, vec![until, body(up_to), body(Entry::command("idle", 1))]).unwrap();
    let mut seen = 0;
    for _ in 0..12 {
        set(&mut g, "energy", "100");
        set(&mut g, "credits", "0");
        r.advance(&mut g, 1);
        let failed = notes(&r, &g)[1] == Some(K::Failed);
        assert!(failed || seen == 0, "the note never goes between rounds");
        seen += u32::from(failed);
    }
    assert!(seen > 6);
    let cond = |n: i64| {
        let credits = Reading::Amount { resource: "credits".into() };
        super::support::when(Condition { first: Clause::new(credits, Cmp::Ge, crate::Fx::from_int(n)), rest: None })
    };
    put(&r, &mut g, vec![cond(1), body(unaffordable_build()), Entry::command("idle", 1)]).unwrap();
    for credits in ["3", "3", "0", "0", "0"] {
        set(&mut g, "credits", credits);
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    let p = &crate::view::build(&r, &g).programs[0];
    assert_eq!(p.passed[1], Some(crate::state::LineOutcome::Jumped));
    assert_eq!(notes(&r, &g)[1], Some(K::Failed), "jumped, not run: its note stays");
}

/// (543) A partial is kept as a failure is; an edit to the line (its count too), Restart and a
/// load into the tab clear a note, an edit to another line or this one's move doesn't.
#[test]
fn an_edit_to_the_line_a_restart_and_a_load_clear_a_note() {
    let r = rules();
    let mut g = logic_open(&r);
    one_processor(&r, &mut g);
    let start = |g: &mut GameState| {
        put(&r, g, vec![Entry::command("buy_ice", 3), Entry::command("idle", 1)]).unwrap();
        set(g, "energy", "100");
        set(g, "credits", "1000");
        r.advance(g, 1);
        assert_eq!(notes(&r, g), [None, None]);
        for _ in 0..2 {
            set(g, "credits", "0");
            r.advance(g, 1);
        }
        assert_eq!(notes(&r, g), [Some(K::Partial), None]);
    };
    let edit = |g: &mut GameState, entries: Vec<Entry>, from: Vec<Option<u32>>| {
        r.apply(g, &Action::EditProgram { program: 0, entries, from }).unwrap();
        notes(&r, g)
    };
    start(&mut g);
    let moved = vec![Entry::command("idle", 2), Entry::command("buy_ice", 3)];
    assert_eq!(edit(&mut g, moved, vec![Some(1), Some(0)]), [None, Some(K::Partial)]);
    let raised = vec![Entry::command("idle", 2), Entry::command("buy_ice", 4)];
    assert_eq!(edit(&mut g, raised, vec![Some(0), Some(1)]), [None, None]);
    start(&mut g);
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    assert_eq!(notes(&r, &g), [None, None]);
    start(&mut g);
    put(&r, &mut g, vec![Entry::command("buy_ice", 3), Entry::command("idle", 1)]).unwrap();
    assert_eq!(notes(&r, &g), [None, None]);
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
    let mut g = all_lines_open(&r);
    one_processor(&r, &mut g);
    var(&r, &mut g, "BATCH", crate::Fx::from_int(3));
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
