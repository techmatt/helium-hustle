//! (438) `else if`: a chain's next branch, flat (docs/rules/programs-blocks.md, *Blocks*).

use super::support::{put, when};
use super::{f, logic_open, outcomes, rules, set};
use crate::modules::programs;
use crate::program_text::{parse, to_text};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::Action;

fn credits(cmp: Cmp, v: &str) -> Condition {
    Condition { first: Clause::new(Reading::Amount { resource: "credits".into() }, cmp, f(v)), rest: None }
}

fn else_if(c: Condition) -> Entry {
    Entry::new(Op::ElseIf { when: c })
}

fn els() -> Entry {
    Entry::new(Op::Else {})
}

fn idle() -> Entry {
    Entry::command("idle", 1)
}

/// (440) Which lines may stand where: `block_shapes.json`, which `web/scripts/unit.mjs` holds
/// the page's own copy of the rule (`programEdit.ts` `tidy`) to as well.
#[test]
fn the_block_shapes_fit_as_the_page_has_them() {
    let shapes: serde_json::Value = serde_json::from_str(include_str!("block_shapes.json")).unwrap();
    for shape in shapes.as_array().unwrap() {
        let mut lines: Vec<Entry> = shape["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                let l = l.as_str().unwrap();
                let words = l.trim_start();
                let mut e = match words {
                    "a" => idle(),
                    "if X" => when(credits(Cmp::Gt, "1")),
                    "else if X" => else_if(credits(Cmp::Gt, "1")),
                    "else" => els(),
                    "while X" => Entry::new(Op::While { when: credits(Cmp::Gt, "1") }),
                    "until done:" => Entry::new(Op::UntilDone {}),
                    "continue" => Entry::new(Op::Continue {}),
                    "break" => Entry::new(Op::Break {}),
                    other => panic!("block_shapes.json: {other:?}"),
                };
                e.depth = ((l.len() - words.len()) / 2) as u8;
                e
            })
            .collect();
        let as_written = lines.clone();
        // `settle` rewrites each line that can't stand where it is, and only those.
        programs::settle(&mut lines);
        assert_eq!(lines == as_written, shape["fits"].as_bool().unwrap(), "{}", shape["lines"]);
    }
}

/// `if credits > 100 / else if credits > 50 / else`, a body line each, then a last line.
fn chain() -> Vec<Entry> {
    vec![
        when(credits(Cmp::Gt, "100")),
        idle().indent(),
        else_if(credits(Cmp::Gt, "50")),
        idle().indent(),
        els(),
        idle().indent(),
        idle(),
    ]
}

fn entry(g: &GameState) -> u32 {
    g.run.programs[0].entry
}

#[test]
fn a_false_if_sends_the_pointer_to_its_else_if_which_costs_its_day() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, chain()).unwrap();
    // The `if` false, the `else if` true: day one checks the `if`, day two the `else if`,
    // day three runs its body, and the `else` is passed free with its body.
    set(&mut g, "credits", "60");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[..3], [Some(O::False), Some(O::Jumped), None]);
    assert_eq!((entry(&g), g.run.programs[0].else_if), (2, Some(2)));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2], Some(O::True));
    assert_eq!((entry(&g), g.run.programs[0].else_if), (3, None));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[3], Some(O::Ran));
    assert_eq!(entry(&g), 4);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[4..], [None, Some(O::Jumped), Some(O::Ran)]);
    assert_eq!(entry(&g), 0);
}

#[test]
fn a_true_if_passes_every_later_branch_free() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, chain()).unwrap();
    set(&mut g, "credits", "200");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    assert_eq!(entry(&g), 2);
    // Both later branches in no days: the next day's line is the one after the chain.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2..], [None, Some(O::Jumped), None, Some(O::Jumped), Some(O::Ran)]);
    assert_eq!(entry(&g), 0);
    assert_eq!(r.view(&g).programs[0].conditions[2].as_ref().map(|c| c.holds), Some(true), "its box still reads");
}

