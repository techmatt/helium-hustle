//! (492) A program's blank lines (`Entry::gap`): kept wherever its lines go, and doing nothing.

use super::support::{act, put};
use super::{all_lines_open, rules};
use crate::program_text::{break_fits, chain_indent, parse, to_text};
use crate::state::{GameState, Holding, Op, Program, Saved, Tab, Verb};
use crate::{Action, Rules};

/// Single and double blank lines, outside a block, inside one and before its `else`.
const TEXT: &str =
    "# top\n\nidle\n\n\nif credits > 5:\n\n  idle\n\n\n  2x idle\n\nelse:\n  idle\nuntil done:\n\n  idle\n\nidle\n";

/// A new game with every line open, data centers and power to run three tabs.
pub(super) fn game(r: &Rules) -> GameState {
    let mut g = all_lines_open(r);
    g.run.buildings.insert("data_center".into(), Holding::starting(3));
    g.run.buildings.insert("solar_panel".into(), Holding::starting(10));
    g
}

fn write(r: &Rules, g: &mut GameState, program: u32, text: &str) {
    let entries = parse(r, g, text).entries;
    r.apply(g, &Action::SetProgram { program, entries }).unwrap();
}

/// Text's own Apply: each line from its old one.
fn edit(r: &Rules, g: &mut GameState, text: &str) {
    let entries = parse(r, g, text).entries;
    let from = (0..entries.len() as u32).map(Some).collect();
    r.apply(g, &Action::EditProgram { program: 0, entries, from }).unwrap();
}

fn without_blanks(text: &str) -> String {
    text.lines().filter(|l| !l.is_empty()).map(|l| format!("{l}\n")).collect()
}

#[test]
fn blank_lines_read_back_as_written() {
    let r = rules();
    let g = game(&r);
    let p = parse(&r, &g, TEXT);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    assert_eq!(to_text(&p.entries), TEXT);
    assert_eq!(p.entries.iter().map(|e| e.gap).collect::<Vec<_>>(), [0, 1, 2, 1, 2, 1, 0, 0, 1, 1]);
    // Spaces on one are dropped, and so are the ones at the end; a leading one stays.
    let p = parse(&r, &g, "\n   \nidle\n \t \nidle\n\n  \n");
    assert_eq!(to_text(&p.entries), "\n\nidle\n\nidle\n");
    assert!(parse(&r, &g, "\n\n  \n").entries.is_empty());
    // A line that doesn't read keeps the ones above it too.
    let p = parse(&r, &g, "idle\n\nfrobnicate\n");
    assert_eq!(to_text(&p.entries), "idle\n\nfrobnicate\n");
}

#[test]
fn saves_and_the_library_keep_them() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 0, TEXT);
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Spaced".into() }).unwrap();
    let json = serde_json::to_string(&g).unwrap();
    let mut back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, g);
    r.apply(&mut back, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(to_text(&back.run.programs[1].entries), TEXT);
    // A line with none writes no key, so a state from before 492 reads as it is.
    write(&r, &mut g, 0, "idle\n");
    assert!(!serde_json::to_string(&g.run.programs[0].entries).unwrap().contains("gap"));
    // A saved line this build can't read keeps its own.
    let old = r#"{"entries":[{"op":"command","command":"idle","count":1},{"op":"warp","gap":2}],"processors":0,"entry":0,"step":0}"#;
    let p: Program = serde_json::from_str(old).unwrap();
    assert!(matches!(p.entries[1].op, Op::Unparsed { .. }));
    assert_eq!(to_text(&p.entries), "idle\n\n\nwarp\n");
}

#[test]
fn a_program_with_blank_lines_plays_as_without() {
    let r = rules();
    let (mut a, mut b) = (game(&r), game(&r));
    write(&r, &mut a, 0, TEXT);
    write(&r, &mut b, 0, &without_blanks(TEXT));
    for day in 0..40 {
        r.advance(&mut a, 1);
        r.advance(&mut b, 1);
        let mut same = a.clone();
        same.run.programs[0].entries = b.run.programs[0].entries.clone();
        assert_eq!(same, b, "day {day}");
    }
}

#[test]
fn an_edit_of_blank_lines_alone_moves_nothing_but_leaves_the_tab_unsaved() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 0, "3x idle\n5x idle\nidle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "A".into() }).unwrap();
    r.advance(&mut g, 5);
    g.run.program_touched = false;
    let was = g.clone();
    let spaced = "3x idle\n\n5x idle\n\n\nidle\n";
    edit(&r, &mut g, spaced);
    assert_eq!(to_text(&g.run.programs[0].entries), spaced);
    assert!(g.run.programs[0].unsaved() && !was.run.programs[0].unsaved());
    let mut same = g.clone();
    same.run.programs[0].entries = was.run.programs[0].entries.clone();
    same.run.programs[0].saved = was.run.programs[0].saved.clone();
    assert_eq!(same, was);
    // `set_program` too, which restarts the pointer for any other lines.
    let mut h = was.clone();
    write(&r, &mut h, 0, spaced);
    assert_eq!(h, g);
    // Taken out again, the lines are the saved ones.
    edit(&r, &mut g, "3x idle\n5x idle\nidle\n");
    assert!(!g.run.programs[0].unsaved());
    // Saved, the Library's copy has them.
    edit(&r, &mut g, spaced);
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: Some(0), name: "A".into() }).unwrap();
    assert_eq!(to_text(&g.career.library[0].entries), spaced);
    // A line changed along with them is an edit as before.
    edit(&r, &mut g, "3x idle\n5x idle\n\n2x idle\n");
    assert!(g.run.program_touched);
}

