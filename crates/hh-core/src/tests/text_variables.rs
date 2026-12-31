//! (616) Text variables (docs/rules/programs-variables-text.md, *Text*): what a line may do with one, loading
//! by one, the texts one could hold, and what the editors say of it.

use std::collections::BTreeSet;

use super::complete::tab_at;
use super::support::{everything_open, lines, put, put_ok, red, reds, var, why, write};
use super::{all_lines_open, f, outcomes, rules};
use crate::modules::career::new_run;
use crate::modules::programs::{self, variables};
use crate::program_text::{complete_draft, fixes, parse_draft, to_text};
use crate::rules::Rules;
use crate::state::{Entry, GameState, LineOutcome as O, Loadout, Op, SetValue, VarType, VarValue};
use crate::Action;

/// The prompt's program, whose PhaseB declares the ideology it funds.
const MATTS: &str = "var ACTIVE_GOAL = \"max ideology\"\nvar NEXT = \"PhaseB\"\n\n\
    if ACTIVE_GOAL = \"max ideology\":\n  fund ACTIVE_IDEOLOGY\n\
    if run day > 200:\n  NEXT = \"PhaseC\"\nload NEXT into B";
const PHASE_B: &str = "var ACTIVE_IDEOLOGY = humanist\nidle";

/// Saves `text`, a line that only reads beside another program's kept as its words.
fn save(r: &Rules, g: &mut GameState, name: &str, text: &str) {
    let entries = parse_draft(r, g, text, 0).entries;
    g.career.library.push(Loadout::new(name, entries));
}

/// Everything open, one processor on Program A, and these saved programs.
fn with(r: &Rules, saved: &[(&str, &str)]) -> GameState {
    let mut g = everything_open(r, &["geopolitical_intelligence", "trade_promotion"]);
    for (name, text) in saved {
        save(r, &mut g, name, text);
    }
    g.run.programs[0].processors = 1;
    g
}

/// Each red or warned line of `text` in tab A, with what it says.
fn said(r: &Rules, g: &GameState, text: &str) -> Vec<(usize, &'static str, String)> {
    let lines = parse_draft(r, g, text, 0).lines;
    lines
        .into_iter()
        .enumerate()
        .filter_map(|(i, l)| match (l.status, l.warning) {
            ("ok" | "blank" | "note", None) => None,
            ("ok", Some(w)) => Some((i, "warned", w.full.plain())),
            (status, _) => Some((i, status, l.reason.unwrap_or_default())),
        })
        .collect()
}

fn text(g: &GameState, name: &str) -> String {
    variables::text(g, name).unwrap_or_else(|| panic!("no text {name}")).to_string()
}

#[test]
fn matts_program_reads_and_loads_by_the_day() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B), ("PhaseC", "idle\nidle")]);
    assert_eq!(said(&r, &g, MATTS), []);
    write(&r, &mut g, MATTS);
    assert_eq!(to_text(&g.run.programs[0].entries).trim_end(), MATTS);
    assert!(r.view(&g).programs[0].warnings.iter().all(Option::is_none));
    r.advance(&mut g, 12);
    assert!(g.run.day <= 200);
    assert_eq!(g.run.programs[1].source, Some(0), "PhaseB");
    g.run.day = 199;
    r.advance(&mut g, 1);
    assert_eq!((g.run.day, g.run.programs[1].source), (200, Some(0)));
    r.advance(&mut g, 12);
    assert_eq!(g.run.programs[1].source, Some(1), "PhaseC");
    assert_eq!(text(&g, "NEXT"), "PhaseC");
}

