//! (328) Program variables (docs/rules/programs-variables.md): the table, `SET`, a variable
//! where a number goes, the unlock, saved programs and the text form.

use super::support::{own, put};
use super::{f, logic_open, outcomes, rules, set};
use crate::modules::programs::variables::{self, VARIABLES_FLAG};
use crate::program_text::{entry_text, parse, parse_line, to_text_with};
use crate::state::{Cmp, Entry, LineOutcome as O, Op, Reading, SetValue};
use crate::{Action, Fx};

/// A game with program logic, `if` and variables open.
fn open(r: &crate::Rules) -> crate::GameState {
    let mut g = logic_open(r);
    g.career.flags.insert(VARIABLES_FLAG.into());
    g
}

fn var(r: &crate::Rules, g: &mut crate::GameState, name: &str, v: &str) {
    r.apply(g, &Action::SetVariable { name: name.into(), value: f(v) }).unwrap();
}

/// A program's lines from text, the table as it stands.
fn lines(r: &crate::Rules, g: &crate::GameState, text: &str) -> Vec<Entry> {
    let p = parse(r, g, text);
    for l in &p.lines {
        assert!(l.status != "red", "{text}: {:?}", l.reason);
    }
    p.entries
}

#[test]
fn lines_read_and_write_their_variables() {
    for line in [
        "SET RESERVE = 3000",
        "SET MODE = 2",
        "SET STEP = STEP + 1",
        "SET STEP = STEP - 2.5",
        "SET LEFT = credits",
        "SET FILL = energy%",
        "SET COPY = MODE",
        "SET DAYS = run day",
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
        let e = Entry { op, depth: 0, var: v };
        assert_eq!(entry_text(&e), line, "reads back as written");
    }
    // A game name in capitals is the name, not a variable.
    assert_eq!(parse_line("fund AEGIS").unwrap().1, None);
    // ... so one where a number goes says so.
    let e = parse_line("build smelter up to SMELTER").unwrap_err();
    assert!(e.contains("SMELTER is a name in the game"), "{e}");
    assert_eq!(parse_line("BATCH x sell cloud compute").unwrap().1.as_deref(), Some("BATCH"));
    // No general expressions; a variable only where a number goes.
    assert!(parse_line("SET A1 = A1 * 2").is_err());
    assert!(parse_line("SET A1 = B1 + 2").is_err());
    assert!(parse_line("focus MODE").is_err());
    assert!(parse_line("set mode = 2").unwrap_err().contains("(MODE)"), "a name is in capitals");
    // (329) One letter in capitals is no name: no `(X)` suggested.
    let e = parse_line("SET x = 3").unwrap_err();
    assert!(!e.contains("(X)") && e.contains("at least two characters"), "{e}");
    // `set pads` is no `SET` line.
    assert!(matches!(parse_line("set pads helium-3 up to 2").unwrap().0, Op::Act { .. }));
}

