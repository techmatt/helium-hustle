//! (620) The names programs load saved programs and talent setups by: a rename carried into the lines that
//! load the entry, the warning of a name nothing is saved under, and the Library's order
//! (docs/rules/programs-library.md).

use super::rules;
use super::support::{everything_open, write};
use crate::modules::programs::{self, renamed_draft, variables};
use crate::program_text::{fixes, parse_draft, to_text};
use crate::rules::Rules;
use crate::state::{CortexSetup, GameState, Loadout, Program, TalentSetup, VarValue};
use crate::Action;

fn with(r: &Rules, saved: &[(&str, &str)]) -> GameState {
    let mut g = everything_open(r, &[]);
    for (name, text) in saved {
        let entries = parse_draft(r, &g, text, 0).entries;
        g.career.library.push(Loadout::new(*name, entries));
    }
    g.run.programs[0].processors = 1;
    g
}

fn rename(r: &Rules, g: &mut GameState, loadout: u32, name: &str) -> Result<(), String> {
    r.apply(g, &Action::RenameLoadout { loadout, name: name.into() })
}

fn tab(g: &GameState, t: usize) -> String {
    to_text(&g.run.programs[t].entries).trim_end().to_string()
}

fn saved(g: &GameState, i: usize) -> String {
    to_text(&g.career.library[i].entries).trim_end().to_string()
}

/// Each warned line of `text` in tab A, with what it says.
fn warned(r: &Rules, g: &GameState, text: &str) -> Vec<(usize, String)> {
    let lines = parse_draft(r, g, text, 0).lines;
    lines.into_iter().enumerate().filter_map(|(i, l)| Some((i, l.warning?.full.plain()))).collect()
}

#[test]
fn a_rename_follows_into_the_lines_that_load_it() {
    let r = rules();
    let mut g = with(&r, &[("Director", "load \"phaseb\" into C"), ("PhaseB", "idle\nidle"), ("Other", "idle")]);
    let text = "var NEXT = \"PhaseB\"\nload \"PhaseB\" into B\nload {idle; load \"PhaseB\" into C; \
        load \"Other\" into D} into D\nload \"Other\" into C\nload NEXT into B\nidle";
    write(&r, &mut g, text);
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "A".into() }).unwrap();
    r.advance(&mut g, 2);
    let (was, hand) = (g.clone(), g.run.hand);
    rename(&r, &mut g, 1, " Phase2 ").unwrap();
    assert_eq!(g.career.library[1].name, "Phase2");
    // The text in a variable stays, and so does every line that loads another program.
    let now = text.replace("\"PhaseB\" into", "\"Phase2\" into");
    assert_eq!(tab(&g, 0), now);
    assert_eq!(saved(&g, 3), now);
    assert_eq!(saved(&g, 0), "load \"Phase2\" into C", "capitals aside, as it loads");
    // No edit: the tab stays saved and where it was, its variables and the hands-free run too.
    let at = |p: &Program| (p.entry, p.step, p.unsaved(), p.source, p.results.lines.clone());
    assert_eq!(at(&g.run.programs[0]), at(&was.run.programs[0]));
    assert!(!g.run.programs[0].unsaved());
    assert_eq!(g.run.variables, was.run.variables);
    assert_eq!(g.run.hand, hand);
    // The next pass finds it.
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![] }).unwrap();
    r.advance(&mut g, 6);
    assert_eq!(g.run.programs[1].source, Some(1));
}

/// Unsaved edits stay so, a clear's undo and a line kept as text take the name too.
#[test]
fn a_rename_reaches_edits_clears_and_red_lines() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", "idle")]);
    write(&r, &mut g, "load \"PhaseB\" into B");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "A".into() }).unwrap();
    let entries = parse_draft(&r, &g, "load \"PhaseB\" into B\nif FOO > 1:\n  load \"PhaseB\" into C", 0).entries;
    r.apply(&mut g, &Action::SetProgram { program: 0, entries }).unwrap();
    rename(&r, &mut g, 0, "P").unwrap();
    assert_eq!(tab(&g, 0), "load \"P\" into B\nif FOO > 1:\n  load \"P\" into C");
    assert!(g.run.programs[0].unsaved());
    // Undone by hand, it stands as saved again.
    write(&r, &mut g, "load \"P\" into B");
    assert!(!g.run.programs[0].unsaved());
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![] }).unwrap();
    rename(&r, &mut g, 0, "Q").unwrap();
    r.apply(&mut g, &Action::UndoClear { program: 0, at: None }).unwrap();
    assert_eq!(tab(&g, 0), "load \"Q\" into B");
    assert!(!g.run.programs[0].unsaved());
}

