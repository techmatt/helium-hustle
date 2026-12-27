//! (509) `assign processors E 1, C all`: several tabs on one line (docs/rules/programs-verbs.md),
//! and `all` / `max` read either way and written the one right way.

use super::support::{lines, own};
use super::{all_lines_open, f, outcomes, rules};
use crate::modules::programs;
use crate::program_highlight::tokens;
use crate::program_text::{instructions, op_text, parse, parse_op, to_text};
use crate::state::{Entry, GameState, LineOutcome as O};
use crate::{Action, Rules};

/// Every line open, five processors to place, `held` of them on tabs A, B, C...
fn game(r: &Rules, held: &[u32]) -> GameState {
    let mut g = all_lines_open(r);
    own(&mut g, "solar_panel", 20);
    own(&mut g, "data_center", 1);
    let each = programs::capacity(&g);
    assert_eq!(each, 1, "a Data Center a processor");
    own(&mut g, "data_center", 5);
    assert_eq!(programs::capacity(&g), 5);
    for (p, n) in g.run.programs.iter_mut().zip(held.iter().chain(std::iter::repeat(&0))) {
        p.processors = *n;
    }
    g
}

fn held(g: &GameState) -> Vec<u32> {
    g.run.programs.iter().map(|p| p.processors).collect()
}

/// Puts `text` in tab A.
fn program(r: &Rules, g: &mut GameState, text: &str) {
    let entries = lines(r, g, text);
    r.apply(g, &Action::SetProgram { program: 0, entries }).unwrap();
}

/// What line 0 of tab A did on one day.
fn run(r: &Rules, g: &mut GameState, text: &str) -> O {
    program(r, g, text);
    r.advance(g, 1);
    outcomes(g)[0].expect("ran")
}

fn why(r: &Rules, g: &GameState) -> Option<String> {
    r.view(g).programs[0].results[0].as_ref().and_then(|x| x.why.clone())
}

/// Matt's example: the same split on the first pass and every one after, whichever way the tabs
/// are listed and wherever the processors stood.
#[test]
fn the_same_split_every_pass_in_any_order_from_anywhere() {
    let r = rules();
    for text in ["assign processors E 1, C all", "assign processors C all, E 1"] {
        for start in [[1, 0, 0, 0, 0], [1, 0, 4, 0, 0], [1, 0, 0, 0, 4], [1, 0, 2, 0, 1], [1, 0, 1, 0, 0]] {
            let mut g = game(&r, &start);
            assert_eq!(run(&r, &mut g, text), O::Ran, "{text} from {start:?}");
            for _ in 0..3 {
                assert_eq!(held(&g), [1, 0, 3, 0, 1], "{text} from {start:?}");
                r.advance(&mut g, 1);
                assert_eq!(outcomes(&g)[0], Some(O::Done), "{text}: each already holds its share");
            }
        }
    }
}

#[test]
fn tabs_not_listed_are_never_touched_and_the_rest_stays_free() {
    let r = rules();
    let mut g = game(&r, &[1, 2, 0, 0, 0]);
    assert_eq!(run(&r, &mut g, "assign processors E 1, C all"), O::Ran);
    assert_eq!(held(&g), [1, 2, 1, 0, 1], "B keeps its two");
    // With no `all`, what is left stays free; 0 takes a tab's away.
    assert_eq!(run(&r, &mut g, "assign processors C 0, E 1"), O::Ran);
    assert_eq!((held(&g), programs::free(&g)), (vec![1, 2, 0, 0, 1], 1));
    // The running tab only when it is listed.
    assert_eq!(run(&r, &mut g, "assign processors this 2, B 1, D all"), O::Ran);
    assert_eq!(held(&g), [2, 1, 0, 1, 1]);
}

/// One line, one day, however many processors its own tab has or loses.
#[test]
fn one_line_one_day() {
    let r = rules();
    let mut g = game(&r, &[3, 0, 0, 0, 0]);
    program(&r, &mut g, "assign processors A 1, C all\n5x idle");
    r.advance(&mut g, 1);
    assert_eq!((outcomes(&g)[0], held(&g)), (Some(O::Ran), vec![1, 0, 4, 0, 0]));
    assert_eq!(g.run.programs[0].entry, 1);
}

