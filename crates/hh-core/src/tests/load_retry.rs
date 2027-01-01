//! (645) A `load` line that broke runs again once it is fixed (docs/rules/programs-actions.md, *A broken load
//! run again*). `resume` does what the page does as play goes on from a break.

use super::support::{assign, lines, LANGUAGE};
use super::{outcomes, rules};
use crate::modules::{economy, programs};
use crate::state::{Entry, GameState, LineOutcome as O, VarValue};
use crate::{Action, Rules, Session};

fn game(r: &Rules) -> GameState {
    let mut g = super::blank_lines::game(r);
    economy::refresh(&mut g);
    // Something saved, so a missing name is a missing name.
    save(r, &mut g, "Bee", "2x idle");
    assign(r, &mut g, 0, 1);
    g
}

/// Saves `text` as `name`, through the last tab, left empty.
fn save(r: &Rules, g: &mut GameState, name: &str, text: &str) {
    write(r, g, 4, text);
    r.apply(g, &Action::SaveLoadout { program: 4, slot: None, name: name.into() }).unwrap();
    write(r, g, 4, "");
}

fn write(r: &Rules, g: &mut GameState, program: u32, text: &str) {
    let entries = lines(r, g, text);
    r.apply(g, &Action::SetProgram { program, entries }).unwrap();
}

/// Tab `program`'s lines made `text`, those `from` names kept.
fn edit_from(r: &Rules, g: &mut GameState, program: u32, text: &str, from: &[Option<u32>]) {
    let entries = crate::program_text::parse(r, g, text).entries;
    r.apply(g, &Action::EditProgram { program, entries, from: from.to_vec() }).unwrap();
}

/// Line `line` of tab A typed over as an editor sends it: a new line in its place.
fn type_over(r: &Rules, g: &mut GameState, line: usize, text: &str) {
    let mut entries = g.run.programs[0].entries.clone();
    let depth = entries[line].depth;
    entries[line] = Entry { depth, ..crate::program_text::parse(r, g, text).entries.remove(0) };
    let from = (0..entries.len()).map(|j| (j != line).then_some(j as u32)).collect();
    r.apply(g, &Action::EditProgram { program: 0, entries, from }).unwrap();
}

/// Tab A's line that broke and whether it will run again, as the page's view has it.
fn broke(r: &Rules, g: &GameState) -> Option<(u32, bool)> {
    r.view(g).programs[0].broke.map(|b| (b.line, b.again))
}

/// Play goes on from a break: every fixed line is asked for.
fn resume(r: &Rules, g: &mut GameState) {
    for program in 0..g.run.programs.len() as u32 {
        if let Some((line, true)) = programs::broken_line(r, g, program) {
            r.apply(g, &Action::RetryLine { program, line }).unwrap();
        }
    }
}

fn day(r: &Rules, g: &mut GameState) {
    r.advance(g, 1);
}

fn at(g: &GameState) -> u32 {
    g.run.programs[0].entry
}

fn holds_bee(g: &GameState, tab: usize) -> bool {
    g.run.programs[tab].entries == [Entry::command("idle", 2)]
}

/// Tab A is `text`, played until a load of it breaks.
fn broken_on(r: &Rules, text: &str) -> GameState {
    let mut g = game(r);
    write(r, &mut g, 0, text);
    for _ in 0..9 {
        day(r, &mut g);
        if broke(r, &g).is_some() {
            return g;
        }
    }
    panic!("no load broke in {text}");
}

#[test]
fn a_corrected_name_runs_on_the_next_step_and_play_goes_on_after_it() {
    let r = rules();
    let mut g = broken_on(&r, "load \"Missing\" into B\n3x idle\nintrospect");
    assert_eq!((broke(&r, &g), at(&g)), (Some((0, false)), 1));
    type_over(&r, &mut g, 0, "load \"Bee\" into B");
    assert_eq!(broke(&r, &g), Some((0, true)));
    let day0 = g.run.day;
    resume(&r, &mut g);
    assert_eq!(r.view(&g).programs[0].entry, 0, "the page's pointer is on the line");
    day(&r, &mut g);
    assert!(holds_bee(&g, 1));
    assert_eq!((g.run.day, outcomes(&g)[0], outcomes(&g)[1]), (day0 + 1, Some(O::Ran), None), "its day, alone");
    assert_eq!((at(&g), g.run.programs[0].step, g.run.programs[0].retry), (1, 0, None));
    day(&r, &mut g);
    assert_eq!((at(&g), g.run.programs[0].step), (1, 1), "then the lines after it");
}

