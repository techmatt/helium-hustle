//! (328) Program variables (docs/rules/programs-variables.md): `X = value`, a variable where a
//! number goes, the unlock and the text form. What declares them: `var_lines.rs`.

use super::support::{assign, coloned, lines, own, put, var};
use super::{all_lines_open, f, logic_open, outcomes, rules, set};
use crate::modules::programs::variables;
use crate::program_text::{entry_text, parse, parse_line};
use crate::state::{Cmp, Entry, LineOutcome as O, Op, Reading, SetValue};
use crate::{Action, Fx};

#[test]
fn lines_read_and_write_their_variables() {
    for line in [
        "RESERVE = 3000",
        "MODE = 2",
        "STEP = STEP + 1",
        "STEP = STEP - 2.5",
        "STEP = STEP * 2.5",
        "STEP = STEP / 3",
        "STEP = STEP * -1",
        "STEP = STEP * RATE",
        "STEP = STEP / RATE",
        "LEFT = credits",
        "FILL = energy%",
        "COPY = MODE",
        "DAYS = run day",
        "while credits < RESERVE",
        "if MODE = 2 and energy < LOW%",
        "if alert level < ALERT_GOAL%",
        "BATCH x sell cloud compute",
        "build solar panel up to PANELS",
        "assign processors B CORES",
        "send science SHARE%",
        "fund aegis RATE",
    ] {
        let (op, v) = parse_line(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        let e = Entry { var: v, ..Entry::new(op) };
        assert_eq!(entry_text(&e), coloned(line), "reads back as written");
    }
    // A game name in capitals is the name, not a variable.
    assert_eq!(parse_line("fund AEGIS").unwrap().1, None);
    // ... so one where a number goes says so.
    let e = parse_line("build smelter up to SMELTER").unwrap_err();
    assert!(e.contains("SMELTER is a name in the game"), "{e}");
    assert_eq!(parse_line("BATCH x sell cloud compute").unwrap().1.as_deref(), Some("BATCH"));
    // No general expressions; a variable only where a number goes.
    for line in ["A1 = B1 + 2", "A1 = B1 / 2", "A1 = A1 * 2 + 1", "A1 = A1 ** 2", "A1 = 2 * A1", "A1 = A1 /"] {
        assert!(parse_line(line).is_err(), "{line}");
    }
    assert!(parse_line("focus MODE").is_err());
    assert!(parse_line("mode = 2").unwrap_err().contains("(MODE)"), "a name is in capitals");
    // 487: no `SET` any more: the error gives the line without it.
    assert_eq!(parse_line("SET MODE = 2").unwrap_err(), "no SET: write MODE = 2");
    assert_eq!(parse_line("set mode = credits").unwrap_err(), "no SET: write MODE = credits");
    // (329) One letter in capitals is no name: no `(X)` suggested.
    let e = parse_line("x = 3").unwrap_err();
    assert!(!e.contains("(X)") && e.contains("at least two characters"), "{e}");
    // `set pads` gives no variable a value.
    assert!(matches!(parse_line("set pads helium-3 2").unwrap().0, Op::Act { .. }));
}

#[test]
fn an_unknown_variable_is_red() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let p = parse(&r, &g, "while credits < RESERVE\n  sell cloud compute");
    assert_eq!(p.lines[0].status, "red");
    assert!(p.lines[0].reason.as_deref().is_some_and(|w| w.contains("no variable RESERVE")), "{:?}", p.lines[0]);
    // 487: a line giving it a value doesn't make it, and says where one is made.
    let p = parse(&r, &g, "RESERVE = 3000\n\nwhile credits < RESERVE\n  sell cloud compute");
    assert_eq!((p.lines[0].status, p.entries.len()), ("red", 3));
    let why = "no variable RESERVE: add var RESERVE = <value> at the top of this program";
    assert_eq!(p.lines[0].reason.as_deref(), Some(why));
    assert!(g.run.declared.is_empty());
    // Declared, it is an ordinary line, and changes no start value as it is read.
    let mut with = g.clone();
    var(&r, &mut with, "RESERVE", f("5"));
    let p = parse(&r, &with, "RESERVE = 3000\n\nwhile credits < RESERVE\n  sell cloud compute");
    assert!(p.lines.iter().all(|l| l.status != "red") && matches!(p.entries[0].op, Op::Set { .. }), "{:?}", p.lines);
    // set_program keeps a line naming one no program declares as red text, until one does.
    let (op, v) = parse_line("BATCH x idle").unwrap();
    let line = Entry { var: v, ..Entry::new(op) };
    put(&r, &mut g, vec![line.clone()]).unwrap();
    assert!(matches!(g.run.programs[0].entries[0].op, Op::Unparsed { .. }));
    var(&r, &mut g, "BATCH", f("3"));
    assert_eq!(g.run.programs[0].entries, [line]);
    // Removing it is refused while a line uses it.
    let remove = Action::RemoveVariable { name: "BATCH".into() };
    assert_eq!(r.apply(&mut g, &remove).unwrap_err(), "BATCH is used by Program A, line 1");
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    r.apply(&mut g, &remove).unwrap();
    assert!(g.run.declared.is_empty() && g.run.programs[4].entries.is_empty());
    // Names: capitals, at least two characters, never a game name.
    for bad in ["B", "lower", "AEGIS", "9LIVES"] {
        let add = Action::AddVariable { program: 0, name: bad.into(), value: f("1").into(), life: Default::default() };
        assert!(r.apply(&mut g, &add).is_err(), "{bad}");
        assert_eq!(parse(&r, &g, &format!("var {bad} = 1")).lines[0].status, "red", "{bad}");
    }
}

