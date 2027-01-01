//! The program Library and the tabs that hold its programs: save, load, clear, undo, import
//! (docs/ui/programs.md).

use super::logic::{amount, one};
use super::support::{assign, put, when};
use super::{logic_open, outcomes, rules};
use crate::state::{Cmp, Entry, GameState, LineOutcome as O};
use crate::Action;

#[test]
fn a_loadout_saved_in_one_run_loads_and_runs_in_the_next() {
    let r = rules();
    let mut g = logic_open(&r);
    let lines = vec![when(one(amount("credits", Cmp::Gt, "-1"))), Entry::command("idle", 1).indent()];
    put(&r, &mut g, lines.clone()).unwrap();
    let save = |g: &mut GameState, slot: Option<u32>, name: &str| {
        r.apply(g, &Action::SaveLoadout { program: 0, slot, name: name.into() })
    };
    save(&mut g, None, "  Opening  ").unwrap();
    assert_eq!(g.career.library[0].name, "Opening", "trimmed");
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!(g.run.programs[0].entries, lines, "549: the tab stays");
    assert_eq!(r.view(&g).library.len(), 1, "the library is career state");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: Vec::new() }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.run.programs[0].entries, lines);
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g), vec![None, Some(O::Ran)], "day 1 the `if`, day 2 its body");
    // Overwrite, rename, delete; the refusals change nothing.
    put(&r, &mut g, vec![Entry::command("idle", 3)]).unwrap();
    save(&mut g, Some(0), "Idle").unwrap();
    assert_eq!(g.career.library[0].entries, vec![Entry::command("idle", 3)]);
    r.apply(&mut g, &Action::RenameLoadout { loadout: 0, name: "Idler".into() }).unwrap();
    assert_eq!(g.career.library[0].name, "Idler");
    let before = g.clone();
    assert!(save(&mut g, None, "   ").is_err(), "a name is needed");
    assert!(save(&mut g, None, &"x".repeat(r.p.programs.loadout_name_max + 1)).is_err());
    assert!(save(&mut g, Some(5), "nope").is_err(), "no slot 6");
    assert!(r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "empty".into() }).is_err());
    assert!(r.apply(&mut g, &Action::LoadLoadout { loadout: 3, program: 0 }).is_err());
    assert!(r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 99 }).is_err());
    assert_eq!(g, before);
    // 360: no cap; a 13th program saves.
    for k in 0..12 {
        save(&mut g, None, &format!("more {k}")).unwrap();
    }
    assert_eq!(g.career.library.len(), 13, "a 13th program saves");
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!(g.career.library.len(), 12);
    assert_eq!(g.career.library[0].name, "more 0", "later slots move up");
}

/// (389) A new save under a name the library holds replaces the first program of that name
/// in place; no duplicate. Duplicates already held stay.
#[test]
fn saving_a_program_under_a_held_name_replaces_it_in_place() {
    let r = rules();
    let mut g = logic_open(&r);
    let save =
        |g: &mut GameState, name: &str| r.apply(g, &Action::SaveLoadout { program: 0, slot: None, name: name.into() });
    for (n, name) in [(1, "Before"), (2, "Dreaming"), (3, "After")] {
        put(&r, &mut g, vec![Entry::command("idle", n)]).unwrap();
        save(&mut g, name).unwrap();
    }
    put(&r, &mut g, vec![Entry::command("idle", 9)]).unwrap();
    save(&mut g, " Dreaming ").unwrap();
    let names: Vec<_> = g.career.library.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Before", "Dreaming", "After"], "one Dreaming, in its place");
    assert_eq!(g.career.library[1].entries, vec![Entry::command("idle", 9)], "holding the second save");
    // Duplicates from before (an import) stay; a save replaces the first listed.
    let mut dup = g.career.library.clone();
    dup.push(dup[1].clone());
    r.apply(&mut g, &Action::ImportLibrary { library: dup }).unwrap();
    put(&r, &mut g, vec![Entry::command("idle", 7)]).unwrap();
    save(&mut g, "Dreaming").unwrap();
    assert_eq!(g.career.library.len(), 4);
    assert_eq!(g.career.library[1].entries, vec![Entry::command("idle", 7)]);
    assert_eq!(g.career.library[3].entries, vec![Entry::command("idle", 9)], "the later duplicate untouched");
}