/// Every saved program the variable could name is read for its `var` lines, on and on; a program
/// one of them sets it to is as declared, before any of them is loaded.
#[test]
fn a_program_a_variable_could_load_declares_its_variables() {
    let r = rules();
    let c = "var ONLY_C = 7\nNEXT = \"Phase D\"";
    let mut g = with(&r, &[("PhaseC", c), ("Phase D", "forever var ONLY_D = titanium"), ("Other", "var ONLY_X = 1")]);
    let main = "var NEXT = \"none yet\"\nif ONLY_C > 5:\n  NEXT = \"PhaseC\"\nload NEXT into B\npromote ONLY_D";
    assert_eq!(said(&r, &g, main), []);
    write(&r, &mut g, main);
    assert_eq!(reds(&r, &g, 0), []);
    assert_eq!(variables::value(&g, "ONLY_C"), f("7"));
    assert!(!g.run.declared.contains_key("ONLY_X"), "no line could load it");
    // The new run starts them too, and a save comes back the same.
    new_run(&r, &mut g);
    write(&r, &mut g, main);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    // From a list, through another variable.
    let by_list = "var NEXT = \"\"\nvar PICK = \"\"\nPLANS = [\"Other\", \"a, b\"]\nPICK = PLANS[1]\nNEXT = PICK\nload NEXT into B\nif ONLY_X = 1:\n  idle";
    assert_eq!(said(&r, &g, by_list), []);
    // A line that names no program of the kind reads none.
    let quiet = by_list.replace("load NEXT into B\n", "");
    assert!(said(&r, &g, &quiet)[0].2.starts_with("no variable ONLY_X"), "nothing loads by NEXT");
}

#[test]
fn a_text_nothing_sets_is_warned_of_and_capitals_dont_count() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    let on = |cond: &str| format!("var ACTIVE_GOAL = \"max ideology\"\nif {cond}:\n  idle");
    let typo = on("ACTIVE_GOAL = \"max ideolgy\"");
    let warned = [(1, "warned", "Nothing sets ACTIVE_GOAL to \"max ideolgy\".".to_string())];
    assert_eq!(said(&r, &g, &typo), warned);
    assert_eq!(said(&r, &g, &on("ACTIVE_GOAL = \"Max Ideology\"")), []);
    // Either clause, a loop's too, and curly quotes read as straight.
    assert_eq!(said(&r, &g, &on("credits > 5 and ACTIVE_GOAL = “max ideolgy”")), warned);
    assert_eq!(said(&r, &g, "var A_GOAL = \"x\"\nwhile A_GOAL = \"y\":\n  idle").len(), 1);
    // The line runs as written: false, and the right text true whatever its capitals.
    write(&r, &mut g, &typo);
    let v = r.view(&g);
    let warnings = &v.programs[0].warnings;
    assert!(warnings[0].is_none() && warnings[1].as_ref().is_some_and(|w| w.short.row == "line.never_true"));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::False));
    write(&r, &mut g, &on("ACTIVE_GOAL = \"Max Ideology\""));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::True));
    // What it is set to elsewhere counts, by a line, a list, a copy, and a program only saved.
    let set = |more: &str| format!("var OTHER = \"build ships\"\n{}\n{more}", on("ACTIVE_GOAL = \"build ships\""));
    assert_eq!(said(&r, &g, &set("idle")).len(), 1);
    for more in [
        "ACTIVE_GOAL = \"Build Ships\"",
        "GOALS = [\"max ideology\", \"build ships\"]\nACTIVE_GOAL = GOALS[run number]",
        "ACTIVE_GOAL = OTHER",
        "load {ACTIVE_GOAL = \"build ships\"} into C",
    ] {
        assert_eq!(said(&r, &g, &set(more)), [], "{more}");
    }
    save(&r, &mut g, "Ships", "ACTIVE_GOAL = \"build ships\"");
    assert_eq!(said(&r, &g, &set("load \"Ships\" into B")), []);
    // And what it holds now.
    g.run.variables.insert("ACTIVE_GOAL".into(), VarValue::text("build ships"));
    assert_eq!(said(&r, &g, &set("idle")), []);
}