#[test]
fn one_tab_steers_another_through_a_shared_variable() {
    let r = rules();
    let mut g = all_lines_open(&r);
    own(&mut g, "data_center", 2);
    var(&r, &mut g, "MODE", f("0"));
    // Program A, the director: after day 2, MODE is 1. Program B reacts.
    let a = lines(&r, &g, "if run day > 2\n  MODE = 1\nidle");
    // SEEN isn't declared yet: its line is red until it is.
    assert!(parse(&r, &g, "SEEN = SEEN + 1").lines[0].status == "red");
    var(&r, &mut g, "SEEN", f("0"));
    let b = lines(&r, &g, "if MODE = 1\n  SEEN = SEEN + 1\nidle");
    put(&r, &mut g, a).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: b }).unwrap();
    assign(&r, &mut g, 0, 1);
    assign(&r, &mut g, 1, 1);
    for _ in 0..12 {
        set(&mut g, "credits", "1000");
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    assert_eq!(variables::value(&g, "MODE"), f("1"));
    let seen = variables::value(&g, "SEEN");
    assert!(seen >= f("1"), "B saw the director's MODE: {seen}");
    // The view shows each one's start and current value.
    let v = r.view(&g);
    let mode = v.variables.iter().find(|x| x.name == "MODE").unwrap();
    assert_eq!((&mode.start, &mode.current), (&Some(f("0").into()), &f("1").into()));
    assert!(v.meta_open);
    // A new run starts from the start values, once a program declares them again.
    let entries = g.run.programs[4].entries.clone();
    crate::modules::career::new_run(&r, &mut g);
    r.apply(&mut g, &Action::SetProgram { program: 4, entries }).unwrap();
    assert!(variables::known(&g, "MODE"));
    assert_eq!(variables::value(&g, "MODE"), f("0"));
    assert_eq!(variables::value(&g, "SEEN"), f("0"));
}