#[test]
fn a_rename_to_a_held_name_is_refused() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", "idle"), ("PhaseC", "idle")]);
    let was = g.clone();
    assert_eq!(rename(&r, &mut g, 0, "PhaseC").unwrap_err(), "Another saved program is already named \"PhaseC\".");
    rename(&r, &mut g, 0, "PhaseB").unwrap();
    assert_eq!(g, was);
    // Capitals make another name. A line spelled either way loaded the first program, and still does.
    write(&r, &mut g, "load \"PhaseB\" into B\nload \"PHASEC\" into C");
    rename(&r, &mut g, 0, "phasec").unwrap();
    assert_eq!(tab(&g, 0), "load \"phasec\" into B\nload \"PHASEC\" into C", "it loaded the other");
}

/// The page's drafts: typed text, its spacing, notes and lines that don't read kept as they are.
#[test]
fn a_draft_takes_the_name_as_typed() {
    let r = rules();
    let g = with(&r, &[("PhaseB", "idle"), ("PhaseC", "idle")]);
    let a = Action::RenameLoadout { loadout: 0, name: " New one ".into() };
    let draft = "# load \"PhaseB\" into B\nLOAD   \u{201c}phaseb\u{201d}   into b\n\n  load { load \"PhaseB\" into C ;idle } into D\nload \"PhaseC\" into B\nlod \"PhaseB\" into B";
    let now = "# load \"PhaseB\" into B\nLOAD   \u{201c}New one\u{201d}   into b\n\n  load { load \"New one\" into C ;idle } into D\nload \"PhaseC\" into B\nlod \"PhaseB\" into B";
    assert_eq!(renamed_draft(&r, &g, &a, draft).as_deref(), Some(now));
    assert_eq!(renamed_draft(&r, &g, &a, "idle"), None);
    let held = Action::RenameLoadout { loadout: 0, name: "PhaseC".into() };
    assert_eq!(renamed_draft(&r, &g, &held, draft), None, "refused");
}

#[test]
fn a_talent_setup_renames_its_own_lines() {
    let r = rules();
    let mut g = with(&r, &[("Main", "load talents \"main\"")]);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    let setup = |name: &str| TalentSetup { name: name.into(), setup: CortexSetup::default() };
    g.career.talents = vec![setup("Main"), setup("Late")];
    write(&r, &mut g, "load \"Main\" into B\nload talents \"Main\"\nload {load talents \"Main\"} into C");
    let to = |name: &str| Action::RenameTalents { setup: 0, name: name.into() };
    assert!(r.apply(&mut g, &to("Late")).unwrap_err().contains("Another saved talent setup"));
    r.apply(&mut g, &to("Early")).unwrap();
    assert_eq!(g.career.talents[0].name, "Early");
    assert_eq!(tab(&g, 0), "load \"Main\" into B\nload talents \"Early\"\nload {load talents \"Early\"} into C");
    assert_eq!(saved(&g, 0), "load talents \"Early\"");
}

