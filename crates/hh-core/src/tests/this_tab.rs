//! (442) `this` as a line's tab: the tab the line is running in, read when it runs, the line
//! itself never rewritten (docs/rules/programs-verbs.md, *`this`*).

use super::support::{act_this, own, put};
use super::{f, logic_open, outcomes, rules, set};
use crate::program_highlight::tokens;
use crate::program_text::{op_text, parse, parse_op, to_text};
use crate::state::{Amount, Entry, GameState, LineOutcome as O, Op, Tab, Verb};
use crate::{Action, Rules};

/// Matt's program: funds to rank 5, then hands its own tab over.
const RANKED: &str = "if humanist rank < 5\n  20x fund humanists\nelse\n  load {promote helium-3} into this\n";

/// A new game with every line open and a processor on each of tabs A to D.
fn game(r: &Rules) -> GameState {
    let mut g = logic_open(r);
    super::open_meta(&mut g);
    own(&mut g, "data_center", 6);
    own(&mut g, "solar_panel", 20);
    set(&mut g, "energy", "100");
    g.run.enabled_panels.insert(crate::modules::ideology::PANEL.into());
    for program in 0..4 {
        r.apply(&mut g, &Action::SetProcessors { program, processors: 1 }).unwrap();
    }
    g
}

/// `text`'s lines, all of them reading.
fn lines(r: &Rules, g: &GameState, text: &str) -> Vec<Entry> {
    let p = parse(r, g, text);
    assert!(!p.entries.iter().any(|e| matches!(e.op, Op::Unparsed { .. })), "{:?}", p.lines);
    p.entries
}

fn save(r: &Rules, g: &mut GameState, program: u32, text: &str, name: &str) {
    let entries = lines(r, g, text);
    r.apply(g, &Action::SetProgram { program, entries }).unwrap();
    r.apply(g, &Action::SaveLoadout { program, slot: None, name: name.into() }).unwrap();
}

#[test]
fn every_tab_line_reads_and_writes_this() {
    for line in [
        "load \"X\" into this",
        "load {idle; retire} into this",
        "assign processors this 2",
        "assign processors this all",
    ] {
        let op = parse_op(line).unwrap();
        assert!(matches!(op, Op::Act { tab: Some(Tab::This), .. }), "{line}");
        assert_eq!(op_text(&op), line);
        let json = serde_json::to_string(&op).unwrap();
        assert!(json.contains("\"tab\":\"this\""), "{json}");
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), Entry::new(op));
    }
    // 478: with a tab, or no space after the quote; the name may hold the word itself.
    for text in ["Load \"X\" INTO This", "load \"X\"\tinto\tthis", "load \"X\"into this"] {
        assert_eq!(op_text(&parse_op(text).unwrap()), "load \"X\" into this", "{text}");
    }
    assert_eq!(op_text(&parse_op("load \"a into b\" into B").unwrap()), "load \"a into b\" into B");
    // A program named "this" is still a program; another word is no tab.
    assert!(matches!(parse_op("load \"this\" into B").unwrap(), Op::Act { tab: Some(Tab::At(1)), .. }));
    assert!(parse_op("load \"X\" into that").is_err());
    assert!(serde_json::from_str::<Entry>(r#"{"op":"act","verb":"load_program","target":"X","tab":"that"}"#).is_err());
}

#[test]
fn this_colors_only_where_a_tab_goes() {
    let things = |line: &str| -> Vec<String> {
        let t = tokens(line).remove(0);
        t.iter().filter(|t| t.kind == "thing").map(|t| line[t.from..t.to].to_string()).collect()
    };
    assert_eq!(things("load \"this\" into this"), ["this"]);
    assert_eq!(things("load {introspect} into this"), ["this"]);
    assert_eq!(things("load {load \"X\" into this} into D"), ["this"]);
    assert_eq!(things("assign processors this 2"), ["this"]);
    // The longer form the parser takes for a letter.
    assert_eq!(things("load {introspect} into tab this"), ["this"]);
    assert_eq!(things("assign processors tab this 2"), ["this"]);
    assert_eq!(things("load {<lines>} into <tab | this>"), ["<lines>", "<tab | this>"]);
    assert!(things("load \"X\" into B").is_empty());
    assert!(things("build this").is_empty());
}

/// The ruling's program, saved once and loaded into B and C: each replaces only its own
/// lines once the rank is there, and the Library's copy still says `this`.
#[test]
fn a_saved_program_replaces_whichever_tab_it_runs_in() {
    let r = rules();
    let mut g = game(&r);
    save(&r, &mut g, 0, RANKED, "Ranked");
    let idle = vec![Entry::command("idle", 1)];
    for program in [0, 2] {
        r.apply(&mut g, &Action::SetProgram { program, entries: idle.clone() }).unwrap();
    }
    let ranked = g.career.library[0].entries.clone();
    let promote = lines(&r, &g, "promote helium-3");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    r.advance(&mut g, 3);
    assert_eq!(g.run.programs[1].entries, ranked, "under rank 5: funding");
    assert_eq!(g.run.programs[1].entry, 1, "on the fund line");
    set_rank(&mut g);
    // The fund line's days go on; restarted, the `if` is read again.
    r.apply(&mut g, &Action::RestartProgram { program: 1 }).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[1].entries, promote, "in B it replaces B");
    assert!(g.run.programs[1].inline && !g.run.programs[1].unsaved());
    assert_eq!((&g.run.programs[0].entries, &g.run.programs[2].entries), (&idle, &idle), "and no other tab");
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: idle.clone() }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 2 }).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[2].entries, promote, "in C it replaces C");
    assert_eq!((&g.run.programs[0].entries, &g.run.programs[1].entries), (&idle, &idle), "and no other tab");
    assert_eq!(to_text(&g.career.library[0].entries), RANKED, "the Library keeps `this`");
}

