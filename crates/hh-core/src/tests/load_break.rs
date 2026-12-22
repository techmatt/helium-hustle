//! (416) The page's break on load failure reads which `load` lines failed (441: or were held
//! back) on the day just played, and why (docs/rules/programs.md, *Running*). Display only: nothing here changes
//! play.

use super::support::{act, put};
use super::{logic_open, outcomes, rules, set};
use crate::modules::{economy, programs};
use crate::state::{Entry, GameState, Holding, LineOutcome as O, Op, ResultKind as K, Verb};
use crate::{Action, Rules};

fn game(r: &Rules) -> GameState {
    let mut g = logic_open(r);
    g.run.buildings.insert("data_center".into(), Holding::starting(3));
    g.run.buildings.insert("solar_panel".into(), Holding::starting(10));
    economy::refresh(&mut g);
    g
}

/// Line 0 of tab A's result kind and reason now.
fn result(r: &Rules, g: &GameState) -> (Option<K>, Option<String>) {
    let v = r.view(g);
    let res = v.programs[0].results[0].as_ref();
    (res.map(|x| x.kind), res.and_then(|x| x.why.clone()))
}

#[test]
fn a_missing_program_fails_with_its_name_and_is_listed_for_that_day_only() {
    let r = rules();
    let mut g = game(&r);
    put(&r, &mut g, vec![act(Verb::LoadProgram, Some("missing"), Some(1), None)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
    assert_eq!(result(&r, &g), (Some(K::Failed), Some("no saved program named \"missing\"".into())));
    assert_eq!(programs::load_failed_why(&r, &g, 0, 0).as_deref(), Some("no saved program named \"missing\""));
    // The next day it fails again: listed again (the page's once-per-line memory is its own).
    r.advance(&mut g, 1);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
}

#[test]
fn a_missing_talent_setup_says_why() {
    let r = rules();
    let mut g = game(&r);
    put(&r, &mut g, vec![act(Verb::LoadTalents, Some("nope"), None, None)]).unwrap();
    r.advance(&mut g, 1);
    // Run and failed, or locked and passed over (Metaprogramming not owned): listed alike,
    // each pass.
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
    let why = programs::load_failed_why(&r, &g, 0, 0).expect("a reason");
    assert!(why == "no saved talent setup named \"nope\"" || why.starts_with("locked ("), "{why}");
    r.advance(&mut g, 1);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)], "again the next pass");
}

/// An amber skip (a load held back by the tab's unsaved edits) and another verb's failure
/// are no load failures; the held load is listed apart (441), for its day only, never saved.
#[test]
fn a_held_back_load_is_listed_apart_and_other_failures_not_at_all() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 2)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Idle".into() }).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 3)] }).unwrap();
    assert!(g.run.programs[1].unsaved());
    put(&r, &mut g, vec![act(Verb::LoadProgram, Some("Idle"), Some(1), None)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert!(programs::loads_failed_today(&g).is_empty());
    assert_eq!(result(&r, &g), (Some(K::Skipped), Some("Program B has unsaved edits".into())));
    assert_eq!(programs::loads_held_today(&g), [(0, 0, 1)]);
    assert_eq!(programs::load_held_why(1), "Program B has unsaved edits");
    assert!(!serde_json::to_string(&g).unwrap().contains("held_loads"));
    set(&mut g, "credits", "0");
    put(&r, &mut g, vec![Entry::new(Op::Build { building: "solar_panel".into(), up_to: None })]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert!(programs::loads_failed_today(&g).is_empty());
    assert_eq!(result(&r, &g), (Some(K::Failed), None));
    assert!(programs::loads_held_today(&g).is_empty());
}

/// (441) An inline load held back is listed too; once the tab's edits are saved the line
/// loads and is listed no more.
#[test]
fn a_held_back_inline_load_is_listed_until_the_edits_are_saved() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 3)] }).unwrap();
    put(&r, &mut g, vec![act(Verb::LoadInline, Some("idle"), Some(1), None)]).unwrap();
    for day in 0..2 {
        r.advance(&mut g, 1);
        assert_eq!(programs::loads_held_today(&g), [(0, 0, 1)], "day {day}");
    }
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Mine".into() }).unwrap();
    r.advance(&mut g, 1);
    assert!(programs::loads_held_today(&g).is_empty());
    assert_eq!(g.run.programs[1].entries, [Entry::command("idle", 1)]);
}

/// A `break` line reads and writes back as `break`, is open from the start, costs no step
/// (the line after it runs the same step, as with a note there), and is noted each time a
/// pointer passes it.
#[test]
fn a_break_line_is_free_and_noted_each_time_it_is_passed() {
    use crate::program_text::{op_text, parse_op};
    assert_eq!(parse_op("break").unwrap(), Op::Break {});
    assert_eq!(parse_op("  Break ").unwrap(), Op::Break {});
    assert!(parse_op("break now").is_err());
    assert_eq!(op_text(&Op::Break {}), "break");
    let r = rules();
    let mut g = r.new_game(1);
    assert!(programs::locked(&r, &g, &Entry::new(Op::Break {})).is_none(), "open before program logic");
    let mut h = logic_open(&r);
    let brk = Entry::new(Op::Break {});
    let note = Entry::new(Op::Note { text: "x".into() });
    let idle = Entry::command("idle", 1);
    put(&r, &mut g, vec![brk.clone(), idle.clone()]).unwrap();
    put(&r, &mut h, vec![note, idle]).unwrap();
    for day in 0..3 {
        r.advance(&mut g, 1);
        r.advance(&mut h, 1);
        assert_eq!(outcomes(&g), outcomes(&h), "day {day}: as with a note there");
        assert_eq!(g.run.programs[0].entry, h.run.programs[0].entry);
        assert_eq!(g.run.today.breaks.0, [(0, 0)], "day {day}: passed again");
        assert!(h.run.today.breaks.0.is_empty());
    }
    // Display only: never saved, so a reload equals it.
    assert!(!serde_json::to_string(&g).unwrap().contains("\"breaks\""));
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert!(back.run.today.breaks.0.is_empty());
    assert_eq!(back, g);
}