/// (402) A tab's source: set by Save-as, Save over a slot and Load; another tab saving over
/// it leaves a clean tab clean (395); deleting it clears it, a later slot's moves up; an
/// import keeps it by name.
#[test]
fn a_tab_remembers_the_library_program_it_came_from() {
    let r = rules();
    let mut g = logic_open(&r);
    let save = |g: &mut GameState, program: u32, slot: Option<u32>, name: &str| {
        r.apply(g, &Action::SaveLoadout { program, slot, name: name.into() })
    };
    assert_eq!(g.run.programs[0].source, None);
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    save(&mut g, 0, None, "One").unwrap();
    save(&mut g, 0, None, "Two").unwrap();
    assert_eq!(g.run.programs[0].source, Some(1), "Save-as: the new slot");
    save(&mut g, 0, Some(0), "One").unwrap();
    assert_eq!(g.run.programs[0].source, Some(0), "Save over a slot");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].source, Some(1), "Load");
    assert!(!r.view(&g).programs[1].unsaved);
    // Another tab saving over tab 1's source: tab 1 stays clean.
    put(&r, &mut g, vec![Entry::command("idle", 4)]).unwrap();
    save(&mut g, 0, Some(1), "Two").unwrap();
    assert!(!r.view(&g).programs[1].unsaved, "395: not marked");
    assert_eq!(g.run.programs[0].source, Some(1), "the slot it saved over");
    // Edited and edited back.
    let set1 =
        |g: &mut GameState, entries: Vec<Entry>| r.apply(g, &Action::SetProgram { program: 1, entries }).unwrap();
    let kept = g.run.programs[1].entries.clone();
    set1(&mut g, vec![Entry::command("idle", 8)]);
    assert!(r.view(&g).programs[1].unsaved, "edited");
    set1(&mut g, kept);
    assert!(!r.view(&g).programs[1].unsaved, "an edit undone");
    save(&mut g, 0, Some(0), "One").unwrap();
    // Deleting slot 0: tab 0's source goes, tab 1's moves up.
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!((g.run.programs[0].source, g.run.programs[1].source), (None, Some(0)));
    // An import keeps it by name.
    let mut lib = g.career.library.clone();
    lib.insert(0, crate::state::Loadout { name: "First".into(), ..lib[0].clone() });
    r.apply(&mut g, &Action::ImportLibrary { library: lib }).unwrap();
    assert_eq!(g.run.programs[1].source, Some(1), "Two, now second");
    r.apply(&mut g, &Action::ImportLibrary { library: vec![] }).unwrap();
    assert_eq!(g.run.programs[1].source, None);
}