/// Humanist rank well past 5.
fn set_rank(g: &mut GameState) {
    set(g, "energy", "100");
    g.run.ideology.insert("humanist".into(), f("100000"));
}

/// `load {load "X" into this} into D`: the inner line ends up in D, and means D there.
#[test]
fn a_nested_this_is_the_tab_the_inner_line_ends_up_in() {
    let r = rules();
    let mut g = game(&r);
    save(&r, &mut g, 0, "2x idle", "X");
    save(&r, &mut g, 0, "load {load \"X\" into this} into D\nidle", "Outer");
    r.advance(&mut g, 1);
    // D runs after A the same day, so its new line may already have loaded X.
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[3].entries, vec![Entry::command("idle", 2)]);
    assert_eq!(g.run.programs[0].entries.len(), 2, "A keeps its lines");
}

#[test]
fn assign_processors_this_sets_its_own_tab() {
    let r = rules();
    let mut g = game(&r);
    let entries = vec![act_this(Verb::AssignProcessors, None, Some(Amount::N(2))), Entry::command("idle", 1)];
    let before: Vec<u32> = g.run.programs.iter().map(|p| p.processors).collect();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries }).unwrap();
    r.advance(&mut g, 1);
    let after: Vec<u32> = g.run.programs.iter().map(|p| p.processors).collect();
    assert_eq!((after[1], after[0], after[2]), (2, before[0], before[2]));
}

/// As its letter: held back by its own tab's unsaved edits, every reason naming the tab.
#[test]
fn this_is_held_back_and_done_as_its_letter_is() {
    let r = rules();
    let mut g = game(&r);
    let load = act_this(Verb::LoadInline, Some("2x idle"), None);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![load.clone()] }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[1].entries, vec![load]);
    assert_eq!(crate::modules::programs::loads_held_today(&g), [(1, 0, 1)]);
    let v = r.view(&g);
    let p = &v.programs[1];
    assert!(p.status.as_ref().unwrap().tip.ends_with(": Program B has unsaved edits"));
    assert_eq!(p.results[0].as_ref().unwrap().why.as_deref(), Some("Program B has unsaved edits"));
    // A Library load of the program the tab already holds is done.
    let itself = act_this(Verb::LoadProgram, Some("Self"), None);
    put(&r, &mut g, vec![itself]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Self".into() }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert!(crate::modules::programs::loads_held_today(&g).iter().all(|l| l.0 != 0));
}