#[test]
fn nothing_fixed_goes_on_and_a_fix_undone_is_no_fix() {
    let r = rules();
    let mut g = broken_on(&r, "load \"Missing\" into B\nidle\nintrospect");
    let mut plain = g.clone();
    type_over(&r, &mut g, 0, "load \"Bee\" into B");
    type_over(&r, &mut g, 0, "load \"Missing\" into B");
    assert_eq!(broke(&r, &g), Some((0, false)));
    // Its indent or blank lines are no change of it, nor is another line's.
    let from = [Some(0), Some(1), Some(2), None];
    edit_from(&r, &mut g, 0, "\n\nload \"Missing\" into B\nidle\nintrospect\nidle", &from);
    assert_eq!(broke(&r, &g), Some((0, false)));
    resume(&r, &mut g);
    day(&r, &mut g);
    day(&r, &mut plain);
    assert_eq!((at(&g), outcomes(&g)[0]), (2, None));
    assert_eq!(at(&plain), 2);
    assert_eq!(broke(&r, &g), None, "the next day has no broken line");
}

#[test]
fn a_wrong_correction_breaks_again_with_its_new_reason() {
    let r = rules();
    let mut g = broken_on(&r, "load \"Missing\" into B\nidle\nintrospect");
    type_over(&r, &mut g, 0, "load \"Wrong\" into B");
    assert_eq!(broke(&r, &g), Some((0, true)));
    resume(&r, &mut g);
    day(&r, &mut g);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0)]);
    assert_eq!(programs::load_failed_why(&g, 0, 0).plain(), "no saved program named \"Wrong\"");
    assert_eq!((broke(&r, &g), at(&g)), (Some((0, false)), 1));
    resume(&r, &mut g);
    day(&r, &mut g);
    assert_eq!(at(&g), 2, "left so, it is passed");
}

/// Left as it was, the line runs again once what it needed is there, for each kind of load.
#[test]
fn an_unchanged_line_runs_again_once_it_would_work() {
    let r = rules();
    // Saved under that name, or another program renamed to it.
    let mut g = broken_on(&r, "load \"Missing\" into B\nidle");
    let mut h = g.clone();
    save(&r, &mut g, "Missing", "2x idle");
    r.apply(&mut h, &Action::RenameLoadout { loadout: 0, name: "Missing".into() }).unwrap();
    for g in [&mut g, &mut h] {
        assert_eq!(broke(&r, g), Some((0, true)));
        resume(&r, g);
        day(&r, g);
        assert!(holds_bee(g, 1));
        assert_eq!(at(g), 1);
    }
    // By a variable, set right.
    let mut g = broken_on(&r, "var NEXT = \"Missing\"\nload NEXT into B\nidle");
    assert_eq!(broke(&r, &g), Some((1, false)));
    let value = VarValue::Text { text: "Bee".into() };
    r.apply(&mut g, &Action::SetVariable { name: "NEXT".into(), value }).unwrap();
    assert_eq!(broke(&r, &g), Some((1, true)));
    resume(&r, &mut g);
    day(&r, &mut g);
    assert!(holds_bee(&g, 1));
    // A talent setup.
    let mut g = game(&r);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    write(&r, &mut g, 0, "load talents \"Later\"\nidle");
    day(&r, &mut g);
    assert_eq!(broke(&r, &g), Some((0, false)));
    let setup = crate::state::CortexSetup::default();
    g.career.talents.push(crate::state::TalentSetup { name: "Later".into(), setup });
    assert_eq!(broke(&r, &g), Some((0, true)));
    resume(&r, &mut g);
    day(&r, &mut g);
    assert!(programs::loads_failed_today(&g).is_empty());
    assert_eq!((outcomes(&g)[0].is_some(), at(&g)), (true, 1));
}