#[test]
fn a_variable_stands_after_percent() {
    use crate::modules::programs as prog;
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "CYCLE", f("3"));
    let e = lines(&r, &g, "if run day % CYCLE = 0\n  idle");
    assert_eq!(entry_text(&e[0]), "if run day % CYCLE = 0:");
    assert_eq!(e[0].variables(), vec!["CYCLE"]);
    let Op::If { when } = &e[0].op else { panic!("an if") };
    g.run.day = 6;
    assert!(prog::clause_holds(&r, &g, &when.first), "6 % 3 = 0");
    var(&r, &mut g, "CYCLE", f("4"));
    assert!(!prog::clause_holds(&r, &g, &when.first), "6 % 4 = 2");
    // Below 1 it reads nothing, as `% 0` does: the clause is false.
    var(&r, &mut g, "CYCLE", f("0"));
    assert!(!prog::clause_holds(&r, &g, &when.first));
}

#[test]
fn capital_words_the_parser_knows_read_as_themselves() {
    // A keyword or verb in capitals beside a variable reads as written.
    let (op, var) = parse_line("IF credits < RESERVE").unwrap();
    assert!(matches!(op, Op::If { .. }) && var.is_none());
    assert_eq!(entry_text(&Entry::at(op, 0)), "if credits < RESERVE:");
    assert_eq!(parse_line("pay ATLAS BATCH").unwrap().1.as_deref(), Some("BATCH"));
    // A reading's word is no variable's name: `DAY` is the run day either way.
    let r = rules();
    assert!(variables::name_ok(&r, "DAY").is_err() && variables::name_ok(&r, "ALL").is_err());
    // 446: `fund <project> MAX` reads as the most a day.
    assert!(variables::name_ok(&r, "MAX").is_err());
    // 493: `buy ENERGY` would read as Buy Energy (613: `POWER` is free).
    assert!(variables::name_ok(&r, "POWER").is_ok());
    assert!(variables::name_ok(&r, "ENERGY").is_err());
    let Op::If { when } = parse_line("if DAY > LIMIT").unwrap().0 else { panic!("an if") };
    assert_eq!((when.first.reading, when.first.var.as_deref()), (Reading::RunDay, Some("LIMIT")));
    // Errors name the variable, never its stand-in number.
    let e = parse_line("focus MODE").unwrap_err();
    assert!(e.contains("MODE") && !e.contains("4000000000"), "{e}");
    // 487: a resource in capitals on the right is the resource; no variable takes its name.
    assert_eq!(entry_text(&Entry::new(parse_line("LEFT = CREDITS").unwrap().0)), "LEFT = credits");
    for line in ["CREDITS = 5", "credits = 5", "LEFT = LEFT + SMELTER"] {
        assert!(parse_line(line).unwrap_err().contains("is a name in the game"), "{line}");
    }
    // A sign outside ASCII is an error, not a panic.
    assert!(parse_line("AB = ×2").is_err());
    assert!(parse_line("AB = −5").is_err());
}

#[test]
fn a_set_step_may_be_a_variable() {
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "TOTAL", f("0"));
    var(&r, &mut g, "STEP", f("2.5"));
    let e = lines(&r, &g, "TOTAL = TOTAL + STEP\nTOTAL = TOTAL - 1");
    assert_eq!(entry_text(&e[0]), "TOTAL = TOTAL + STEP");
    assert_eq!(e[0].var.as_deref(), Some("STEP"));
    assert!(parse_line("TOTAL = TOTAL + SMELTER").is_err(), "a game name is no step");
    assert_eq!(entry_text(&e[1]), "TOTAL = TOTAL - 1");
    put(&r, &mut g, vec![e[0].clone()]).unwrap();
    for _ in 0..4 {
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    // The step's value as it is, not rounded: a positive multiple of 2.5.
    let t = variables::value(&g, "TOTAL");
    let twice = t.mul_int(2);
    assert!(t > f("0") && twice == Fx::from_int(twice.floor_int()) && twice.floor_int() % 5 == 0, "{t}");
}

/// (607) One day of `line` on `n` processors, X from `x` and N from `by`: its outcome and X after.
fn after(line: &str, x: Fx, by: &str, n: u32) -> (Option<O>, Fx) {
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "TOTAL", x);
    var(&r, &mut g, "STEP", f(by));
    own(&mut g, "data_center", 9);
    let e = lines(&r, &g, line);
    put(&r, &mut g, e).unwrap();
    assign(&r, &mut g, 0, n);
    set(&mut g, "energy", "1000");
    r.advance(&mut g, 1);
    (outcomes(&g)[0], variables::value(&g, "TOTAL"))
}