#[test]
fn every_branch_false_reaches_the_else_and_a_chain_without_one_ends() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, chain()).unwrap();
    set(&mut g, "credits", "10");
    r.advance(&mut g, 1);
    assert_eq!(entry(&g), 2);
    // The `else if` false: its day, into the `else`'s body.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2..4], [Some(O::False), Some(O::Jumped)]);
    assert_eq!((entry(&g), g.run.programs[0].else_if), (5, None));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[5], Some(O::Ran));
    // Three branches and no `else`: each false one a day, then past the chain.
    let entries = vec![
        when(credits(Cmp::Gt, "100")),
        else_if(credits(Cmp::Gt, "50")),
        idle().indent(),
        else_if(credits(Cmp::Gt, "20")),
        idle().indent(),
        idle(),
    ];
    put(&r, &mut g, entries).unwrap();
    for (day, at) in [(1, 1), (2, 3), (3, 5)] {
        r.advance(&mut g, 1);
        assert_eq!(entry(&g), at, "day {day}");
    }
    // An empty true `if` body: the `else if` below it is passed, not checked.
    set(&mut g, "credits", "200");
    r.advance(&mut g, 1);
    assert_eq!(entry(&g), 0, "the last line ran");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    assert_eq!((entry(&g), g.run.programs[0].else_if), (1, None));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1..], [None, Some(O::Jumped), None, Some(O::Jumped), Some(O::Ran)]);
}

#[test]
fn an_else_if_means_the_nested_form() {
    let r = rules();
    let nested = vec![
        when(credits(Cmp::Gt, "100")),
        idle().indent(),
        els(),
        when(credits(Cmp::Gt, "50")).indent(),
        Entry::command("cloud_compute", 1).indent().indent(),
        els().indent(),
        idle().indent().indent(),
        idle(),
    ];
    let flat = vec![
        when(credits(Cmp::Gt, "100")),
        idle().indent(),
        else_if(credits(Cmp::Gt, "50")),
        Entry::command("cloud_compute", 1).indent(),
        els(),
        idle().indent(),
        idle(),
    ];
    // The same play, day for day, whichever branch holds.
    for start in ["10", "60", "200"] {
        let mut a = logic_open(&r);
        let mut b = logic_open(&r);
        for g in [&mut a, &mut b] {
            set(g, "credits", start);
        }
        put(&r, &mut a, nested.clone()).unwrap();
        put(&r, &mut b, flat.clone()).unwrap();
        for day in 0..12 {
            r.advance(&mut a, 1);
            r.advance(&mut b, 1);
            assert_eq!(a.run.resources, b.run.resources, "credits {start}, day {day}");
        }
    }
}

#[test]
fn a_locked_if_takes_its_chain_and_a_locked_else_if_the_rest_of_it() {
    let r = rules();
    // Before Conditional Logic: the whole chain is passed free, in no days.
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    put(&r, &mut g, chain()).unwrap();
    let v = r.view(&g);
    assert!(v.programs[0].locked[0].is_some() && v.programs[0].locked[2].is_some(), "locked as its if is");
    r.advance(&mut g, 1);
    let lines = outcomes(&g);
    assert_eq!(lines[..6], [None, Some(O::Jumped), None, Some(O::Jumped), None, Some(O::Jumped)]);
    assert_eq!(lines[6], Some(O::Ran));
    // Its `if` open and false, an `else if` locked on its own (the run number, before
    // Metaprogramming): it takes its body and the `else`'s, as a locked `if` under an `else` would.
    let mut g = logic_open(&r);
    set(&mut g, "credits", "10");
    let cond = Condition { first: Clause::new(Reading::RunNumber, Cmp::Gt, f("0")), rest: None };
    let mut entries = chain();
    entries[2] = else_if(cond);
    put(&r, &mut g, entries).unwrap();
    let v = r.view(&g);
    assert!(v.programs[0].locked[0].is_none() && v.programs[0].locked[2].is_some(), "Metaprogramming locks it alone");
    r.advance(&mut g, 1);
    assert_eq!(entry(&g), 2);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2..], [None, Some(O::Jumped), None, Some(O::Jumped), Some(O::Ran)]);
}

#[test]
fn an_else_if_stands_only_in_a_chain_before_its_else() {
    let r = rules();
    let mut g = logic_open(&r);
    let yes = || when(credits(Cmp::Gt, "49"));
    let eif = || else_if(credits(Cmp::Gt, "9"));
    let why = |g: &mut GameState, entries: Vec<Entry>| put(&r, g, entries).unwrap_err();
    assert!(why(&mut g, vec![eif()]).ends_with("an else if needs an if before it"));
    assert!(why(&mut g, vec![idle(), eif()]).ends_with("an else if needs an if before it"));
    assert!(why(&mut g, vec![yes(), idle(), eif()]).ends_with("an else if needs an if before it"));
    assert!(why(&mut g, vec![yes(), els(), eif()]).ends_with("nothing follows an else: put the else if above it"));
    assert!(why(&mut g, vec![yes(), eif(), els(), els()]).ends_with("an if has one else"));
    assert!(why(&mut g, vec![Entry::new(Op::While { when: credits(Cmp::Gt, "1") }), eif()])
        .ends_with("a while has no else if"));
    assert!(why(&mut g, vec![Entry::new(Op::UntilDone {}), eif()]).ends_with("an until done has no else if"));
    assert!(put(&r, &mut g, vec![yes(), idle().indent(), eif().indent()]).is_err(), "at its if's depth");
    for entries in [
        vec![yes(), eif()],
        vec![yes(), eif(), eif(), eif(), els()],
        vec![yes(), idle().indent(), eif(), idle().indent(), eif(), els(), idle().indent()],
        // In a body, and a chain inside a branch.
        vec![yes(), yes().indent(), eif().indent(), idle().indent().indent(), eif(), yes().indent(), eif().indent()],
    ] {
        put(&r, &mut g, entries).unwrap();
    }
}