/// Too few for the numbers: the tabs named first come first, `all` gets none, the hover says so.
#[test]
fn a_shortage_serves_the_first_named_first() {
    let r = rules();
    let mut g = game(&r, &[1, 0, 0, 0, 0]);
    assert_eq!(run(&r, &mut g, "assign processors D 3, E 3, C all"), O::Ran);
    assert_eq!(held(&g), [1, 0, 0, 3, 1]);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done), "it gives what it can and rests there");
    assert!(why(&r, &g).is_some_and(|w| w.contains("fewer than its numbers")), "{:?}", why(&r, &g));
    assert_eq!(run(&r, &mut g, "assign processors C all, E 3, D 3"), O::Ran);
    assert_eq!(held(&g), [1, 0, 0, 1, 3]);
}

#[test]
fn a_number_may_be_a_variable_read_as_it_runs() {
    let r = rules();
    let mut g = game(&r, &[1, 0, 0, 0, 0]);
    r.apply(&mut g, &Action::SetVariable { name: "CREW".into(), value: f("2").into() }).unwrap();
    let text = "assign processors E CREW, D CREW, C all";
    assert_eq!(run(&r, &mut g, text), O::Ran);
    assert_eq!(held(&g), [1, 0, 0, 2, 2]);
    assert_eq!(to_text(&g.run.programs[0].entries), format!("{text}\n"));
    assert_eq!(g.run.programs[0].entries[0].variables(), ["CREW", "CREW"]);
    assert!(r.apply(&mut g, &Action::RemoveVariable { name: "CREW".into() }).is_err(), "the line names it");
    assert_eq!(parse(&r, &g, "assign processors E NOPE, C all").lines[0].status, "red", "not in the table");
    // Blocks keeps its box: no read-only text.
    assert_eq!(r.view(&g).programs[0].texts[0], None);
}

/// `this` is the tab the line ends up in, in braces too; beside that tab's own letter it fails and
/// moves nothing.
#[test]
fn this_and_braces() {
    let r = rules();
    let mut g = game(&r, &[1, 1, 0, 0, 0]);
    program(&r, &mut g, "load {assign processors C 1, this all} into B");
    r.advance(&mut g, 1);
    r.advance(&mut g, 1);
    assert_eq!(held(&g), [1, 3, 1, 0, 0]);
    assert_eq!(to_text(&g.run.programs[1].entries), "assign processors C 1, this all\n");
    let mut g = game(&r, &[1, 0, 0, 0, 0]);
    assert_eq!(run(&r, &mut g, "assign processors A 1, this all"), O::Failed);
    assert_eq!(held(&g), [1, 0, 0, 0, 0]);
    assert!(why(&r, &g).is_some_and(|w| w.contains("Program A twice")), "{:?}", why(&r, &g));
}

#[test]
fn what_doesnt_read_says_why() {
    let r = rules();
    let g = game(&r, &[1]);
    let red = |text: &str| {
        let p = parse(&r, &g, text);
        assert_eq!(p.lines[0].status, "red", "{text}");
        p.lines[0].reason.clone().unwrap()
    };
    for text in ["assign processors E 1, E all", "assign processors E 1, e 2", "assign processors p5 1, E 2"] {
        assert!(red(text).contains("Program E is named twice"), "{text}: {}", red(text));
    }
    assert!(red("assign processors this 1, this 2").contains("named twice"));
    assert!(red("assign processors E all, C max").contains("only one tab can take all"));
    assert!(red("assign processors E 1, Z all").contains("Program Z"));
    for text in
        ["assign processors E, C 1", "assign processors E 1,", "assign processors E 1,, C 1", "assign processors"]
    {
        red(text);
    }
    for text in ["C all - 1", "C all-1", "C max - 1", "C all \u{2212} 1", "E 1, C all - 1"] {
        let why = red(&format!("assign processors {text}"));
        assert!(why.contains("assign processors E 1, C all"), "{text}: {why}");
    }
    assert!(red("load {assign processors E 1, E 2} into B").contains("named twice"));
}