#[test]
fn a_load_finds_its_lines_there_whatever_the_blank_lines() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 1, "3x idle\n5x idle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "A".into() }).unwrap();
    write(&r, &mut g, 1, "3x idle\n\n5x idle\n");
    let load = |target: &str| act(Verb::LoadProgram, Some(target), Some(1), None);
    put(&r, &mut g, vec![load("A")]).unwrap();
    r.advance(&mut g, 3);
    // Done, not held back: the tab keeps its blank line, still unsaved, and its pointer.
    let p = &g.run.programs[1];
    assert_eq!(to_text(&p.entries), "3x idle\n\n5x idle\n");
    assert!(p.unsaved() && matches!(p.saved, Saved::Was(_)));
    assert!(g.run.today.held_loads.0.is_empty());
    // An inline load likewise.
    let inline = Op::act(Verb::LoadInline, Some("3x idle; 5x idle"), Some(Tab::At(1)), None);
    put(&r, &mut g, vec![crate::state::Entry::new(inline)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(to_text(&g.run.programs[1].entries), "3x idle\n\n5x idle\n");
    // Another program's load is held back, as by any unsaved edit.
    write(&r, &mut g, 2, "idle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 2, slot: None, name: "B".into() }).unwrap();
    put(&r, &mut g, vec![load("B")]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(to_text(&g.run.programs[1].entries), "3x idle\n\n5x idle\n");
    assert!(!g.run.today.held_loads.0.is_empty());
}

#[test]
fn a_saved_tab_takes_a_loads_blank_lines_and_stays_saved() {
    // 493: the saved program gained a blank line since: the tab held no unsaved edits, so it still
    // holds none, and the next program loads.
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, 1, "3x idle\n5x idle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "A".into() }).unwrap();
    write(&r, &mut g, 2, "3x idle\n\n5x idle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 2, slot: Some(0), name: "A".into() }).unwrap();
    let load = |target: &str| act(Verb::LoadProgram, Some(target), Some(1), None);
    put(&r, &mut g, vec![load("A")]).unwrap();
    r.advance(&mut g, 1);
    let p = &g.run.programs[1];
    assert_eq!(to_text(&p.entries), "3x idle\n\n5x idle\n");
    assert!(!p.unsaved());
    write(&r, &mut g, 2, "idle\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 2, slot: None, name: "B".into() }).unwrap();
    put(&r, &mut g, vec![load("B")]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(to_text(&g.run.programs[1].entries), "idle\n");
}

#[test]
fn a_line_put_in_at_a_blank_line_stands_in_the_body_around_it() {
    // 493: as the web's `insertLine` puts it, the indent the game leaves off a blank line given back.
    let r = rules();
    let g = game(&r);
    let text = "while credits > 5:\n  if energy > 1:\n    idle\n\n  idle\n";
    assert!(break_fits(&r, &g, text, 3));
    assert_eq!(chain_indent(&r, &g, text, 3, "else").as_deref(), Some("  "));
    // Above an `else`: in the body it ends.
    let inner = "if credits > 5:\n  while energy > 1:\n    idle\n\n  else:\n    idle\n";
    assert!(break_fits(&r, &g, &inner.replace("  else:", "  idle\n  else:"), 2));
    let text = "while credits > 5:\n  if energy > 1:\n    idle\n\n  else:\n    idle\n";
    assert!(break_fits(&r, &g, text, 3));
    assert!(!break_fits(&r, &g, "while credits > 5:\n  idle\n\nidle\n", 2));
    // The body line of a block with no body yet.
    assert!(break_fits(&r, &g, "while credits > 5:\n\nidle\n", 1));
}

#[test]
fn an_else_fits_below_a_blank_line() {
    let r = rules();
    let g = game(&r);
    // The cursor on the blank line: the `else` goes in below it, `idle` after.
    let text = "if credits > 5\n  idle\n\nidle\n";
    assert_eq!(chain_indent(&r, &g, text, 1, "else").as_deref(), Some(""));
    assert_eq!(chain_indent(&r, &g, "if credits > 5\n  idle\n  \nidle\n", 2, "else").as_deref(), Some(""));
}