#[test]
fn a_load_that_names_nothing_is_warned_of() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", "idle")]);
    let none = |name: &str| format!("No saved program is named \"{name}\".");
    assert_eq!(warned(&r, &g, "load \"phaseb\" into B\nload \"Nothing\" into B"), [(1, none("Nothing"))]);
    assert_eq!(warned(&r, &g, "load {idle; load \"Nope\" into B} into C"), [(0, none("Nope"))]);
    // By a variable: only where no text it could hold names one.
    let by = |text: &str| warned(&r, &g, &format!("var NEXT = \"\"\nNEXT = \"{text}\"\nload NEXT into B"));
    assert_eq!(by("PhaseB"), []);
    assert_eq!(by("PhaseD"), [(2, "None of the texts NEXT could hold names a saved program.".to_string())]);
    // The program's own line says so too, and stops once one is saved.
    write(&r, &mut g, "load \"Nothing\" into B");
    let full = |g: &GameState| r.view(g).programs[0].warnings[0].as_ref().map(|w| w.full.plain());
    assert_eq!(full(&g), Some(none("Nothing")));
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Nothing".into() }).unwrap();
    assert_eq!(full(&g), None);
    // A talent setup's; before the Cortex opens the line is locked, which the page says first.
    let talents = "load talents \"Main\"";
    assert_eq!(parse_draft(&r, &g, talents, 0).lines[0].status, "amber");
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    assert_eq!(warned(&r, &g, talents), [(0, "No saved talent setup is named \"Main\".".to_string())]);
    // The empty library's own entry says it already.
    let g = with(&r, &[]);
    assert_eq!(warned(&r, &g, &format!("load \"{}\" into B", programs::NO_SAVED_PROGRAMS)), []);
}

#[test]
fn a_click_puts_a_saved_name_right() {
    let r = rules();
    let fixed = |saved: &[(&str, &str)], text: &str| {
        let got = fixes(&r, &with(&r, saved), text, 0);
        got.into_iter().map(|f| f.text).collect::<Vec<_>>()
    };
    let one: &[(&str, &str)] = &[("Act2-BasicResources", "idle"), ("PhaseB", "idle")];
    assert_eq!(fixed(one, "load \"act2-BasicResource\" into B"), ["load \"Act2-BasicResources\" into B"]);
    assert_eq!(fixed(one, "load {load \"PhasB\" into B; idle} into C"), ["load {load \"PhaseB\" into B; idle} into C"]);
    assert!(fixed(one, "load \"Nothing\" into B").is_empty());
    // Two as close, those that differ in capitals alone included: no offer. A digit is no letter.
    assert!(fixed(&[("PhaseB", "idle"), ("PhaseC", "idle")], "load \"PhaseD\" into B").is_empty());
    assert!(fixed(&[("PhaseB", "idle"), ("phaseb", "idle")], "load \"PhasB\" into B").is_empty());
    assert!(fixed(&[("Phase2", "idle")], "load \"Phase3\" into B").is_empty());
}

#[test]
fn the_library_lists_by_name() {
    let r = rules();
    let names = ["Phase10", "zeta", "phase2", "Alpha", "Phase2b", "Phase 1", "Start", "Phase02"];
    let mut g = with(&r, &names.map(|n| (n, "idle")));
    r.apply(&mut g, &Action::SetStartup { loadout: Some(6) }).unwrap();
    let v = r.view(&g);
    let order: Vec<&str> = v.library_order.iter().map(|&i| v.library[i as usize].name.as_str()).collect();
    assert_eq!(order, ["Start", "Alpha", "phase2", "Phase02", "Phase2b", "Phase10", "Phase 1", "zeta"]);
    assert_eq!(v.library.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), names, "the slots stay");
    let load = v.verbs.iter().find(|x| x.verb == crate::state::Verb::LoadProgram).unwrap();
    assert_eq!(load.targets.as_ref().unwrap().iter().map(|c| c.value.as_str()).collect::<Vec<_>>(), order);
}

/// A variable that names the old name keeps it, and the program it named is no longer among those it could load.
#[test]
fn a_text_variable_keeps_the_old_name() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", "var AXIS = humanist\nidle")]);
    write(&r, &mut g, "var NEXT = \"PhaseB\"\nload NEXT into B\nfund AXIS");
    r.apply(
        &mut g,
        &Action::SetVariable {
            name: "AXIS".into(),
            value: VarValue::named(crate::state::VarType::Ideology, "rationalist").unwrap(),
        },
    )
    .unwrap();
    rename(&r, &mut g, 0, "PhaseC").unwrap();
    assert_eq!(variables::text(&g, "NEXT"), Some("PhaseB"));
    assert_eq!(variables::id(&g, "AXIS"), Some("rationalist"), "not reset");
    assert_eq!(warned(&r, &g, &tab(&g, 0)).len(), 1);
}