#[test]
fn else_if_reads_and_writes_as_typed_and_saves() {
    let r = rules();
    let g = logic_open(&r);
    let text = "if credits > 100\n  idle\nelse if credits > 50 and energy < 20%\n  2x sell cloud compute\nELSE IF free land > 0\nelse\n  idle\n";
    let p = parse(&r, &g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    assert!(matches!(&p.entries[2].op, Op::ElseIf { when } if when.rest.is_some()));
    assert!(matches!(p.entries[4].op, Op::ElseIf { .. }));
    assert_eq!(p.entries.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 1, 0, 1, 0, 0, 1]);
    // Written back flat, never as the nested form; the nested form stays nested.
    let written = to_text(&p.entries);
    assert_eq!(written, text.replace("ELSE IF", "else if"));
    assert_eq!(parse(&r, &g, &written).entries, p.entries);
    let nested = "if credits > 100\n  idle\nelse\n  if credits > 50\n    idle\n";
    assert_eq!(to_text(&parse(&r, &g, nested).entries), nested);
    // Saved as its own op; an old program (no such line) is untouched by the new field.
    let json = serde_json::to_string(&p.entries[4]).unwrap();
    assert!(json.starts_with(r#"{"op":"else_if","when":{"#), "{json}");
    assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), p.entries[4]);
    let mut g = logic_open(&r);
    put(&r, &mut g, p.entries.clone()).unwrap();
    assert!(!serde_json::to_string(&g.run.programs[0]).unwrap().contains("else_if\":null"));
    set(&mut g, "credits", "60");
    r.advance(&mut g, 1);
    // A save between the `if`'s day and the `else if`'s reloads to the same future.
    let saved = serde_json::to_string(&g).unwrap();
    let mut back: GameState = serde_json::from_str(&saved).unwrap();
    assert_eq!(back.run.programs[0].else_if, Some(2));
    r.advance(&mut g, 3);
    r.advance(&mut back, 3);
    assert_eq!(g.fingerprint(), back.fingerprint());
    // Where it can't stand, the line says why.
    let red = |t: &str| {
        let p = parse(&r, &g, t);
        p.lines.iter().find(|l| l.status == "red").and_then(|l| l.reason.clone())
    };
    assert_eq!(red("else if credits > 1\n").as_deref(), Some("an else if needs an if before it"));
    assert_eq!(
        red("if credits > 1\nelse\nelse if credits > 0\n").as_deref(),
        Some("nothing follows an else: put the else if above it")
    );
    assert_eq!(red("while credits > 1\nelse if credits > 0\n").as_deref(), Some("a while has no else if"));
    assert!(red("if credits > 1\nelse if\n").is_some(), "it takes a condition");
    assert!(red("if credits > 1\nelse if idle\n").is_some());
    // Inline loads take plain lines only.
    assert!(red("load {else if credits > 1} into B\n").is_some_and(|w| w.contains("plain lines only")));
}