#[test]
fn it_is_written_back_one_way_and_kept_in_a_save() {
    let r = rules();
    for (typed, written) in [
        ("ASSIGN processors e 1 ,c ALL", "assign processors E 1, C all"),
        ("assign processors p5 1,3 max", "assign processors E 1, C all"),
        ("assign processors THIS 0, tab b 2", "assign processors this 0, B 2"),
    ] {
        let op = parse_op(typed).unwrap();
        assert_eq!(op_text(&op), written);
        assert_eq!(parse_op(written).unwrap(), op);
        let json = serde_json::to_string(&Entry::new(op.clone())).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap().op, op, "{json}");
    }
    // The one-tab form is the line it always was.
    let one = serde_json::to_string(&Entry::new(parse_op("assign processors C max").unwrap())).unwrap();
    assert_eq!(one, r#"{"op":"act","verb":"assign_processors","tab":2,"amount":"all"}"#);
    let mut g = game(&r, &[1]);
    program(&r, &mut g, "assign processors E 1, C all");
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back.run.programs[0].entries, g.run.programs[0].entries);
}

/// Metaprogramming's, as the one-tab line is.
#[test]
fn it_waits_for_metaprogramming() {
    let r = rules();
    let mut g = game(&r, &[1]);
    g.career.flags.remove(programs::META_FLAG);
    let p = parse(&r, &g, "assign processors E 1, C all");
    assert_eq!((p.lines[0].status, p.lines[0].reason.as_deref()), ("amber", Some(programs::META_LOCKED)));
}

/// `this` after a comma is a tab too.
#[test]
fn it_is_colored() {
    let line = "assign processors E 1, this all";
    let cut: Vec<(&str, &str)> = tokens(line)[0].iter().map(|t| (&line[t.from..t.to], t.kind)).collect();
    assert_eq!(cut, [("assign processors", "verb"), ("1", "number"), ("this", "thing")]);
}

/// The one right word: `all` for things the player has, `max` for the highest setting.
#[test]
fn the_other_of_all_and_max_reads_as_the_right_one() {
    for (typed, written) in [
        ("fund picket all", "fund picket max"),
        ("fund picket all up to 3", "fund picket max up to 3"),
        ("fund picket propellant all", "fund picket propellant max"),
        ("assign processors C max", "assign processors C all"),
        ("run smelter max", "run smelter all"),
        ("RUN smelter MAX", "run smelter all"),
        ("load pads max", "load pads"),
        ("launch pads max", "launch pads"),
    ] {
        assert_eq!(parse_op(typed).as_ref().map(op_text).as_deref(), Ok(written), "{typed}");
        assert_eq!(parse_op(written), parse_op(typed));
    }
    let r = rules();
    let g = game(&r, &[1]);
    for text in ["set pads titanium up to max", "set pads titanium max", "send science max%", "pay atlas max%"] {
        assert_eq!(parse(&r, &g, text).lines[0].status, "red", "{text}");
    }
}

/// Each longer form stands under its instruction, reads as the panel inserts it, and has a card.
#[test]
fn the_longer_forms_stand_under_their_instruction() {
    let r = rules();
    let g = game(&r, &[1]);
    let text = "if credits > 0:\n  idle";
    let groups = instructions(&r, &g, text, 1);
    let under = |label: &str| -> Vec<&str> {
        let found = groups.iter().flat_map(|x| &x.items).find(|i| i.label == label);
        found.unwrap_or_else(|| panic!("{label}")).forms.iter().map(|i| i.label.as_str()).collect()
    };
    assert_eq!(under("assign processors <tab> <N | all>"), ["assign processors <tab> N, <tab> all"]);
    assert_eq!(under("load \"<program>\" into <tab>"), ["load {<lines>} into <tab>", "load {} into <tab>"]);
    assert_eq!(under("<variable> = <value>").len(), 2);
    assert_eq!(under("if <reading> <comparison> N:"), ["else if <reading> <comparison> N:"]);
    for i in groups.iter().flat_map(|x| x.all()) {
        assert!(i.forms.iter().all(|x| x.card.is_some() && x.forms.is_empty()), "{}", i.label);
        assert!(!i.label.contains("this"), "{}", i.label);
        let shown = i.text.trim();
        if !i.unavailable && !shown.starts_with("else") {
            assert_ne!(parse(&r, &g, shown).lines[0].status, "red", "{}: {shown}", i.label);
        }
    }
}
