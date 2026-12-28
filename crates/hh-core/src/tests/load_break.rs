//! (416) The page's break on load failure reads which `load` lines failed (441: or were held
//! back) on the day just played, and why (docs/rules/programs-verbs.md, *Load failures*). Display only: nothing here changes
//! play.

use super::support::{act, put};
use super::{all_lines_open, outcomes, rules, set};
use crate::modules::{economy, programs};
use crate::state::{Entry, GameState, LineOutcome as O, Op, ResultKind as K, Verb};
use crate::{Action, Rules};

fn game(r: &Rules) -> GameState {
    let mut g = super::blank_lines::game(r);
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
    assert_eq!(programs::load_failed_why(&g, 0, 0).as_deref(), Some("no saved program named \"missing\""));
    // The next day it fails again: listed again (the page's once-per-line memory is its own).
    r.advance(&mut g, 1);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
}

#[test]
fn a_missing_talent_setup_says_why() {
    let r = rules();
    let mut g = game(&r);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    put(&r, &mut g, vec![act(Verb::LoadTalents, Some("nope"), None, None)]).unwrap();
    r.advance(&mut g, 1);
    // Run and failed: listed each pass.
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
    let why = programs::load_failed_why(&g, 0, 0).expect("a reason");
    assert_eq!(why, "no saved talent setup named \"nope\"");
    r.advance(&mut g, 1);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)], "again the next pass");
}

/// (532, Matt) Until the Cortex opens, `load talents` is a locked line whatever setup it names: its
/// passive note names the Cortex, it is skipped free and never stops the page.
#[test]
fn load_talents_before_the_cortex_opens_is_a_locked_line() {
    let r = rules();
    let idle = || Entry::command("idle", 1);
    let note = Some("requires the Cortex".to_string());
    for saved in [false, true] {
        let mut g = game(&r);
        if saved {
            let setup = crate::state::CortexSetup::default();
            g.career.talents = vec![crate::state::TalentSetup { name: "Dreaming".into(), setup }];
        }
        let text = "load talents \"Dreaming\"\nidle\n";
        let read = crate::program_text::parse(&r, &g, text);
        assert_eq!((read.lines[0].status, &read.lines[0].reason), ("amber", &note), "in Text");
        let mut plain = g.clone();
        put(&r, &mut g, read.entries).unwrap();
        put(&r, &mut plain, vec![idle()]).unwrap();
        assert_eq!(r.view(&g).programs[0].locked[0], note, "in Blocks and the right column");
        r.advance(&mut g, 1);
        r.advance(&mut plain, 1);
        assert_eq!(outcomes(&g), [None, Some(O::Ran)], "the command ran the first day");
        assert_eq!(outcomes(&plain), [Some(O::Ran)]);
        assert!(programs::loads_failed_today(&g).is_empty(), "nothing to break on");
        // Loaded by a line written in place, it is as locked in its tab.
        let line = "load {load talents \"Dreaming\"; idle} into B";
        let now = super::program_hovers::said(&r, &g, line, "\"Dreaming\"");
        assert_eq!(now, "This line is locked: requires the Cortex.", "inside the braces");
        let load = act(Verb::LoadInline, Some("load talents \"Dreaming\"; idle"), Some(1), None);
        put(&r, &mut g, vec![load]).unwrap();
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[0], Some(O::Ran));
        assert_eq!(r.view(&g).programs[1].locked[0], note);
        r.advance(&mut g, 3);
        assert!(programs::loads_failed_today(&g).is_empty());
    }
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

/// A `breakpoint` line reads and writes back as `breakpoint`, is open from the start, costs no step
/// (the line after it runs the same step, as with a note there), and is noted each time a
/// pointer passes it.
#[test]
fn a_breakpoint_line_is_free_and_noted_each_time_it_is_passed() {
    use crate::program_text::{op_text, parse_op};
    assert_eq!(parse_op("breakpoint").unwrap(), Op::Breakpoint {});
    assert_eq!(parse_op("  Breakpoint ").unwrap(), Op::Breakpoint {});
    assert!(parse_op("breakpoint now").is_err());
    assert_eq!(op_text(&Op::Breakpoint {}), "breakpoint");
    let r = rules();
    let mut g = r.new_game(1);
    assert!(programs::locked(&r, &g, &Entry::new(Op::Breakpoint {})).is_none(), "open before program logic");
    let mut h = all_lines_open(&r);
    let brk = Entry::new(Op::Breakpoint {});
    let note = Entry::new(Op::Note { text: "x".into() });
    let idle = Entry::command("idle", 1);
    put(&r, &mut g, vec![brk.clone(), idle.clone()]).unwrap();
    put(&r, &mut h, vec![note, idle]).unwrap();
    for day in 0..3 {
        r.advance(&mut g, 1);
        r.advance(&mut h, 1);
        assert_eq!(outcomes(&g), outcomes(&h), "day {day}: as with a note there");
        assert_eq!(g.run.programs[0].entry, h.run.programs[0].entry);
        assert_eq!(g.run.today.breakpoints.0, [(0, 0)], "day {day}: passed again");
        assert!(h.run.today.breakpoints.0.is_empty());
    }
    // Display only: never saved, so a reload equals it.
    assert!(!serde_json::to_string(&g).unwrap().contains("\"breakpoints\""));
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert!(back.run.today.breakpoints.0.is_empty());
    assert_eq!(back, g);
}