/// (443) A tab whose last lines go is a cleared one: no source, no inline mark, nothing
/// unsaved, by either edit action; a `load` line loads into it. `UndoClear` brings the lines
/// back standing as they stood, its source following the Library meanwhile; lines written
/// anew have none.
#[test]
fn an_emptied_tab_is_cleared_and_undoable() {
    let r = rules();
    let mut g = logic_open(&r);
    let idle = |n| vec![Entry::command("idle", n)];
    let set = |g: &mut GameState, entries: Vec<Entry>| r.apply(g, &Action::SetProgram { program: 1, entries }).unwrap();
    let undo = |g: &mut GameState, at: Option<u32>| r.apply(g, &Action::UndoClear { program: 1, at });
    let shown = |g: &GameState| {
        let v = r.view(g);
        let p = &v.programs[1];
        (p.source, p.unsaved, p.inline, p.undo_clear.is_some())
    };
    let plain = (None, false, false, true);
    assert!(undo(&mut g, None).is_err(), "nothing cleared yet");
    for (n, name) in [(1, "One"), (2, "Two")] {
        put(&r, &mut g, idle(n)).unwrap();
        r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: name.into() }).unwrap();
    }
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    // Clean, by `set_program`.
    set(&mut g, vec![]);
    assert_eq!(shown(&g), plain);
    assert_eq!(g.career.library[1].entries, idle(2), "the saved program is untouched");
    undo(&mut g, None).unwrap();
    assert_eq!((g.run.programs[1].entries.clone(), shown(&g)), (idle(2), (Some(1), false, false, false)));
    assert!(undo(&mut g, None).is_err(), "it holds lines");
    // Edited, by `edit_program`; the Library's first slot goes while it is cleared, and the
    // game is saved and loaded.
    set(&mut g, idle(3));
    r.apply(&mut g, &Action::EditProgram { program: 1, entries: vec![], from: vec![] }).unwrap();
    assert_eq!(shown(&g), plain);
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    let mut g: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    // Written anew: no source. Emptied again, the named clear comes back past the later one.
    set(&mut g, idle(9));
    assert_eq!(shown(&g), (None, true, false, false));
    set(&mut g, vec![]);
    assert!(undo(&mut g, Some(2)).is_err(), "no such clear");
    let mut latest = g.clone();
    undo(&mut latest, None).unwrap();
    assert_eq!(latest.run.programs[1].entries, idle(9), "none named: the latest");
    undo(&mut g, Some(0)).unwrap();
    assert_eq!((g.run.programs[1].entries.clone(), shown(&g)), (idle(3), (Some(0), true, false, false)));
    set(&mut g, idle(2));
    assert!(!r.view(&g).programs[1].unsaved, "back to the lines as loaded");
    // A `load` line's inline lines go in at once, and drop the clears; their mark comes back
    // too.
    super::open_meta(&mut g);
    set(&mut g, vec![]);
    let code = super::support::act(crate::state::Verb::LoadInline, Some("idle"), Some(1), None);
    put(&r, &mut g, vec![code]).unwrap();
    assign(&r, &mut g, 0, 1);
    r.advance(&mut g, 1);
    assert_eq!(shown(&g), (None, false, true, false));
    assert!(g.run.programs[1].cleared.is_empty());
    set(&mut g, vec![]);
    assert_eq!(shown(&g), plain);
    undo(&mut g, None).unwrap();
    assert_eq!(shown(&g), (None, false, true, false));
    // An empty tab that still names a source (an empty program loaded) reads cleared.
    set(&mut g, vec![]);
    g.run.programs[1].source = Some(0);
    assert_eq!(shown(&g), plain);
    set(&mut g, idle(5));
    assert_eq!(g.run.programs[1].source, None);
    let undone = crate::modules::achievements::hand_act(&g, &Action::UndoClear { program: 1, at: None });
    assert_eq!(undone, Some(crate::state::HandAct::Program));
}

#[test]
fn an_imported_library_replaces_the_whole_library_and_survives_a_json_round_trip() {
    // 344: the web client's copy of the library (browser storage) goes back in whole.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![Entry::command("idle", 2)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Kept".into() }).unwrap();
    let copy: Vec<crate::state::Loadout> =
        serde_json::from_str(&serde_json::to_string(&r.view(&g).library).unwrap()).unwrap();
    let mut fresh = logic_open(&r);
    assert!(fresh.career.library.is_empty());
    r.apply(&mut fresh, &Action::ImportLibrary { library: copy.clone() }).unwrap();
    assert_eq!(fresh.career.library, g.career.library, "the same library in a new game");
    r.apply(&mut fresh, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(fresh.run.programs[0].entries, vec![Entry::command("idle", 2)]);
    // A refusal changes nothing: a blank name.
    let before = fresh.clone();
    let blank = vec![crate::state::Loadout { name: "  ".into(), ..copy[0].clone() }];
    assert!(r.apply(&mut fresh, &Action::ImportLibrary { library: blank }).is_err());
    assert_eq!(fresh, before);
    // The startup mark stays while its slot is held, and goes with it.
    fresh.career.startup = Some(0);
    r.apply(&mut fresh, &Action::ImportLibrary { library: copy }).unwrap();
    assert_eq!(fresh.career.startup, Some(0));
    r.apply(&mut fresh, &Action::ImportLibrary { library: vec![] }).unwrap();
    assert_eq!(fresh.career.startup, None);
}