/// A rename that carries into the broken line itself (620) changes its words, not the line.
#[test]
fn a_rename_is_no_change_of_the_broken_line() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 1, "idle");
    write(&r, &mut g, 0, "load \"Bee\" into B\nidle");
    day(&r, &mut g);
    assert_eq!(broke(&r, &g), Some((0, false)), "held back by B's unsaved edits");
    r.apply(&mut g, &Action::RenameLoadout { loadout: 0, name: "Cee".into() }).unwrap();
    assert_eq!(crate::program_text::entry_text(&g.run.programs[0].entries[0]), "load \"Cee\" into B");
    assert_eq!(broke(&r, &g), Some((0, false)));
}

#[test]
fn a_held_back_load_runs_again_once_the_edits_are_saved_or_gone() {
    let r = rules();
    for (load, saved) in [("load \"Bee\" into B", true), ("load {2x idle} into B", false)] {
        let mut g = game(&r);
        write(&r, &mut g, 1, "introspect");
        write(&r, &mut g, 0, &format!("{load}\nidle"));
        day(&r, &mut g);
        assert_eq!(programs::loads_held_today(&g), [(0, 0, 1)]);
        assert_eq!(broke(&r, &g), Some((0, false)));
        if saved {
            r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Mine".into() }).unwrap();
        } else {
            write(&r, &mut g, 1, "");
        }
        assert_eq!(broke(&r, &g), Some((0, true)));
        resume(&r, &mut g);
        day(&r, &mut g);
        assert!(holds_bee(&g, 1), "{load}");
        assert_eq!(at(&g), 1);
    }
}

/// The last line of a program; inside an `if` and a `while`; an `until done:` gone round.
#[test]
fn it_runs_from_wherever_the_line_stands() {
    let r = rules();
    let cases = [
        ("idle\nidle\nload \"Missing\" into B", 2, 0),
        ("if run day >= 0:\n  load \"Missing\" into B\nidle\nintrospect", 1, 2),
        ("while run day >= 0:\n  idle\n  load \"Missing\" into B\nintrospect", 2, 1),
        ("until done:\n  idle\n  load \"Missing\" into B\nintrospect", 2, 1),
    ];
    for (text, line, then) in cases {
        let mut g = broken_on(&r, text);
        assert_eq!((broke(&r, &g), at(&g)), (Some((line, false)), then), "{text}");
        type_over(&r, &mut g, line as usize, "load \"Bee\" into B");
        resume(&r, &mut g);
        day(&r, &mut g);
        assert!(holds_bee(&g, 1), "{text}");
        assert_eq!(at(&g), then, "{text}: the pointer where it stood");
        day(&r, &mut g);
        assert!(outcomes(&g)[then as usize].is_some(), "{text}: and on from there");
    }
}

/// A held back load is done, so the pointer leaves the `until done:` that ends with it: the line runs
/// again alone, and the block is not gone through again, even where it fails.
#[test]
fn an_until_done_the_pointer_has_left_is_not_gone_through_again() {
    let r = rules();
    for fixed in [true, false] {
        let mut g = game(&r);
        write(&r, &mut g, 1, "introspect");
        write(&r, &mut g, 0, "until done:\n  load \"Bee\" into B\nidle\nintrospect");
        day(&r, &mut g);
        day(&r, &mut g);
        assert_eq!((broke(&r, &g), at(&g)), (Some((1, false)), 2));
        if fixed {
            r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Mine".into() }).unwrap();
        } else {
            type_over(&r, &mut g, 1, "load \"Wrong\" into B");
        }
        resume(&r, &mut g);
        day(&r, &mut g);
        assert_eq!(holds_bee(&g, 1), fixed);
        assert_eq!(broke(&r, &g), (!fixed).then_some((1, false)));
        assert_eq!(at(&g), 2);
        assert!(g.run.programs[0].unfinished.is_empty());
        day(&r, &mut g);
        assert_eq!(at(&g), 3);
    }
}

/// An `until done:` with only the load in it: the pointer is on the line again, which runs as it would.
#[test]
fn a_line_the_pointer_is_on_takes_one_day_not_two() {
    let r = rules();
    let mut g = broken_on(&r, "until done:\n  load \"Missing\" into B\nidle");
    assert_eq!(at(&g), 1);
    type_over(&r, &mut g, 1, "load \"Bee\" into B");
    resume(&r, &mut g);
    assert_eq!(g.run.programs[0].retry, None);
    day(&r, &mut g);
    assert!(holds_bee(&g, 1));
    assert_eq!(at(&g), 2);
}