/// (617) A tab's unsaved edits stand for its program in what is declared, but a `load` line gives the saved
/// lines: a text only they set is no typo.
#[test]
fn a_saved_program_under_edit_still_gives_its_texts() {
    let r = rules();
    for load in ["load \"Prog\" into D", "load WHICH into D"] {
        let mut g = with(&r, &[("Prog", "GOAL = \"b\"\nidle")]);
        let text = format!("var GOAL = \"a\"\nvar WHICH = \"Prog\"\n{load}\nif GOAL = \"b\":\n  idle");
        write(&r, &mut g, &text);
        r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 2 }).unwrap();
        let declared = g.run.declared.clone();
        let edited = parse_draft(&r, &g, "idle\nidle", 2).entries;
        r.apply(&mut g, &Action::SetProgram { program: 2, entries: edited }).unwrap();
        assert_eq!((g.run.programs[2].source, g.run.programs[2].unsaved()), (Some(0), true));
        assert_eq!(said(&r, &g, &text), [], "{load}");
        assert!(r.view(&g).programs[0].warnings.iter().all(Option::is_none), "{load}");
        assert!(fixes(&r, &g, &text, 0).is_empty(), "{load}");
        assert_eq!(g.run.declared, declared, "{load}");
    }
}

/// Each `load` by a variable does what the same line does with the text typed in.
#[test]
fn a_load_by_a_variable_is_the_quoted_line() {
    let r = rules();
    for (held, edits) in [("PhaseB", false), ("PhaseB", true), ("PhaseD", false), ("phaseb", false)] {
        for shape in ["load NEXT into B\nidle", "until done:\n  load NEXT into B\nidle", "load NEXT into this\nidle"] {
            let play = |typed: bool| {
                let mut g = with(&r, &[("PhaseB", "idle\nidle\nidle")]);
                if edits {
                    let entries = vec![Entry::command("idle", 4)];
                    r.apply(&mut g, &Action::SetProgram { program: 1, entries }).unwrap();
                }
                var(&r, &mut g, "NEXT", VarValue::text(held));
                let mut entries = lines(&r, &g, shape);
                for e in entries.iter_mut().filter(|_| typed) {
                    if let Op::Act { target, .. } = &mut e.op {
                        (*target, e.var) = (Some(held.to_string()), None);
                    }
                }
                put_ok(&r, &mut g, entries);
                let mut days = Vec::new();
                for _ in 0..4 {
                    r.advance(&mut g, 1);
                    let v = r.view(&g);
                    days.push((
                        outcomes(&g),
                        why(&g, 0),
                        why(&g, 1),
                        g.run.programs[1].source,
                        to_text(&g.run.programs[1].entries),
                        g.run.programs[0].source,
                        v.programs[0].locked.clone(),
                        // The line's own words are as each is written.
                        v.programs[0].status.as_ref().map(|s| s.words().replace("NEXT", &format!("\"{held}\""))),
                    ));
                }
                days
            };
            assert_eq!(play(false), play(true), "{shape} with {held:?}, edits {edits}");
        }
    }
}

#[test]
fn a_text_that_names_nothing_fails_the_run_and_says_so() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    write(&r, &mut g, "var NEXT = \"PhaseD\"\nload NEXT into B\nidle");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    assert_eq!(why(&g, 1).as_deref(), Some("no saved program named \"PhaseD\""));
    assert_eq!(g.run.programs[1].source, None);
    // An empty text too.
    r.apply(&mut g, &Action::SetVariable { name: "NEXT".into(), value: VarValue::text("") }).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    assert_eq!(why(&g, 1).as_deref(), Some("no saved program named \"\""));
}