#[test]
fn the_prompts_program_reads_as_three_branches() {
    let r = rules();
    let g = logic_open(&r);
    let text = "if industry tech level < 1\n  focus industry\nelse if society tech level < 2\n  focus society\nelse\n  focus fringe\n";
    let p = parse(&r, &g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    let kinds: Vec<&str> = p
        .entries
        .iter()
        .map(|e| match e.op {
            Op::If { .. } => "if",
            Op::ElseIf { .. } => "else if",
            Op::Else {} => "else",
            _ => "line",
        })
        .collect();
    assert_eq!(kinds, ["if", "line", "else if", "line", "else", "line"]);
    assert_eq!(to_text(&p.entries), text);
}

#[test]
fn an_edit_keeps_a_waiting_else_if_and_a_restart_drops_it() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, chain()).unwrap();
    set(&mut g, "credits", "60");
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].else_if, Some(2));
    // A note added above: the pointer and the waiting check move with the line.
    let mut entries = chain();
    entries.insert(0, Entry::new(Op::Note { text: "top".into() }));
    let from = std::iter::once(None).chain((0..7).map(Some)).collect();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!((entry(&g), g.run.programs[0].else_if), (3, Some(3)));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[3], Some(O::True));
    // Restarted, nothing waits; and a pointer left on an `else if` with nothing waiting
    // passes it free with its body.
    r.advance(&mut g, 100);
    put(&r, &mut g, chain()).unwrap();
    set(&mut g, "credits", "60");
    r.advance(&mut g, 1);
    g.run.programs[0].else_if = None;
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2..], [None, Some(O::Jumped), None, Some(O::Jumped), Some(O::Ran)]);
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    assert_eq!(g.run.programs[0].else_if, None);
}

/// (446) The waiting `else if`'s condition typed over in Text (a new line, no origin): the one
/// in its place is still checked; an `else if` of another chain, now under the pointer, is not.
#[test]
fn a_waiting_else_if_typed_over_is_still_checked() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, chain()).unwrap();
    set(&mut g, "credits", "60");
    r.advance(&mut g, 1);
    let mut entries = chain();
    entries[2] = else_if(credits(Cmp::Gt, "55"));
    let from = vec![Some(0), Some(1), None, Some(3), Some(4), Some(5), Some(6)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!((entry(&g), g.run.programs[0].else_if), (2, Some(2)));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2], Some(O::True));
    // Typed over in Text in two goes, the line (and so its body) not reading between them.
    put(&r, &mut g, chain()).unwrap();
    r.advance(&mut g, 1);
    let text = to_text(&chain());
    let line = to_text(&chain()[2..3]);
    for typed in ["else if credits >", "else if credits > 55"] {
        let entries = parse(&r, &g, &text.replacen(line.trim(), typed, 1)).entries;
        assert_eq!(matches!(entries[2].op, Op::Unparsed { .. }), typed.ends_with('>'));
        let from = (0u32..).zip(&entries).map(|(i, e)| (g.run.programs[0].entries[i as usize] == *e).then_some(i));
        let from = from.collect();
        r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
        assert_eq!((entry(&g), g.run.programs[0].else_if), (2, Some(2)));
    }
    // Made an `else`, its body runs: every branch above it was false.
    let entries = parse(&r, &g, "if credits > 100\n  idle\nelse\n  buy ice\nidle").entries;
    let from = vec![Some(0), Some(1), None, None, Some(6)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!((entry(&g), g.run.programs[0].else_if), (2, Some(2)));
    r.advance(&mut g, 1);
    assert!(outcomes(&g)[3].is_some() && outcomes(&g)[4].is_none(), "{:?}", outcomes(&g));
    // The waiting line's chain deleted, another's `else` in its place: its own `if` ran, so its
    // body doesn't.
    let two = parse(
        &r,
        &g,
        "if credits > 1\n  idle\nif credits > 100\n  idle\nelse if credits > 90\n  idle\nelse\n  buy ice\nidle",
    )
    .entries;
    put(&r, &mut g, two.clone()).unwrap();
    r.advance(&mut g, 3);
    assert_eq!((entry(&g), g.run.programs[0].else_if), (4, Some(4)));
    let entries = [&two[..2], &two[6..]].concat();
    let from = vec![Some(0), Some(1), Some(6), Some(7), Some(8)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!((entry(&g), g.run.programs[0].else_if), (2, None));
    // A waiting inner `else if` deleted with its body: the outer chain's is not its heir.
    let inner = vec![
        when(credits(Cmp::Gt, "1")),
        when(credits(Cmp::Gt, "100")).indent(),
        idle().indent().indent(),
        else_if(credits(Cmp::Gt, "90")).indent(),
        idle().indent().indent(),
        else_if(credits(Cmp::Gt, "2")),
        idle().indent(),
        idle(),
    ];
    put(&r, &mut g, inner.clone()).unwrap();
    r.advance(&mut g, 2);
    assert_eq!((entry(&g), g.run.programs[0].else_if), (3, Some(3)));
    let entries = [&inner[..3], &inner[5..]].concat();
    let from = vec![Some(0), Some(1), Some(2), Some(5), Some(6), Some(7)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).unwrap();
    assert_eq!((entry(&g), g.run.programs[0].else_if), (3, None));
}