#[test]
fn an_unknown_variable_is_red_and_refused() {
    let r = rules();
    let mut g = open(&r);
    let p = parse(&r, &g, "while credits < RESERVE\n  sell cloud compute");
    assert_eq!(p.lines[0].status, "red");
    assert!(p.lines[0].reason.as_deref().is_some_and(|w| w.contains("no variable RESERVE")), "{:?}", p.lines[0]);
    // A header line names it: then it reads.
    let p = parse(&r, &g, "RESERVE = 3000\n\nwhile credits < RESERVE\n  sell cloud compute");
    assert_eq!(p.variables, vec![("RESERVE".to_string(), f("3000"))]);
    assert_eq!(p.lines[0].status, "header");
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    // 329: a new header past a full table is red in the text, not refused at Apply; a name
    // the table holds still stands.
    let mut full = g.clone();
    let most = r.p.programs.variable_max;
    for i in 0..most {
        var(&r, &mut full, &format!("V{i}"), "1");
    }
    let p = parse(&r, &full, "V0 = 2\nRESERVE = 3000\n\nidle");
    assert_eq!(p.lines[0].status, "header");
    assert_eq!(p.lines[1].status, "red");
    assert!(p.lines[1].reason.as_deref().is_some_and(|w| w.contains(&format!("at most {most}"))), "{:?}", p.lines[1]);
    let mut room = g.clone();
    for i in 0..most - 1 {
        var(&r, &mut room, &format!("V{i}"), "1");
    }
    let p = parse(&r, &room, "AA = 1\nBB = 2\n\nidle");
    assert_eq!((p.lines[0].status, p.lines[1].status), ("header", "red"), "the first new name fills the table");
    // set_program refuses a line naming one the table lacks.
    let (op, v) = parse_line("BATCH x idle").unwrap();
    assert!(put(&r, &mut g, vec![Entry { op: op.clone(), depth: 0, var: v.clone() }]).is_err());
    var(&r, &mut g, "BATCH", "3");
    put(&r, &mut g, vec![Entry { op, depth: 0, var: v }]).unwrap();
    // Removing it is refused while a line names it.
    assert!(r.apply(&mut g, &Action::RemoveVariable { name: "BATCH".into() }).is_err());
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    r.apply(&mut g, &Action::RemoveVariable { name: "BATCH".into() }).unwrap();
    assert!(g.career.variables.is_empty() && g.run.variables.is_empty());
    // Names: capitals, at least two characters, never a game name.
    for bad in ["B", "lower", "AEGIS", "9LIVES"] {
        assert!(r.apply(&mut g, &Action::SetVariable { name: bad.into(), value: f("1") }).is_err(), "{bad}");
    }
}

#[test]
fn one_tab_steers_another_through_a_shared_variable() {
    let r = rules();
    let mut g = open(&r);
    own(&mut g, "data_center", 2);
    var(&r, &mut g, "MODE", "0");
    // Program A, the director: after day 2, MODE is 1. Program B reacts.
    let a = lines(&r, &g, "if run day > 2\n  SET MODE = 1\nidle");
    // SEEN isn't in the table yet: its line is red until it is.
    assert!(parse(&r, &g, "SET SEEN = SEEN + 1").lines[0].status == "red");
    var(&r, &mut g, "SEEN", "0");
    let b = lines(&r, &g, "if MODE = 1\n  SET SEEN = SEEN + 1\nidle");
    put(&r, &mut g, a).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: b }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 1, processors: 1 }).unwrap();
    for _ in 0..12 {
        set(&mut g, "credits", "1000");
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    assert_eq!(variables::value(&g, "MODE"), f("1"));
    let seen = variables::value(&g, "SEEN");
    assert!(seen >= f("1"), "B saw the director's MODE: {seen}");
    // The view shows each one's initial and current value.
    let v = r.view(&g);
    let mode = v.variables.iter().find(|x| x.name == "MODE").unwrap();
    assert_eq!((mode.initial, mode.current), (f("0"), f("1")));
    assert!(v.variables_open);
    // A new run starts from the initial values.
    crate::modules::career::new_run(&r, &mut g);
    assert_eq!(variables::value(&g, "MODE"), f("0"));
    assert_eq!(variables::value(&g, "SEEN"), f("0"));
}

#[test]
fn a_variable_stands_after_percent() {
    use crate::modules::programs::{self as prog, BOOTSTRAP_FLAG};
    let r = rules();
    let mut g = open(&r);
    g.career.flags.insert(BOOTSTRAP_FLAG.into());
    var(&r, &mut g, "CYCLE", "3");
    let e = lines(&r, &g, "if run day % CYCLE = 0\n  idle");
    assert_eq!(entry_text(&e[0]), "if run day % CYCLE = 0");
    assert_eq!(e[0].variables(), vec!["CYCLE"]);
    let Op::If { when } = &e[0].op else { panic!("an if") };
    g.run.day = 6;
    assert!(prog::clause_holds(&r, &g, &when.first), "6 % 3 = 0");
    var(&r, &mut g, "CYCLE", "4");
    assert!(!prog::clause_holds(&r, &g, &when.first), "6 % 4 = 2");
    // Below 1 it reads nothing, as `% 0` does: the clause is false.
    var(&r, &mut g, "CYCLE", "0");
    assert!(!prog::clause_holds(&r, &g, &when.first));
}