/// 619: a `load` line's name ignores capitals; an exact match wins, else the first in the Library.
#[test]
fn loading_by_name_ignores_capitals() {
    let r = rules();
    let plays = |g: &GameState, text: &str| {
        let mut g = g.clone();
        write(&r, &mut g, text);
        assert_eq!(reds(&r, &g, 0), [], "{text}");
        r.advance(&mut g, 3);
        g.run.programs[1].source
    };
    let g = with(&r, &[("Other", "idle"), ("PhaseB", PHASE_B)]);
    // The variable the program declares is known too.
    let by_var = "var NEXT = \"\"\nNEXT = \"phaseb\"\nload NEXT into B\nfund ACTIVE_IDEOLOGY";
    assert_eq!(plays(&g, by_var), Some(1));
    assert_eq!(plays(&g, "load \"PHASEB\" into B\nfund ACTIVE_IDEOLOGY"), Some(1));
    // Already loaded: the line is done, and the tab goes on.
    let mut held = g.clone();
    write(&r, &mut held, "load \"phaseb\" into B");
    r.advance(&mut held, 1);
    held.run.programs[1].entry = 0;
    let at = programs::load_blocked(&r, &held, 0, &held.run.programs[0].entries[0].op);
    assert_eq!((at, programs::holds_loadout(&r, &held, 1, 1)), (None, true));
    assert_eq!(programs::load_failure(&r, &held, 0, &held.run.programs[0].entries[0]), None);
    // Both saved: each loads its own, and a third spelling the first.
    let g = with(&r, &[("PhaseB", PHASE_B), ("phaseb", "idle\nidle")]);
    for (name, slot) in [("PhaseB", 0), ("phaseb", 1), ("PHASEB", 0)] {
        assert_eq!(plays(&g, &format!("load \"{name}\" into B")), Some(slot), "{name}");
        assert_eq!(plays(&g, &format!("var NEXT = \"{name}\"\nload NEXT into B")), Some(slot), "{name}");
    }
    // Saving still minds them: another spelling is another program.
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    write(&r, &mut g, "idle");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "phaseb".into() }).unwrap();
    assert_eq!(g.career.library.len(), 2);
}

#[test]
fn load_talents_takes_a_text_variable() {
    let r = rules();
    let mut g = all_lines_open(&r);
    g.run.programs[0].processors = 1;
    let setup =
        crate::state::CortexSetup { order: vec!["serenity-cap".into()], ..crate::state::CortexSetup::default() };
    g.career.talents = vec![crate::state::TalentSetup { name: "Main".into(), setup }];
    write(&r, &mut g, "var SETUP = \"Main\"\nload talents SETUP\nidle");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], None, "locked until the Cortex opens");
    let quoted = {
        let mut h = g.clone();
        write(&r, &mut h, "load talents \"Main\"");
        r.view(&h).programs[0].locked[0].clone()
    };
    assert!(quoted.is_some());
    assert_eq!(r.view(&g).programs[0].locked[1], quoted);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    for name in ["Main", "MAIN"] {
        let mut h = g.clone();
        r.apply(&mut h, &Action::SetVariable { name: "SETUP".into(), value: VarValue::text(name) }).unwrap();
        r.advance(&mut h, 2);
        assert!(crate::modules::cortex::following(&h, 0), "{name}: the setup is the plan");
    }
    r.apply(&mut g, &Action::SetVariable { name: "SETUP".into(), value: VarValue::text("Mian") }).unwrap();
    while outcomes(&g)[1].is_none() {
        r.advance(&mut g, 1);
    }
    let said = why(&g, 1);
    assert_eq!((outcomes(&g)[1], said.as_deref()), (Some(O::Failed), Some("no saved talent setup named \"Mian\"")));
}