#[test]
fn a_variable_multiplies_and_divides() {
    let ran = |line, x: &str, by, n, to: &str| assert_eq!(after(line, f(x), by, n), (Some(O::Ran), f(to)), "{line}");
    ran("TOTAL = TOTAL * 2.5", "3", "0", 1, "7.5");
    ran("TOTAL = TOTAL / 3", "10", "0", 1, "3.333333");
    // N as it is, not rounded.
    ran("TOTAL = TOTAL * STEP", "10", "1.5", 1, "15");
    ran("TOTAL = TOTAL / STEP", "10", "0.5", 1, "20");
    // Once per processor running.
    ran("TOTAL = TOTAL * 2", "3", "0", 3, "24");
    ran("TOTAL = TOTAL / STEP", "80", "2", 3, "10");
    // Too large: the most a variable holds, either sign.
    for (line, by, to) in [
        ("TOTAL = TOTAL * STEP", "2", Fx::MAX),
        ("TOTAL = TOTAL * STEP", "-2", Fx::MIN),
        ("TOTAL = TOTAL / STEP", "0.5", Fx::MAX),
        ("TOTAL = TOTAL / STEP", "-0.5", Fx::MIN),
    ] {
        assert_eq!(after(line, Fx::MAX, by, 1), (Some(O::Ran), to), "{line}, {by}");
    }
}

#[test]
fn a_division_by_zero_is_red_or_fails() {
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "TOTAL", f("6"));
    var(&r, &mut g, "STEP", f("0"));
    for line in ["TOTAL = TOTAL / 0", "TOTAL = TOTAL/0.0", "load {TOTAL = TOTAL / 0} into B"] {
        let p = parse(&r, &g, line);
        assert_eq!(p.lines[0].status, "red", "{line}");
        assert!(p.lines[0].reason.as_deref().is_some_and(|w| w.contains("divided by 0")), "{:?}", p.lines[0]);
    }
    assert_eq!(parse(&r, &g, "TOTAL = TOTAL / STEP").lines[0].status, "ok");
    assert_eq!(parse(&r, &g, "TOTAL = TOTAL * 0").lines[0].status, "ok");
    let e = lines(&r, &g, "TOTAL = TOTAL / STEP");
    put(&r, &mut g, e).unwrap();
    set(&mut g, "energy", "100");
    r.advance(&mut g, 1);
    assert_eq!((outcomes(&g)[0], variables::value(&g, "TOTAL")), (Some(O::Failed), f("6")));
    let v = r.view(&g);
    let note = v.programs[0].says[0].as_ref().and_then(|s| s.note.as_ref()).expect("a note").text.plain();
    assert_eq!(note, "failed: STEP is 0, and nothing can be divided by 0");
}

#[test]
fn a_count_of_zero_is_done_and_a_reading_with_no_value_leaves_the_variable() {
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "BATCH", f("3"));
    let e = lines(&r, &g, "BATCH x idle\nBATCH = 0\nBATCH x idle\ndream");
    put(&r, &mut g, e).unwrap();
    // Three idles, the `BATCH = 0`, then a count of 0: done at once, the step only.
    let mut done = false;
    for _ in 0..8 {
        r.advance(&mut g, 1);
        done |= outcomes(&g)[2] == Some(O::Done);
    }
    assert!(done, "a count of 0 is done");
    // A value from a reading that reads nothing (no calendar in Act 1) fails and leaves the
    // variable.
    var(&r, &mut g, "YR", f("7"));
    let e = lines(&r, &g, "YR = year");
    put(&r, &mut g, e).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(variables::value(&g, "YR"), f("7"));
}