#[test]
fn capital_words_the_parser_knows_read_as_themselves() {
    // A keyword or verb in capitals beside a variable reads as written.
    let (op, var) = parse_line("IF credits < RESERVE").unwrap();
    assert!(matches!(op, Op::If { .. }) && var.is_none());
    assert_eq!(entry_text(&Entry::at(op, 0)), "if credits < RESERVE");
    assert_eq!(parse_line("pay ATLAS BATCH").unwrap().1.as_deref(), Some("BATCH"));
    // A reading's word is no variable's name: `DAY` is the run day either way.
    let r = rules();
    assert!(variables::name_ok(&r, "DAY").is_err() && variables::name_ok(&r, "ALL").is_err());
    // 446: `fund <project> MAX` reads as the most a day.
    assert!(variables::name_ok(&r, "MAX").is_err());
    let Op::If { when } = parse_line("if DAY > LIMIT").unwrap().0 else { panic!("an if") };
    assert_eq!((when.first.reading, when.first.var.as_deref()), (Reading::RunDay, Some("LIMIT")));
    // Errors name the variable, never its stand-in number.
    let e = parse_line("focus MODE").unwrap_err();
    assert!(e.contains("MODE") && !e.contains("4000000000"), "{e}");
    // A game name on either side of a SET is refused as one.
    for line in ["SET CREDITS = 5", "SET LEFT = CREDITS", "SET LEFT = LEFT + SMELTER"] {
        assert!(parse_line(line).unwrap_err().contains("is a name in the game"), "{line}");
    }
    // A sign outside ASCII is an error, not a panic.
    assert!(parse_line("SET AB = ×2").is_err());
    assert!(parse_line("SET AB = −5").is_err());
}