/// What a line can't do with a text, each with its reason.
#[test]
fn the_wrong_type_is_red() {
    let r = rules();
    let mut g = everything_open(&r, &["geopolitical_intelligence"]);
    var(&r, &mut g, "GOAL", VarValue::text("max ideology"));
    var(&r, &mut g, "COUNT", f("3"));
    var(&r, &mut g, "AXIS", VarValue::named(VarType::Ideology, "humanist").unwrap());
    for (line, says) in [
        ("GOAL = 5", "GOAL is a text"),
        ("GOAL = COUNT", "GOAL is a text"),
        ("GOAL = AXIS", "GOAL is a text"),
        ("GOAL = humanist", "goes in quotes"),
        ("GOAL = GOAL + 1", "GOAL is a text"),
        ("COUNT = \"five\"", "COUNT is a number"),
        ("AXIS = \"humanist\"", "AXIS is an ideology"),
        ("AXIS = GOAL", "AXIS is an ideology"),
        ("if GOAL > \"a\":", "= alone"),
        ("if GOAL = 5:", "GOAL is a text"),
        ("if GOAL = COUNT:", "GOAL is a text"),
        ("if GOAL = humanist:", "goes in quotes"),
        ("if COUNT = \"five\":", "COUNT is a number"),
        ("if credits > GOAL:", "GOAL is a text"),
        ("if credits = \"five\":", ""),
        ("fund GOAL", "GOAL is a text"),
        ("build GOAL up to 3", ""),
        ("build solar panel up to GOAL", "GOAL is a text"),
        ("load COUNT into B", "COUNT is a number"),
        ("load AXIS into B", "AXIS is an ideology"),
        ("load talents COUNT", "COUNT is a number"),
        ("load MISSING into B", "no variable MISSING"),
        ("load talents MISSING", "no variable MISSING"),
        ("MIXED = [\"a\", 5]", "text"),
        ("var FRESH = \"a\" + \"b\"", ""),
        ("GOAL = \"a\" + \"b\"", ""),
        ("GOAL = \"open", ""),
    ] {
        let got = red(&r, &g, line).unwrap_or_else(|| panic!("{line} reads"));
        assert!(got.contains(says), "{line}: {got}");
    }
    // A name typed in capitals and an amount go on taking their own.
    for line in ["load GOAL into B", "load talents GOAL", "if GOAL = GOAL:", "GOAL = GOAL", "GOAL = \"\""] {
        assert_eq!(red(&r, &g, line), None, "{line}");
    }
}

/// A text is written as typed and holds what a line's other marks mean elsewhere.
#[test]
fn a_text_keeps_every_character() {
    let r = rules();
    let mut g = with(&r, &[]);
    let odd = ["a, b", "x; y", "50% #1: {go} [2]", "GOAL = 5", "Max  IDEOLOGY", " led ", "into B", "it's é 中", ""];
    for t in odd {
        for line in [
            format!("var GOAL = \"{t}\""),
            format!("var GOAL = \"\"\nGOAL = \"{t}\""),
            format!("var GOAL = \"{t}\"\nif GOAL = \"{t}\" and credits > 5:"),
            format!("var GOAL = \"{t}\"\nGOALS = [\"{t}\", \"b\"]\nGOAL = GOALS[1]"),
            format!("var GOAL = \"\"\nload {{GOAL = \"{t}\"; idle}} into B"),
        ] {
            write(&r, &mut g, &line);
            let entries = &g.run.programs[0].entries;
            assert_eq!(to_text(entries).trim_end(), line);
            let json = serde_json::to_string(entries).unwrap();
            assert_eq!(&serde_json::from_str::<Vec<Entry>>(&json).unwrap(), entries);
        }
    }
    write(&r, &mut g, "var GOAL = “Max  Ideology”\nGOAL = ”a, b“");
    assert_eq!(text(&g, "GOAL"), "Max  Ideology");
    r.advance(&mut g, 1);
    assert_eq!(text(&g, "GOAL"), "a, b");
    assert_eq!(to_text(&g.run.programs[0].entries).trim_end(), "var GOAL = \"Max  Ideology\"\nGOAL = \"a, b\"");
}

/// 616's review: names that start as a block line does, a stray sign, and what an edit leaves behind.
#[test]
fn the_reviews_slips_stay_fixed() {
    let r = rules();
    let b = "var ONLY_B = 1\nidle";
    let mut g = with(&r, &[("PhaseB", b), ("PhaseC", "idle"), ("Director", "var NEXT = \"PhaseB\"\nload NEXT into C")]);
    for name in ["IF_GOAL", "IF2", "WHILE_PLAN", "ELSE_IF_X"] {
        let text = format!("var {name} = \"a\"\nLISTED = [\"b\", \"c\"]\n{name} = \"b\"\nif {name} = \"b\":\n  idle");
        assert_eq!(said(&r, &g, &text), [], "{name}");
        assert_eq!(said(&r, &g, &format!("{name}S = [\"b\", \"c\"]")), [], "{name}");
    }
    for bad in ["if GOAL = \"x\"%:", "if GOAL = ⟦0⟧:", "if GOAL = \"x\" and GOAL = ⟦0⟧:"] {
        assert_eq!(said(&r, &g, &format!("var GOAL = \"x\"\n{bad}"))[0].1, "red", "{bad}");
    }
    // The panel lets go of the only text that names PhaseB, in a saved program's line.
    write(&r, &mut g, "load \"Director\" into B");
    assert!(g.run.declared.contains_key("ONLY_B"));
    r.apply(&mut g, &Action::SetVariable { name: "NEXT".into(), value: VarValue::text("PhaseC") }).unwrap();
    assert!(!g.run.declared.contains_key("ONLY_B"));
    // A `load` line given another variable is another instruction: the day's outcome isn't its.
    write(&r, &mut g, "var ONE = \"PhaseB\"\nvar TWO = \"PhaseC\"\nload ONE into B\nidle");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2], Some(O::Ran));
    write(&r, &mut g, "var ONE = \"PhaseB\"\nvar TWO = \"PhaseC\"\nload TWO into B\nidle");
    assert_eq!(outcomes(&g)[2], None);
}