#[test]
fn a_variable_sets_buy_lands_up_to() {
    // 388: `buy land up to ACRES`, the target from the variable at the step; held: done.
    let r = rules();
    let mut g = all_lines_open(&r);
    let owned = crate::modules::economy::land_owned(&g).floor_int();
    var(&r, &mut g, "ACRES", f(&owned.to_string()));
    let e = lines(&r, &g, "buy land up to ACRES");
    assert_eq!(e[0].var.as_deref(), Some("ACRES"));
    assert_eq!(entry_text(&e[0]), "buy land up to ACRES");
    put(&r, &mut g, e).unwrap();
    set(&mut g, "credits", "1000000");
    set(&mut g, "energy", "100");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(g.run.land_bought, 0);
}

#[test]
fn variables_wait_for_metaprogramming() {
    let r = rules();
    let mut g = logic_open(&r);
    var(&r, &mut g, "MODE", f("1"));
    let e = lines(&r, &g, "MODE = 2\nif MODE = 2\n  idle");
    put(&r, &mut g, e).unwrap();
    let locked = r.view(&g).programs[0].locked.clone();
    let why = Some(crate::modules::programs::META_LOCKED.to_string());
    assert_eq!(locked[..2], [why.clone(), why]);
    r.advance(&mut g, 1);
    assert_eq!(variables::value(&g, "MODE"), f("1"), "a locked line is passed over");
    assert!(!r.view(&g).meta_open);
    // The Fringe Institute only gives Fringe Earth Tech (452).
    crate::modules::projects::mark_completed(&mut g, "fringe_institute");
    assert!(!r.view(&g).meta_open);
    super::support::own_kept(&r, &mut g, super::support::LANGUAGE);
    assert!(r.view(&g).meta_open);
}

#[test]
fn set_values_serialize() {
    let e = Entry::new(Op::Set { var: "X1".into(), value: SetValue::Add(f("1")) });
    let json = serde_json::to_string(&e).unwrap();
    assert_eq!(json, r#"{"op":"set","variable":"X1","value":{"add":"1.000000"}}"#);
    let back: Entry = serde_json::from_str(&json).unwrap();
    assert_eq!(back, e);
    for (value, json) in
        [(SetValue::Mul(f("2")), r#"{"mul":"2.000000"}"#), (SetValue::Div(f("3")), r#"{"div":"3.000000"}"#)]
    {
        assert_eq!(serde_json::to_string(&value).unwrap(), json);
        assert_eq!(serde_json::from_str::<SetValue>(json).unwrap(), value);
    }
    let c = crate::state::Clause::new(Reading::Variable { name: "X1".into() }, Cmp::Eq, f("2"));
    assert!(serde_json::to_string(&c).unwrap().contains(r#""kind":"variable","name":"X1""#));
}

/// (446) An edit elsewhere in the program leaves a repeat whose count is a variable where it
/// was, its runs done; a variable now at or under them moves the pointer on.
#[test]
fn an_edit_keeps_a_variable_counts_repeat_in_progress() {
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "BATCH", f("5"));
    let line = Entry { var: Some("BATCH".into()), ..Entry::command("idle", 1) };
    let two = |n| vec![line.clone(), Entry::command("idle", n)];
    let from = vec![Some(0), Some(1)];
    put(&r, &mut g, two(1)).unwrap();
    r.advance(&mut g, 2);
    let at = |g: &crate::GameState| (g.run.programs[0].entry, g.run.programs[0].step);
    assert_eq!(at(&g), (0, 2));
    let done = g.run.programs[0].repeats.clone();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: two(2), from: from.clone() }).unwrap();
    assert_eq!(at(&g), (0, 2), "still on its third day");
    assert_eq!(g.run.programs[0].repeats, done);
    var(&r, &mut g, "BATCH", f("2"));
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: two(1), from }).unwrap();
    assert_eq!(at(&g), (1, 0));
    // At 0, not run yet: its day is still to come.
    var(&r, &mut g, "BATCH", f("0"));
    put(&r, &mut g, two(1)).unwrap();
    let from = vec![Some(0), Some(1)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: two(2), from }).unwrap();
    assert_eq!(at(&g), (0, 0));
}