#[test]
fn two_programs_that_broke_on_one_day_each_go_back_to_their_own_line() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 0, "load \"Missing\" into C\nidle");
    write(&r, &mut g, 1, "load \"Missing\" into D\nidle");
    assign(&r, &mut g, 1, 1);
    day(&r, &mut g);
    assert_eq!(programs::loads_failed_today(&g), [(0, 0), (1, 0)]);
    save(&r, &mut g, "Missing", "2x idle");
    resume(&r, &mut g);
    day(&r, &mut g);
    assert!(holds_bee(&g, 2) && holds_bee(&g, 3));
}

#[test]
fn a_line_gone_or_a_program_restarted_is_not_run_again() {
    let r = rules();
    let start = broken_on(&r, "load \"Missing\" into B\nidle\nintrospect");
    let load = |g: &mut GameState| r.apply(g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    type Undo<'a> = &'a dyn Fn(&mut GameState);
    let cases: [(&str, Undo); 5] = [
        ("deleted", &|g| edit_from(&r, g, 0, "idle\nintrospect", &[Some(1), Some(2)])),
        ("replaced", &|g| write(&r, g, 0, "load \"Bee\" into B\nidle")),
        ("cleared", &|g| write(&r, g, 0, "")),
        ("loaded over", &load),
        ("restarted", &|g| r.apply(g, &Action::RestartProgram { program: 0 }).unwrap()),
    ];
    for (what, undo) in cases {
        let mut g = start.clone();
        type_over(&r, &mut g, 0, "load \"Bee\" into B");
        // Asked for already, and then gone too.
        let mut asked = g.clone();
        resume(&r, &mut asked);
        assert!(asked.run.programs[0].retry.is_some());
        for g in [&mut g, &mut asked] {
            undo(g);
            assert_eq!(broke(&r, g), None, "{what}");
            assert_eq!(g.run.programs[0].retry, None, "{what}");
        }
    }
    // A line deleted, then another written there, is a new line.
    let mut g = start.clone();
    edit_from(&r, &mut g, 0, "idle\nintrospect", &[Some(1), Some(2)]);
    edit_from(&r, &mut g, 0, "load \"Bee\" into B\nidle\nintrospect", &[None, Some(0), Some(1)]);
    assert_eq!(broke(&r, &g), None);
    // A new run.
    let mut g = start;
    type_over(&r, &mut g, 0, "load \"Bee\" into B");
    resume(&r, &mut g);
    crate::modules::career::new_run(&r, &mut g);
    assert_eq!((broke(&r, &g), g.run.programs[0].retry), (None, None));
}

/// Turned into another line: it runs if it takes a day, for all its days; a block line, a free one or one that
/// doesn't read is not run again.
#[test]
fn a_line_made_another_runs_if_it_takes_a_day() {
    let r = rules();
    let start = broken_on(&r, "load \"Missing\" into B\nidle\nintrospect");
    for text in ["# load", "if credits > 1:", "until done:", "breakpoint", "load \"Mis"] {
        let mut g = start.clone();
        type_over(&r, &mut g, 0, text);
        assert_eq!(broke(&r, &g), Some((0, false)), "{text}");
        assert!(r.apply(&mut g, &Action::RetryLine { program: 0, line: 0 }).is_err(), "{text}");
        // Typed on to a line that runs, it is fixed.
        type_over(&r, &mut g, 0, "load \"Bee\" into B");
        assert_eq!(broke(&r, &g), Some((0, true)), "{text}");
    }
    let mut g = start;
    type_over(&r, &mut g, 0, "2x idle");
    resume(&r, &mut g);
    for left in [Some(1), None] {
        day(&r, &mut g);
        assert_eq!(g.run.programs[0].retry.map(|x| x.step), left);
        assert_eq!((outcomes(&g)[0].is_some(), at(&g)), (true, 1));
        // Saved and loaded with the line still to run, the same game.
        let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(back, g);
    }
}

/// Lines added above it, and its own line typed over in the same edit.
#[test]
fn the_line_is_followed_through_edits_around_it() {
    let r = rules();
    let mut g = broken_on(&r, "load \"Missing\" into B\nidle\nintrospect");
    let text = "idle\nload \"Bee\" into B\nidle\nintrospect";
    edit_from(&r, &mut g, 0, text, &[None, None, Some(1), Some(2)]);
    assert_eq!(broke(&r, &g), Some((1, true)));
    resume(&r, &mut g);
    edit_from(&r, &mut g, 0, &format!("introspect\n{text}"), &[None, Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(g.run.programs[0].retry.map(|x| x.line), Some(2));
    day(&r, &mut g);
    assert!(holds_bee(&g, 1));
}

/// Edits as Text sends them, the lines matched by what they say: moved up, two typed over with a line
/// added, and the broken one deleted as its neighbor is typed over.
#[test]
fn the_line_is_told_from_the_others_in_a_whole_rewrite() {
    let r = rules();
    let mut g = broken_on(&r, "load \"Missing\" into B\nidle");
    edit_from(&r, &mut g, 0, "idle\nload \"Missing\" into B", &[Some(1), None]);
    assert_eq!(broke(&r, &g), Some((1, false)));
    edit_from(&r, &mut g, 0, "load \"Bee\" into B\nidle", &[None, Some(0)]);
    assert_eq!(broke(&r, &g), Some((0, true)));
    let two = "load \"Missing\" into B\nload \"Nope\" into C";
    let start = broken_on(&r, two);
    let mut g = start.clone();
    edit_from(&r, &mut g, 0, "idle\nload \"Bee\" into B\nload \"Bee\" into C", &[None; 3]);
    assert_eq!(broke(&r, &g), Some((1, true)));
    let mut g = start;
    edit_from(&r, &mut g, 0, "load \"Bee\" into C", &[None]);
    assert_eq!(broke(&r, &g), None);
}

/// A load into its own tab, run again, starts the lines it brings from their top.
#[test]
fn a_load_into_its_own_tab_starts_it_over() {
    let r = rules();
    let mut g = broken_on(&r, "idle\nload \"Missing\" into this\nintrospect");
    save(&r, &mut g, "Missing", "2x idle");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Me".into() }).unwrap();
    assert_eq!(broke(&r, &g), Some((1, true)));
    resume(&r, &mut g);
    day(&r, &mut g);
    assert!(holds_bee(&g, 0));
    assert_eq!((at(&g), g.run.programs[0].step, g.run.programs[0].retry), (0, 0, None));
}

/// The log of a game with a break, a fix and the line run again replays to the same game, and
/// going on from the break is no program edit of its own.
#[test]
fn a_log_with_a_line_run_again_replays_to_the_same_game() {
    let mut s = Session::new(&super::baseline(), 9, Some(crate::scenario::scenario("everything").unwrap())).unwrap();
    let r = rules();
    for id in LANGUAGE {
        let cheat = crate::Cheat::KeptResearch { research: id.to_string() };
        s.apply(&Action::Cheat { cheat }).unwrap();
    }
    let set = |s: &mut Session, program: u32, text: &str| {
        let entries = lines(&r, &s.state, text);
        s.apply(&Action::SetProgram { program, entries }).unwrap();
    };
    set(&mut s, 1, "2x idle");
    s.apply(&Action::SaveLoadout { program: 1, slot: None, name: "Bee".into() }).unwrap();
    set(&mut s, 0, "until done:\n  load \"Missing\" into C\n  idle\nintrospect");
    s.apply(&Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    s.advance(2);
    let (line, again) = programs::broken_line(&r, &s.state, 0).unwrap();
    assert!(!again);
    s.apply(&Action::RenameLoadout { loadout: 0, name: "Missing".into() }).unwrap();
    assert_eq!(programs::broken_line(&r, &s.state, 0), Some((line, true)));
    let hand = s.state.run.hand;
    s.apply(&Action::RetryLine { program: 0, line }).unwrap();
    assert_eq!(s.state.run.hand, hand, "no program edit");
    s.advance(1);
    assert!(holds_bee(&s.state, 2));
    s.advance(6);
    let record = s.record();
    assert!(record.actions.iter().any(|a| matches!(a.action, Action::RetryLine { .. })));
    let text = serde_json::to_string(&record).unwrap();
    let (g, warnings) = crate::Record::from_json(&text).unwrap().replay().unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(g, s.state);
}