#[test]
fn a_list_of_texts_gives_one() {
    let r = rules();
    let mut g = with(&r, &[]);
    write(&r, &mut g, "var GOAL = \"\"\nGOALS = [\"max ideology, first\", \"build ships\"]\nGOAL = GOALS[run number]");
    for (run, want) in [(1, "max ideology, first"), (2, "build ships")] {
        g.career.run_number = run;
        r.advance(&mut g, 1);
        assert_eq!(text(&g, "GOAL"), want);
    }
}

/// How long a text lasts is as for any value: this one through a new run, past the program that set it.
#[test]
fn a_forever_text_outlives_its_program() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    write(&r, &mut g, "forever var PLAN = \"\"\nPLAN = \"PhaseB\"");
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: Vec::new() }).unwrap();
    new_run(&r, &mut g);
    // Its value alone names the program whose variable this uses.
    let uses = "load PLAN into B\nACTIVE_IDEOLOGY = rationalist";
    assert_eq!(said(&r, &g, &format!("{uses}\nif PLAN = \"phaseb\":\n  idle")), []);
    write(&r, &mut g, uses);
    assert_eq!(text(&g, "PLAN"), "PhaseB");
    assert_eq!(reds(&r, &g, 0), []);
}

/// The panel's edits: a text starts empty, takes one a line can write, and refuses another.
#[test]
fn the_panel_adds_and_changes_a_text() {
    let r = rules();
    let mut g = with(&r, &[]);
    write(&r, &mut g, "var GOAL = 3");
    r.apply(&mut g, &Action::SetVariableType { name: "GOAL".into(), kind: VarType::Text }).unwrap();
    assert_eq!(to_text(&g.run.programs[0].entries).trim_end(), "var GOAL = \"\"");
    let set =
        |g: &mut GameState, t: &str| r.apply(g, &Action::SetVariable { name: "GOAL".into(), value: VarValue::text(t) });
    set(&mut g, "Max Ideology").unwrap();
    assert_eq!(to_text(&g.run.programs[0].entries).trim_end(), "var GOAL = \"Max Ideology\"");
    let long = "x".repeat(r.p.programs.line_text_max + 1);
    for bad in ["a \"b\"", "a “b”", "two\nlines", "a\tb", &long] {
        assert!(set(&mut g, bad).is_err(), "{bad:?}");
    }
    let v = r.view(&g);
    let types: Vec<_> = v.variable_types.iter().map(|t| t.label.as_str()).collect();
    assert_eq!(types, ["Number", "Ideology", "Resource", "Project", "Text"]);
    let row = &v.variables[0];
    let json = serde_json::to_value(row).unwrap();
    assert_eq!((&json["kind"], &json["start"]["text"]), (&"text".into(), &"Max Ideology".into()));
    assert_eq!(json["current_name"], "\"Max Ideology\"");
}