/// Program B, running, loads the saved "Next" over Program A the day A's `lines` run.
fn loaded_over(r: &Rules, lines: Vec<Entry>) -> GameState {
    let mut g = game(r);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 2)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Next".into() }).unwrap();
    put(r, &mut g, lines).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Asks".into() }).unwrap();
    let load = act(Verb::LoadProgram, Some("Next"), Some(0), None);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![load] }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 1, processors: 1 }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].entries, [Entry::command("idle", 2)], "B loaded over A");
    g
}

/// (446) What the page stops on outlives the tab it ran in: a later tab's load over it the
/// same day loses neither its `set speed`, its failed load (with why) nor its `breakpoint`, and says
/// the line is gone.
#[test]
fn a_tab_loaded_over_the_same_day_keeps_its_speed_failure_and_break() {
    use crate::program_text::parse_op;
    let r = rules();
    let g = loaded_over(&r, vec![Entry::new(parse_op("set speed 3x").unwrap())]);
    assert_eq!(programs::speed_asked(&g), Some(3));
    assert!(!g.run.today.replaced.0.contains(&0), "no line to frame");
    let g = loaded_over(&r, vec![act(Verb::LoadProgram, Some("missing"), Some(2), None)]);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
    assert_eq!(programs::load_failed_why(&g, 0, 0).as_deref(), Some("no saved program named \"missing\""));
    assert!(g.run.today.replaced.0.contains(&0));
    let mut g = loaded_over(&r, vec![Entry::new(Op::Breakpoint {}), Entry::command("idle", 1)]);
    assert_eq!(g.run.today.breakpoints.0, [(0, 0)]);
    assert!(g.run.today.replaced.0.contains(&0));
    // The next day starts afresh, and none of it is ever saved.
    let json = serde_json::to_string(&g).unwrap();
    assert!(!json.contains("\"replaced\"") && !json.contains("\"speeds\"") && !json.contains("\"failed_loads\""));
    r.advance(&mut g, 1);
    assert!(g.run.today.breakpoints.0.is_empty() && !g.run.today.replaced.0.contains(&0));
}

/// (446) A tab holding exactly what a `load` line names is that load's: the line that finds it
/// so leaves it saved, though its lines were typed.
#[test]
fn a_load_that_finds_its_lines_there_leaves_the_tab_saved() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 2)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Idle".into() }).unwrap();
    for (verb, what) in [(Verb::LoadProgram, "Idle"), (Verb::LoadInline, "2x idle")] {
        r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![] }).unwrap();
        r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 2)] }).unwrap();
        assert!(g.run.programs[1].unsaved(), "{what}: typed again");
        put(&r, &mut g, vec![act(verb, Some(what), Some(1), None)]).unwrap();
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[0], Some(O::Done));
        assert!(!g.run.programs[1].unsaved(), "{what}");
    }
}

/// (446) A span's rows start over where a `load` replaces a program's lines in it: the old
/// lines' outcomes and true days never stand on the new ones.
#[test]
fn a_span_of_days_starts_over_with_a_programs_lines() {
    use crate::view::LinesRun;
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![Entry::command("idle", 9)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Next".into() }).unwrap();
    let yes = crate::program_text::parse_op("if run day > 0").unwrap();
    let load = act(Verb::LoadProgram, Some("Next"), Some(0), None);
    put(&r, &mut g, vec![Entry::new(yes), Entry::command("idle", 1).indent(), load]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "First".into() }).unwrap();
    let mut span = LinesRun::starting(&g);
    // Day 1 the `if` and its idle, day 2 the load.
    for (day, stood) in [(1, 1), (2, 0)] {
        let mut alone = LinesRun::starting(&g);
        r.advance(&mut g, 1);
        alone.note(&g);
        span.note(&g);
        assert_eq!((span.days, span.stood[0]), (day, stood), "day {day}");
        // Drawn every day (1x), the count is the same: the load's day is none of the new lines'.
        assert_eq!(alone.stood[0], u64::from(stood > 0), "day {day} alone");
    }
    assert_eq!(g.run.programs[0].entries, [Entry::command("idle", 9)]);
    assert_eq!((&span.lines[0], &span.if_true[0]), (&vec![None], &vec![0]));
    r.advance(&mut g, 1);
    span.note(&g);
    assert_eq!((span.stood[0], span.lines[0][0]), (1, Some(O::Ran)));
}
