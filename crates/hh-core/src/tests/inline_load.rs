//! (410) Inline code in `load`: `load {introspect; fund nationalists} into B`
//! (docs/rules/programs-verbs.md, its `load {...}` row).

use super::support::{act, put};
use super::{logic_open, outcomes, rules};
use crate::program_text::{inline_lines, op_text, parse, parse_op};
use crate::state::{Entry, GameState, Holding, LineOutcome as O, Op, Verb};
use crate::{Action, Rules};

/// A new game with every line open, data centers and power to run three tabs.
fn game(r: &Rules) -> GameState {
    let mut g = logic_open(r);
    super::open_meta(&mut g);
    g.run.buildings.insert("data_center".into(), Holding::starting(3));
    g.run.buildings.insert("solar_panel".into(), Holding::starting(10));
    g
}

const CODE: &str = "introspect; fund nationalists";

fn two_lines() -> Vec<Entry> {
    vec![Entry::command("introspect", 1), Entry::command("fund_nationalist", 1)]
}

#[test]
fn an_inline_load_reads_and_writes_back_as_written() {
    let line = format!("load {{{CODE}}} into B");
    let op = parse_op(&line).unwrap();
    assert_eq!(
        op,
        Op::Act {
            verb: Verb::LoadInline,
            target: Some(CODE.into()),
            tab: Some(crate::state::Tab::At(1)),
            amount: None
        }
    );
    assert_eq!(op_text(&op), line);
    assert_eq!(inline_lines(CODE).unwrap(), two_lines());
    // Spacing, case, a trailing `;` and a repeat count: written back in the one form.
    let op = parse_op("Load {  2x Introspect ;fund nationalists; } into program b").unwrap();
    assert_eq!(op_text(&op), "load {2x introspect; fund nationalists} into B");
    // A quoted program name may hold a `;`.
    let op = parse_op("load {load \"a; b\" into C} into B").unwrap();
    assert_eq!(op_text(&op), "load {load \"a; b\" into C} into B");
    // The Library form is unchanged.
    let op = parse_op("load \"introspect\" into B").unwrap();
    assert!(matches!(op, Op::Act { verb: Verb::LoadProgram, .. }));
}

#[test]
fn block_lines_and_bad_lines_in_braces_are_errors_on_the_load_line() {
    for (line, says) in [
        ("load {if energy > 5}", "plain lines only"),
        ("load {if energy > 5} into B", "plain lines only"),
        ("load {while energy > 5} into B", "plain lines only"),
        ("load {until done:} into B", "plain lines only"),
        ("load {else} into B", "plain lines only"),
        ("load {introspect; if energy > 5} into B", "line 2"),
        ("load {introspect; no such thing} into B", "in the braces, line 2"),
        ("load {} into B", "no lines in the braces"),
        ("load {introspect} into", "which tab"),
        ("load {introspect}", "which tab"),
        ("load {introspect into B", "no closing brace"),
        ("load {load {idle} into C} into B", "braces don't nest"),
        ("load {# a note} into B", "no notes"),
        // The variables' bookkeeping never reads inside braces: none there.
        ("load {build solar panel up to RESERVE} into B", "no variables in braces"),
        ("load {BATCH x idle} into B", "no variables in braces"),
        ("load {SET RESERVE = 3} into B", "no variables in braces"),
    ] {
        let err = parse_op(line).expect_err(line);
        assert!(err.contains(says), "{line}: {err}");
    }
    // In the Text editor: the line is red, its reason the brace's.
    let r = rules();
    let g = game(&r);
    let p = parse(&r, &g, "load {if energy > 5}\nidle\n");
    assert_eq!(p.lines[0].status, "red");
    assert!(p.lines[0].reason.as_deref().unwrap().contains("plain lines only"), "{:?}", p.lines[0].reason);
    assert_eq!(p.lines[1].status, "ok");
}

/// Each inner line is checked as a line of its own would be: a Run line on a building with
/// no upkeep, a program tab past the last; no more lines than a program holds.
#[test]
fn inner_lines_are_checked_when_written() {
    let r = rules();
    let g = game(&r);
    let p = parse(&r, &g, "load {run solar panel 1} into B\n");
    assert_eq!(p.lines[0].status, "red");
    let why = p.lines[0].reason.as_deref().unwrap();
    assert!(why.starts_with("in the braces: ") && why.contains("no upkeep"), "{why}");
    let p = parse(&r, &g, "load {idle; load \"x\" into Z} into B\n");
    assert_eq!(p.lines[0].status, "red", "{:?}", p.lines[0].reason);
    let many = vec!["idle"; r.p.programs.max_entries + 1].join("; ");
    let p = parse(&r, &g, &format!("load {{{many}}} into B\n"));
    assert!(p.lines[0].reason.as_deref().unwrap().contains("at most"), "{:?}", p.lines[0].reason);
    let p = parse(&r, &g, &format!("load {{{CODE}}} into B\n"));
    assert_ne!(p.lines[0].status, "red", "{:?}", p.lines[0].reason);
    // The engine refuses such a line from Blocks too.
    let mut h = g.clone();
    let bad = act(Verb::LoadInline, Some("if energy > 5"), Some(1), None);
    assert!(put(&r, &mut h, vec![bad]).is_err());
}

/// The line loads its lines into the tab, labeled inline with no source; holding them, it
/// is done; unsaved edits hold it back (395); a Library Save takes the label off.
#[test]
fn an_inline_load_loads_its_lines_as_a_library_load_does() {
    let r = rules();
    let mut g = game(&r);
    let load = act(Verb::LoadInline, Some(CODE), Some(1), None);
    put(&r, &mut g, vec![load]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(g.run.programs[1].entries, two_lines());
    let v = r.view(&g);
    assert!(v.programs[1].inline && v.programs[1].source.is_none() && !v.programs[1].unsaved);
    // Holding them: done, the step only.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    // Edited: held back, the lines kept.
    let mine = vec![Entry::command("idle", 3)];
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: mine.clone() }).unwrap();
    assert!(r.view(&g).programs[1].unsaved && r.view(&g).programs[1].inline, "Program B (inline*)");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(g.run.programs[1].entries, mine);
    let s = r.view(&g).programs[0].status.clone().unwrap();
    assert!(s.tip.ends_with(": Program B has unsaved edits"), "{}", s.tip);
    // Saved to the Library: a source, not inline; the next pass loads again.
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Mine".into() }).unwrap();
    assert!(!r.view(&g).programs[1].inline);
    assert_eq!(g.run.programs[1].source, Some(0));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(g.run.programs[1].entries, two_lines());
    assert!(r.view(&g).programs[1].inline && g.run.programs[1].source.is_none());
    // A Library load takes the mark off.
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert!(!g.run.programs[1].inline);
    // Saved state: a reloaded game holds the mark.
    r.advance(&mut g, 1);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    assert!(back.run.programs[1].inline);
}

/// Into its own tab: its lines start at the top, as a Library load's.
#[test]
fn an_inline_load_into_its_own_tab_starts_at_the_top() {
    let r = rules();
    let mut g = game(&r);
    put(&r, &mut g, vec![act(Verb::LoadInline, Some("2x idle"), Some(0), None)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Loader".into() }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].entries, vec![Entry::command("idle", 2)]);
    assert_eq!(g.run.programs[0].entry, 0);
}