/// What the Text mode completes beside a text variable.
#[test]
fn completion_offers_the_variables_and_their_texts() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    var(&r, &mut g, "COUNT", f("3"));
    let top = "var NEXT = \"PhaseB\"\nvar OTHER = \"Late Plan\"\n";
    for (line, want) in [
        ("load NE", "load NEXT"),
        ("load NEXT", "load NEXT into "),
        ("load NEXT in", "load NEXT into "),
        ("if NEXT = \"PhaseB\" and cred", "if NEXT = \"PhaseB\" and credits"),
        ("load talents NE", "load talents NEXT"),
        ("if NEXT = \"ph", "if NEXT = \"PhaseB\""),
        ("if NEXT = ", "if NEXT = \"PhaseB\""),
        ("if NEXT = \"", "if NEXT = \"PhaseB\""),
        ("NEXT = ph", "NEXT = \"PhaseB\""),
        ("if NEXT =", ""),
        ("NEXT = \"la", ""),
        ("load CO", ""),
    ] {
        let text = format!("{top}{line}");
        let got = complete_draft(&r, &g, &text, 2, 0).map(|c| {
            let kept: String = line.chars().take(line.chars().count() - c.back).collect();
            kept + &c.insert
        });
        assert_eq!(got.unwrap_or_default().to_lowercase(), want.to_lowercase(), "{line}");
    }
    // The other way in, of the text alone, says the same.
    var(&r, &mut g, "NEXT", VarValue::text("PhaseB"));
    assert_eq!(tab_at(&r, &g, "load NE", 0).as_deref(), Some("load NEXT"));
}

/// The typo warning's one-letter fix, and a missing variable's `var` line.
#[test]
fn a_click_puts_the_text_right_and_adds_the_var_line() {
    let r = rules();
    let g = with(&r, &[]);
    let typo = "var GOAL = \"Max Ideology\"\nif GOAL = \"max ideolgy\":\n  idle";
    let got = fixes(&r, &g, typo, 0);
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].line, got[0].at, got[0].text.as_str()), (1, 1, "if GOAL = \"Max Ideology\":"));
    // Two as close, or none: no offer.
    for (a, b) in [("max ideologx", "max ideologz"), ("build ships", "idle")] {
        let text = format!("var GOAL = \"{a}\"\nif GOAL = \"max ideology\":\n  GOAL = \"{b}\"");
        assert!(fixes(&r, &g, &text, 0).is_empty(), "{text}");
    }
    let got = fixes(&r, &g, "idle\nGOAL = \"max ideology\"", 0);
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].line, got[0].at, got[0].text.as_str()), (1, 0, "var GOAL = \"max ideology\""));
}

#[test]
fn hovering_a_text_variable_says_its_value() {
    let r = rules();
    let mut g = with(&r, &[("PhaseB", PHASE_B)]);
    write(&r, &mut g, "var NEXT = \"PhaseB\"\nload NEXT into B\nif NEXT = \"PhaseB\":");
    for line in [1, 2] {
        let hovers = crate::program_hovers::program_line(&r, &g, 0, line);
        let json = serde_json::to_string(&hovers).unwrap();
        assert!(json.contains("\\\"PhaseB\\\""), "line {line}: {json}");
    }
}

/// The variables of a line that loads by one, and what its type may not become while it does.
#[test]
fn a_load_line_uses_its_variable() {
    let r = rules();
    let mut g = with(&r, &[]);
    write(&r, &mut g, "var NEXT = \"PhaseB\"\nload NEXT into B");
    let e = &g.run.programs[0].entries[1];
    assert_eq!((variables::loads_by(e), e.var.as_deref()), (Some("NEXT"), Some("NEXT")));
    let change = Action::SetVariableType { name: "NEXT".into(), kind: VarType::Number };
    assert_eq!(r.apply(&mut g, &change).unwrap_err(), "NEXT is used by Program A, line 2");
    let entries = vec![Entry::new(Op::Set { var: "NEXT".into(), value: SetValue::Text("a \"b\"".into()) })];
    assert!(put(&r, &mut g, entries).is_err() || !reds(&r, &g, 0).is_empty(), "no line could write it");
    let names: BTreeSet<String> = variables::walk(&r, &g, &[]).texts().of(&g, "NEXT");
    assert!(names.contains("PhaseB"), "what it holds now");
}