#[test]
fn a_set_step_may_be_a_variable() {
    let r = rules();
    let mut g = open(&r);
    var(&r, &mut g, "TOTAL", "0");
    var(&r, &mut g, "STEP", "2.5");
    let e = lines(&r, &g, "SET TOTAL = TOTAL + STEP\nSET TOTAL = TOTAL - 1");
    assert_eq!(entry_text(&e[0]), "SET TOTAL = TOTAL + STEP");
    assert_eq!(e[0].var.as_deref(), Some("STEP"));
    assert!(parse_line("SET TOTAL = TOTAL + SMELTER").is_err(), "a game name is no step");
    assert_eq!(entry_text(&e[1]), "SET TOTAL = TOTAL - 1");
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

#[test]
fn a_variable_sets_a_count_up_to_and_amount() {
    let r = rules();
    let mut g = open(&r);
    var(&r, &mut g, "BATCH", "3");
    let e = lines(&r, &g, "BATCH x idle\nSET BATCH = 0\nBATCH x idle\ndream");
    put(&r, &mut g, e).unwrap();
    // Three idles, the SET, then a count of 0: done at once, the step only.
    let mut done = false;
    for _ in 0..8 {
        r.advance(&mut g, 1);
        done |= outcomes(&g)[2] == Some(O::Done);
    }
    assert!(done, "a count of 0 is done");
    // A SET from a reading that reads nothing (no calendar in Act 1) fails and leaves the
    // variable.
    g.career.flags.insert(crate::modules::research::PROGRAM_READINGS_FLAG.into());
    var(&r, &mut g, "YR", "7");
    let e = lines(&r, &g, "SET YR = year");
    put(&r, &mut g, e).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(variables::value(&g, "YR"), f("7"));
}

#[test]
fn a_variable_sets_buy_lands_up_to() {
    // 388: `buy land up to ACRES`, the target from the variable at the step; held: done.
    let r = rules();
    let mut g = open(&r);
    let owned = crate::modules::economy::land_owned(&g).floor_int();
    var(&r, &mut g, "ACRES", &owned.to_string());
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
fn variables_wait_for_the_fringe_institute() {
    let r = rules();
    let mut g = logic_open(&r);
    var(&r, &mut g, "MODE", "1");
    let e = lines(&r, &g, "SET MODE = 2\nif MODE = 2\n  idle");
    put(&r, &mut g, e).unwrap();
    let why = crate::modules::programs::locked(&r, &g, &g.run.programs[0].entries[0].clone());
    assert_eq!(why.as_deref(), Some(variables::VARIABLES_LOCKED));
    r.advance(&mut g, 1);
    assert_eq!(variables::value(&g, "MODE"), f("1"), "a locked SET is passed over");
    assert!(!r.view(&g).variables_open);
    // The Fringe Institute's reward is a career flag, kept for good.
    let fringe = crate::content::content().project("fringe_institute").unwrap();
    assert!(fringe.rewards.iter().any(|x| matches!(
        x,
        crate::content::ProjectReward::CareerFlag { flag, .. } if flag == VARIABLES_FLAG
    )));
    // Cheats on own every programming unlock: variables too.
    super::support::cheat(&r, &mut g, crate::Cheat::ProgrammingUnlocks);
    assert!(variables::open(&g) && crate::cheat::programming_owned(&g));
}

#[test]
fn saved_programs_carry_their_variables() {
    let r = rules();
    let mut g = open(&r);
    var(&r, &mut g, "RESERVE", "3000");
    var(&r, &mut g, "OTHER", "5");
    let e = lines(&r, &g, "while credits < RESERVE\n  sell cloud compute");
    put(&r, &mut g, e).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Saver".into() }).unwrap();
    let saved = &g.career.library[0];
    assert_eq!(saved.variables.len(), 1, "only the variables its lines name");
    // Text export carries the header lines.
    let text = to_text_with(&g.run.programs[0].entries, &g.career.variables);
    assert_eq!(text, "RESERVE = 3000\n\nwhile credits < RESERVE\n  sell cloud compute\n");
    // Loading adds the ones the table lacks, never overwriting one it has.
    put(&r, &mut g, vec![]).unwrap();
    r.apply(&mut g, &Action::RemoveVariable { name: "RESERVE".into() }).unwrap();
    var(&r, &mut g, "OTHER", "6");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.career.variables.get("RESERVE"), Some(&f("3000")));
    var(&r, &mut g, "RESERVE", "10");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.career.variables.get("RESERVE"), Some(&f("10")));
    // A save round-trips the table; an old save without one loads with none.
    let json = serde_json::to_string(&g).unwrap();
    let back: crate::GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back.career.variables, g.career.variables);
    let entry: Entry = serde_json::from_str(r#"{"op":"command","command":"idle","count":1}"#).unwrap();
    assert_eq!(entry.var, None);
}

#[test]
fn set_values_serialize() {
    let e = Entry::new(Op::Set { var: "X1".into(), value: SetValue::Add(f("1")) });
    let json = serde_json::to_string(&e).unwrap();
    assert_eq!(json, r#"{"op":"set","variable":"X1","value":{"add":"1.000000"}}"#);
    let back: Entry = serde_json::from_str(&json).unwrap();
    assert_eq!(back, e);
    let c = crate::state::Clause::new(Reading::Variable { name: "X1".into() }, Cmp::Eq, f("2"));
    assert!(serde_json::to_string(&c).unwrap().contains(r#""kind":"variable","name":"X1""#));
}

/// (446) An edit elsewhere in the program leaves a repeat whose count is a variable where it
/// was, its runs done; a variable now at or under them moves the pointer on.
#[test]
fn an_edit_keeps_a_variable_counts_repeat_in_progress() {
    let r = rules();
    let mut g = open(&r);
    var(&r, &mut g, "BATCH", "5");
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
    var(&r, &mut g, "BATCH", "2");
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: two(1), from }).unwrap();
    assert_eq!(at(&g), (1, 0));
    // At 0, not run yet: its day is still to come.
    var(&r, &mut g, "BATCH", "0");
    put(&r, &mut g, two(1)).unwrap();
    let from = vec![Some(0), Some(1)];
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: two(2), from }).unwrap();
    assert_eq!(at(&g), (0, 0));
}
