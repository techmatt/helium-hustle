//! (524) `var` lines (docs/rules/programs-variables.md): what they declare, which programs count,
//! when a variable starts, and the Variables panel's edits of them.

use super::support::{assign, lines, own, put_ok, red, reds, write, Rand};
use super::{all_lines_open, f, outcomes, rules, set};
use crate::modules::career::new_run;
use crate::modules::programs::variables::{self, value};
use crate::program_text::{complete, drafted, instructions, parse, parse_draft, to_text, var_text};
use crate::rules::Rules;
use crate::state::{Entry, GameState, Loadout, Op, ProgramAt, VarLife, VarType, VarValue};
use crate::Action;

fn named(kind: VarType, id: &str) -> VarValue {
    VarValue::named(kind, id).unwrap()
}

/// The lines of `text` as a saved program holds them, whatever they name.
fn stored(r: &Rules, text: &str) -> Vec<Entry> {
    parse(r, &all_lines_open(r), text).entries
}

/// A game with these saved programs.
fn library(r: &Rules, saved: &[(&str, &str)]) -> GameState {
    let mut g = all_lines_open(r);
    for (name, text) in saved {
        g.career.library.push(Loadout::new(*name, stored(r, text)));
    }
    g
}

fn load(r: &Rules, g: &mut GameState, loadout: u32, program: u32) {
    r.apply(g, &Action::LoadLoadout { loadout, program }).unwrap();
}

fn add(program: u32, name: &str, value: impl Into<VarValue>) -> Action {
    Action::AddVariable { program, name: name.into(), value: value.into(), life: VarLife::Run }
}

fn start(name: &str, value: impl Into<VarValue>) -> Action {
    Action::SetVariable { name: name.into(), value: value.into() }
}

fn text(g: &GameState, program: usize) -> String {
    to_text(&g.run.programs[program].entries)
}

#[test]
fn the_type_comes_from_the_value() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let all =
        "# mine\nvar AXIS = rationalist\n\nvar RESERVE = 3000\n# more\nvar GOOD = titanium\nvar SHIP = cutter\nidle\n";
    write(&r, &mut g, all);
    assert_eq!(text(&g, 0), all, "reads back as written");
    let kind = |n: &str| variables::kind(&g, n).unwrap();
    assert_eq!(
        ["AXIS", "RESERVE", "GOOD", "SHIP"].map(kind),
        [VarType::Ideology, VarType::Number, VarType::Resource, VarType::Project]
    );
    assert_eq!(value(&g, "RESERVE"), f("3000"));
    // Typed loosely, it is written as the game writes it.
    write(&r, &mut g, "VAR GOOD=Helium-3\nvar LOW = -2.5");
    assert_eq!(text(&g, 0), "var GOOD = helium-3\nvar LOW = -2.5\n");
    // A variable may be named VAR.
    write(&r, &mut g, "var VAR = 2\nVAR = 3\nVAR x idle");
    assert_eq!(reds(&r, &g, 0), []);
}

#[test]
fn a_var_line_that_does_not_read_says_why() {
    let r = rules();
    let g = all_lines_open(&r);
    for (line, says) in [
        ("var", "which variable?"),
        ("var reserve = 3", "in capitals (RESERVE)"),
        ("var CREDITS = 3", "is a name in the game"),
        ("var RESERVE", "var RESERVE = what?"),
        ("var RESERVE 3000", "var RESERVE = what?"),
        ("var RESERVE =", "var RESERVE = what?"),
        ("var RESERVE = [1, 2]", "a list takes no var: RESERVE = [a, b, c]"),
        ("var RESERVE = OTHER", "a start value is written out"),
        ("var RESERVE = free land", "a start value is written out"),
        ("var RESERVE = 3 + 4", "a start value is written out"),
        ("var GOOD = land", "a variable can't hold Land"),
        ("var A23456789012345678901234567890 = 1", "at most"),
        ("load {var RESERVE = 3} into B", "no var lines in braces"),
    ] {
        let why = red(&r, &g, line).unwrap_or_else(|| panic!("{line} reads"));
        assert!(why.contains(says), "{line}: {why}");
    }
}

#[test]
fn a_var_line_below_another_instruction_is_red() {
    let r = rules();
    let mut g = all_lines_open(&r);
    for above in ["idle", "nothing reads this", "NUMS = [1]"] {
        let p = parse(&r, &g, &format!("var ONE = 1\n{above}\n# a note\nvar TWO = 2\nTWO = 3"));
        let why = p.lines[3].reason.as_deref().unwrap_or("");
        assert!(p.lines[3].status == "red" && why.contains("move it up"), "{above}: {:?}", p.lines);
        assert_eq!(p.lines[4].status, "red", "{above}: it declares nothing there");
        put_ok(&r, &mut g, p.entries);
        assert_eq!(g.run.declared.keys().collect::<Vec<_>>(), ["ONE"], "{above}");
    }
    // Moved below one in Blocks: red there too, and back once moved up.
    write(&r, &mut g, "var ONE = 1\nidle");
    let turned: Vec<Entry> = g.run.programs[0].entries.iter().rev().cloned().collect();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: turned, from: vec![Some(1), Some(0)] }).unwrap();
    assert!(reds(&r, &g, 0)[0].1.contains("move it up") && g.run.declared.is_empty());
    let back: Vec<Entry> = g.run.programs[0].entries.iter().rev().cloned().collect();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: back, from: vec![Some(1), Some(0)] }).unwrap();
    assert!(reds(&r, &g, 0).is_empty() && g.run.declared.contains_key("ONE"));
    // Twice in one program: the later line.
    let p = parse(&r, &g, "var ONE = 1\nvar ONE = 2");
    assert_eq!(p.lines[1].reason.as_deref(), Some("this program already declares ONE, on line 1"));
}

/// A `load` that ends the clash keeping its own program's `var` line red leaves the pointer past that
/// line, and no day is lost.
#[test]
fn a_load_that_makes_its_programs_var_line_read_loses_no_day() {
    let r = rules();
    let clash = |second: &str| {
        let mut g = library(&r, &[("Other", "idle"), ("First", "var AXIS = 5\nidle")]);
        load(&r, &mut g, 1, 0);
        r.apply(&mut g, &Action::SetProgram { program: 1, entries: stored(&r, second) }).unwrap();
        assert_eq!(reds(&r, &g, 1).len(), 1, "the first program's type stands");
        assign(&r, &mut g, 0, 0);
        assign(&r, &mut g, 1, 1);
        g
    };
    let mut g = clash("var AXIS = titanium\nload \"Other\" into A\nidle");
    let mut at = Vec::new();
    for _ in 0..3 {
        r.advance(&mut g, 1);
        at.push(g.run.programs[1].entry);
    }
    assert!(reds(&r, &g, 1).is_empty());
    assert_eq!(at, [2, 1, 2]);
    // The load its program's last line: round to the top, not to the `var` line.
    let mut g = clash("var AXIS = titanium\nload \"Other\" into A");
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[1].entry, 1);
}

/// A program of `var` lines and one command runs that command every day, and any program runs as it
/// does without them.
#[test]
fn var_lines_take_no_step_and_no_day() {
    let r = rules();
    let mut g = all_lines_open(&r);
    write(&r, &mut g, "var ONE = 1\n# note\nvar TWO = 2\nidle");
    for day in 0..5 {
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g), [None, None, None, Some(crate::state::LineOutcome::Ran)], "day {day}");
        assert_eq!(g.run.programs[0].entry, 3);
    }
    let body = "3x idle\nuntil done:\n  build solar panel up to 2\n  idle\nwhile run day % 3 > 0:\n  if run day % 2 = 0:\n    \
                continue\n  sell cloud compute\n2x sell cloud compute\nload \"Self\" into this\n";
    let play = |vars: &str| {
        let mut g = library(&r, &[("Self", &format!("{vars}{body}"))]);
        own(&mut g, "data_center", 4);
        assign(&r, &mut g, 0, 0);
        load(&r, &mut g, 0, 0);
        assign(&r, &mut g, 0, 3);
        let n = g.run.programs[0].top();
        let mut days = Vec::new();
        for day in 0..60 {
            set(&mut g, "credits", "500");
            set(&mut g, "energy", "100");
            if day == 25 {
                r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
            }
            r.advance(&mut g, 1);
            let p = &g.run.programs[0];
            assert!(p.entry as usize >= n, "the pointer stands on a var line");
            days.push((p.entry as usize - n, p.step, outcomes(&g)[n..].to_vec(), g.run.resources.clone()));
        }
        days
    };
    let (with, without) = (play("var ONE = 1\nvar TWO = 2\n"), play(""));
    for (day, (a, b)) in with.iter().zip(&without).enumerate() {
        assert_eq!(a, b, "day {day}");
    }
    // Nothing but `var` lines: nothing to run.
    write(&r, &mut g, "var ONE = 1");
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g), [None]);
}

#[test]
fn the_programs_that_loads_reach_declare_and_no_others() {
    let r = rules();
    let mut g = library(
        &r,
        &[
            ("PhaseB", "var STAGE = 5\nload \"PhaseC\" into C\nidle"),
            ("PhaseC", "var STAGE = 7\nvar DEEP = titanium\nload \"PhaseB\" into B\nidle"),
            ("Alone", "var LONELY = 1\nidle"),
            ("Braced", "var INNER = 1"),
        ],
    );
    // Through an `if` that can't read until PhaseC is found, and through braces; a loop of loads ends.
    write(&r, &mut g, "if DEEP = titanium:\n  load \"PhaseB\" into B\nload {load \"Braced\" into D} into E\nidle");
    let names: Vec<_> = g.run.declared.keys().cloned().collect();
    assert_eq!(names, ["DEEP", "INNER", "STAGE"]);
    assert_eq!(
        (g.run.declared["STAGE"].start.clone(), g.run.declared["STAGE"].by),
        (f("5").into(), ProgramAt::Library(0))
    );
    // The first in load order counts: PhaseC once it stands in a tab above.
    write(&r, &mut g, "load \"PhaseC\" into C\nload \"PhaseB\" into B");
    assert_eq!(g.run.declared["STAGE"].by, ProgramAt::Library(1));
    // Gone from every tab, gone from the list; the run keeps its value for its return.
    write(&r, &mut g, "idle");
    assert!(g.run.declared.is_empty() && r.view(&g).variables.iter().all(|x| !*x.listed));
    // A rename changes what a line names.
    write(&r, &mut g, "load \"Solo\" into B");
    assert!(g.run.declared.is_empty());
    r.apply(&mut g, &Action::RenameLoadout { loadout: 2, name: "Solo".into() }).unwrap();
    assert!(g.run.declared.contains_key("LONELY"));
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 2 }).unwrap();
    assert!(g.run.declared.is_empty());
}

/// Matt's case: the panel's edit is the line's, unsaved until saved, and then what every run and
/// game starts with.
#[test]
fn the_panels_start_is_the_programs_line() {
    let r = rules();
    let mut g = library(&r, &[("BaseStartup", "var AXIS = nationalist\nfund AXIS\nidle")]);
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    load(&r, &mut g, 0, 0);
    let rationalist = named(VarType::Ideology, "rationalist");
    let holds = |g: &GameState| variables::id(g, "AXIS").map(str::to_string);
    assert_eq!(holds(&g).as_deref(), Some("nationalist"));
    g.run.hand = None;
    r.apply(&mut g, &start("AXIS", rationalist.clone())).unwrap();
    assert!(text(&g, 0).starts_with("var AXIS = rationalist\n") && g.run.programs[0].unsaved());
    assert_eq!(holds(&g).as_deref(), Some("rationalist"), "now, too");
    assert!(to_text(&g.career.library[0].entries).contains("nationalist"), "until it is saved");
    assert_eq!(g.run.programs[0].entry, 1, "the pointer stays on its line");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: Some(0), name: "BaseStartup".into() }).unwrap();
    assert!(!g.run.programs[0].unsaved());
    new_run(&r, &mut g);
    assert_eq!(holds(&g).as_deref(), Some("rationalist"));
    // Another game with this library.
    let mut other = all_lines_open(&r);
    r.apply(&mut other, &Action::ImportLibrary { library: g.career.library.clone() }).unwrap();
    load(&r, &mut other, 0, 0);
    assert_eq!(holds(&other).as_deref(), Some("rationalist"));
}

#[test]
fn a_start_set_for_a_program_only_in_the_library_is_there_at_once() {
    let r = rules();
    let mut g = library(
        &r,
        &[
            ("BaseStartup", "STAGE = 9\nload \"PhaseB\" into B\nidle"),
            ("PhaseB", "var STAGE = 5\nSTAGE = STAGE + 1\nidle"),
        ],
    );
    load(&r, &mut g, 0, 0);
    let v = r.view(&g);
    let stage = &v.variables[0];
    assert_eq!((stage.name.as_str(), &stage.start), ("STAGE", &Some(f("5").into())));
    assert_eq!(stage.programs.declares.as_deref(), Some("PhaseB"));
    assert_eq!(stage.programs.uses, ["Program A (BaseStartup)", "PhaseB"]);
    r.apply(&mut g, &start("STAGE", f("6"))).unwrap();
    assert_eq!(to_text(&g.career.library[1].entries), "var STAGE = 6\nSTAGE = STAGE + 1\nidle\n");
    assert!(!g.run.programs[0].unsaved());
    assert_eq!(value(&g, "STAGE"), f("6"));
    // BaseStartup sets it, then loads PhaseB: the load resets nothing.
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[1].source, Some(1));
    assert_eq!(value(&g, "STAGE"), f("9"));
    load(&r, &mut g, 1, 1);
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![] }).unwrap();
    assert_eq!(value(&g, "STAGE"), f("9"));
}

#[test]
fn a_variable_starts_once_a_run() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let with = lines(&r, &g, "var STEP = 2\nSTEP = 7\nidle");
    put_ok(&r, &mut g, with.clone());
    r.advance(&mut g, 1);
    assert_eq!(value(&g, "STEP"), f("7"));
    // Away and back: as it was. Back with another type: its start.
    write(&r, &mut g, "idle");
    put_ok(&r, &mut g, with);
    assert_eq!(value(&g, "STEP"), f("7"));
    write(&r, &mut g, "idle");
    write(&r, &mut g, "var STEP = titanium");
    assert_eq!(variables::id(&g, "STEP"), Some("titanium"));
    // A changed `var` line sets the current value too; the rest of the program's edits don't.
    write(&r, &mut g, "idle");
    write(&r, &mut g, "var STEP = 2\nidle");
    r.apply(&mut g, &add(0, "OTHER", f("1"))).unwrap();
    g.run.variables.insert("STEP".into(), f("5").into());
    write(&r, &mut g, "var STEP = 2\nvar OTHER = 4\nidle\nidle");
    assert_eq!((value(&g, "STEP"), value(&g, "OTHER")), (f("5"), f("4")));
    // Half typed on the way: a change all the same.
    let half = parse(&r, &g, "var STEP =\nvar OTHER = 4\nidle").entries;
    put_ok(&r, &mut g, half);
    write(&r, &mut g, "var STEP = 3\nvar OTHER = 4\nidle");
    assert_eq!(value(&g, "STEP"), f("3"));
    // A new run starts over.
    g.run.variables.insert("STEP".into(), f("5").into());
    new_run(&r, &mut g);
    assert!(g.run.declared.is_empty() == g.run.variables.is_empty());
    write(&r, &mut g, "var STEP = 3\nidle");
    assert_eq!(value(&g, "STEP"), f("3"));
}

#[test]
fn a_tab_with_unsaved_lines_stands_for_its_saved_program() {
    let r = rules();
    let mut g = library(&r, &[("PhaseB", "var STAGE = 5\nidle")]);
    write(&r, &mut g, "load \"PhaseB\" into B\nidle");
    load(&r, &mut g, 0, 1);
    assert_eq!(g.run.declared["STAGE"].by, ProgramAt::Tab(1));
    r.apply(&mut g, &start("STAGE", f("8"))).unwrap();
    assert_eq!(g.run.declared["STAGE"].start, f("8").into());
    assert!(g.run.programs[1].unsaved() && to_text(&g.career.library[0].entries).starts_with("var STAGE = 5"));
    // Loaded over it, the saved line counts again; the value stays the run's.
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!((g.run.declared["STAGE"].start.clone(), value(&g, "STAGE")), (f("5").into(), f("8")));
}

#[test]
fn the_panel_adds_removes_and_retypes() {
    let r = rules();
    let mut g = library(&r, &[("PhaseC", "var STAGE = 5\nidle")]);
    write(&r, &mut g, "# top\nSTAGE = 2\nload \"PhaseC\" into C");
    r.advance(&mut g, 1);
    let at = g.run.programs[0].entry;
    r.apply(&mut g, &add(0, "FIRST", f("1"))).unwrap();
    r.apply(&mut g, &add(0, "GOOD", named(VarType::Resource, "he3"))).unwrap();
    assert_eq!(text(&g, 0), "var FIRST = 1\nvar GOOD = helium-3\n# top\nSTAGE = 2\nload \"PhaseC\" into C\n");
    assert_eq!(g.run.programs[0].entry, at + 2, "the pointer keeps its line");
    // Taken, and by whom.
    let why = r.apply(&mut g, &add(1, "FIRST", f("1"))).unwrap_err();
    assert_eq!(why, "there is a variable FIRST already: Program A declares it");
    assert!(r.apply(&mut g, &start("NEW", f("1"))).is_err());
    // Used in the tab: neither goes. Declared twice: the type stays, the first line may go.
    let retype = |name: &str, kind| Action::SetVariableType { name: name.into(), kind };
    let remove = |name: &str| Action::RemoveVariable { name: name.into() };
    assert_eq!(r.apply(&mut g, &remove("STAGE")).unwrap_err(), "STAGE is used by Program A, line 4");
    assert_eq!(r.apply(&mut g, &retype("STAGE", VarType::Project)).unwrap_err(), "STAGE is used by Program A, line 4");
    write(&r, &mut g, "var STAGE = 1\nload \"PhaseC\" into C");
    let v = r.view(&g);
    let others = &v.variables.iter().find(|x| x.name == "STAGE").unwrap().programs.others;
    assert_eq!((others[0].program.as_str(), others[0].value.as_str()), ("PhaseC", "5"));
    let why = r.apply(&mut g, &retype("STAGE", VarType::Project)).unwrap_err();
    assert_eq!(why, "STAGE is declared too, by PhaseC, line 1");
    r.apply(&mut g, &remove("STAGE")).unwrap();
    assert_eq!((text(&g, 0).as_str(), g.run.declared["STAGE"].by), ("load \"PhaseC\" into C\n", ProgramAt::Library(0)));
    assert_eq!(value(&g, "STAGE"), f("2"), "no edit set it, so the run's value stays");
    r.apply(&mut g, &retype("STAGE", VarType::Resource)).unwrap();
    assert_eq!(variables::kind(&g, "STAGE"), Some(VarType::Resource));
    assert!(to_text(&g.career.library[0].entries).starts_with("var STAGE = "));
    r.apply(&mut g, &remove("STAGE")).unwrap();
    assert_eq!(to_text(&g.career.library[0].entries), "idle\n");
}

/// The panel's edits and a typed one are program edits; a program's own `load` isn't.
#[test]
fn editing_a_var_line_is_a_program_edit() {
    let r = rules();
    let base = {
        let mut g = library(&r, &[("L", "var STAGE = 5\nidle")]);
        write(&r, &mut g, "var ONE = 1\nload \"L\" into B\nidle");
        r.advance(&mut g, 2);
        g.run.hand = None;
        g
    };
    let kind = VarType::Ideology;
    for act in [
        start("ONE", f("2")),
        start("STAGE", f("2")),
        add(0, "NEW", f("2")),
        Action::SetVariableType { name: "ONE".into(), kind },
        Action::SetVariableLife { name: "ONE".into(), life: VarLife::Forever },
        Action::RemoveVariable { name: "ONE".into() },
    ] {
        let mut g = base.clone();
        r.apply(&mut g, &act).unwrap();
        assert!(g.run.hand.is_some(), "{act:?}");
    }
}

/// A saved program with no `var` line: its lines red, saying what to add.
#[test]
fn a_saved_program_loads_with_its_undeclared_variable_lines_red() {
    let r = rules();
    let g = all_lines_open(&r);
    let mut json = serde_json::to_value(&g).unwrap();
    json["career"]["library"] = serde_json::json!([{
        "name": "Saved",
        "entries": [
            {"op": "set", "variable": "STAGE", "value": {"number": "2.000000"}},
            {"op": "command", "command": "idle", "count": 1}
        ]
    }]);
    let mut g: GameState = serde_json::from_value(json).unwrap();
    load(&r, &mut g, 0, 0);
    assert_eq!(reds(&r, &g, 0), [(0, "no variable STAGE: add var STAGE = <value> at the top of this program".into())]);
    let mut fixed = vec![Entry::new(Op::Var { name: "STAGE".into(), value: f("5").into(), life: VarLife::Run })];
    fixed.extend(g.run.programs[0].entries.clone());
    put_ok(&r, &mut g, fixed);
    assert_eq!(reds(&r, &g, 0), []);
}

#[test]
fn var_lines_wait_for_metaprogramming() {
    let r = rules();
    let mut g = all_lines_open(&r);
    g.career.flags.remove(crate::modules::programs::META_FLAG);
    let p = parse(&r, &g, "var STEP = 2\nSTEP = 3\nidle");
    assert_eq!((p.lines[0].status, p.lines[0].reason.as_deref()), ("amber", Some("requires Metaprogramming")));
    put_ok(&r, &mut g, p.entries);
    r.advance(&mut g, 1);
    assert_eq!(value(&g, "STEP"), f("2"), "the line that sets it is skipped");
    let why = red(&r, &all_lines_open(&r), "NEW = 1");
    assert!(why.unwrap().contains("add var NEW"));
}

/// Whatever the player or the programs do, the list says what the programs' lines do, every line
/// reads as it would read afresh, and the pointer stands on no `var` line.
#[test]
fn the_list_always_matches_the_programs() {
    let r = rules();
    let mut base = library(
        &r,
        &[
            ("P0", "var ONE = 1\nvar GOOD = titanium\nload \"P1\" into B\nONE = ONE + 1\npromote GOOD\nidle"),
            ("P1", "var TWO = 2\nload \"P2\" into C\nif ONE > 2:\n  TWO = ONE\nidle\nload \"P0\" into D"),
            ("P2", "var ONE = titanium\nvar THREE = 3\nTHREE = ONE\nload {TWO = THREE; load \"P1\" into B} into E"),
        ],
    );
    own(&mut base, "data_center", 5);
    let texts = [
        "",
        "idle",
        "var ONE = 4\nONE x idle\nload \"P2\" into C",
        "# a note\nvar THREE = humanist\nfund THREE\nvar TWO = 1",
        "load \"P1\" into this\nTWO = THREE",
        "if GOOD = titanium:\n  load \"P0\" into A\nelse:\n  TWO = 9\nidle",
        "TWO = [1, 2]\nONE = TWO[1]",
        "var ONE =\nvar TWO = 6\nidle",
        "forever var ONE = 4\ntimeline var NEW = 2\nNEW = NEW + ONE",
    ];
    for seed in 1..=12 {
        let mut rng = Rand(seed);
        let mut g = base.clone();
        for step in 0..60 {
            let tab = rng.below(5) as u32;
            let slot = rng.below(g.career.library.len().max(1) as u64) as u32;
            let name = ["ONE", "TWO", "THREE", "GOOD", "NEW"][rng.below(5) as usize].to_string();
            let any = [f("8").into(), named(VarType::Resource, "he3"), named(VarType::Ideology, "humanist")]
                [rng.below(3) as usize]
                .clone();
            let entries = parse_draft(&r, &g, texts[rng.below(9) as usize], tab).entries;
            let life = VarLife::ALL[rng.below(3) as usize];
            let act = match rng.below(14) {
                0 | 1 => Action::SetProgram { program: tab, entries },
                2 => {
                    let from = (0..entries.len()).map(|_| None).collect();
                    Action::EditProgram { program: tab, entries, from }
                }
                3 | 4 => Action::LoadLoadout { loadout: slot, program: tab },
                5 => Action::SaveLoadout { program: tab, slot: Some(slot), name: format!("P{slot}") },
                6 => Action::AddVariable { program: tab, name, value: any, life },
                12 => Action::SetVariableLife { name, life },
                7 => start(&name, any),
                8 => Action::SetVariableType { name, kind: any.kind() },
                9 => Action::RemoveVariable { name },
                10 => Action::SetProcessors { program: tab, processors: rng.below(2) as u32 },
                11 => Action::RestartProgram { program: tab },
                _ => Action::UndoClear { program: tab, at: None },
            };
            let _ = r.apply(&mut g, &act);
            if rng.below(3) == 0 {
                set(&mut g, "energy", "100");
                r.advance(&mut g, 1 + rng.below(3));
            }
            if rng.below(20) == 0 {
                variables::end(&mut g.run, if rng.below(2) == 0 { VarLife::Run } else { VarLife::Timeline });
                new_run(&r, &mut g);
                // 549: the kept tabs declare theirs again, from the start value.
                for (n, _) in g.run.kept.iter().filter(|(_, k)| k.life == VarLife::Run) {
                    assert_eq!(g.run.variables[n], g.run.declared[n].start, "{n}");
                }
            }
            let at = format!("seed {seed}, step {step}, {act:?}");
            assert_eq!(g.run.declared, variables::walk(&r, &g, &[]).declared, "{at}");
            for (i, p) in g.run.programs.iter().enumerate() {
                assert_eq!(*variables::fitted(&r, &g, &p.entries), p.entries, "{at}: tab {i}");
                assert!(p.entries.is_empty() || p.entry as usize >= p.top().min(p.entries.len() - 1), "{at}: tab {i}");
            }
            for (n, d) in &g.run.declared {
                assert_eq!(g.run.variables[n].kind(), d.start.kind(), "{at}: {n}");
                assert_eq!(g.run.kept[n].life, d.life, "{at}: {n}");
            }
            assert!(g.run.kept.keys().eq(g.run.variables.keys()), "{at}");
        }
        let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(back, g);
    }
}

/// (524) Which lines are `var` lines: `var_line_words.json`, which `web/scripts/unit/programEdits.mjs`
/// holds the page's own copy of the rule (`programEdit.ts` `isVarLine`) to as well.
#[test]
fn the_var_lines_are_the_ones_the_page_takes() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("var_line_words.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let line = row["line"].as_str().unwrap();
        assert_eq!(var_text(line).is_some(), row["var"].as_bool().unwrap(), "{line:?}");
    }
}

/// A draft is read as if it stood in its tab: its own `var` lines count, and (527) what the tab's old ones
/// left lasts.
#[test]
fn a_draft_stands_in_its_tab() {
    let r = rules();
    let mut g = all_lines_open(&r);
    write(&r, &mut g, "var OLD = 1\nOLD = 2");
    let status =
        |text: &str, program| parse_draft(&r, &g, text, program).lines.iter().map(|l| l.status).collect::<Vec<_>>();
    assert_eq!(status("var NEW = 1\nNEW = 2\nOLD = 3", 0), ["ok", "ok", "ok"]);
    assert_eq!(status("OLD = 3\nNEW = 2", 1), ["ok", "red"]);
    assert_eq!(status("var NEW = 1\nNEW = 2\nOLD = 3", 1), ["ok", "ok", "ok"]);
    let tab = |text: &str| {
        let line = text.split('\n').count() - 1;
        let d = drafted(&r, &g, text, 0);
        complete(&r, &d, text, line).map(|c| c.show)
    };
    assert_eq!(tab("var NEW = titanium\npromote NE").as_deref(), Some("W"));
    assert_eq!(tab("var NEW = tita").as_deref(), Some("nium"));
    assert_eq!(tab("var NEW = ratio").as_deref(), Some("nalist"));
    assert_eq!(tab("va").as_deref(), Some("r"));
    assert_eq!(tab("idle\nva"), None, "it reads only at the top");
    assert_eq!(tab("OL").as_deref(), Some("D"), "it lasts, so it completes");
    let item = |text: &str| {
        let groups = instructions(&r, &drafted(&r, &g, text, 0), text, 0);
        let all: Vec<_> = groups.iter().flat_map(|x| x.all().cloned()).collect();
        all.into_iter().find(|i| i.label == "var <NAME> = <value>").unwrap()
    };
    assert_eq!((item("").text.as_str(), item("").card.as_deref()), ("var VARIABLE = 0", Some("help:var_act1")));
    assert_eq!(item("var VARIABLE = 1").text, "var VARIABLE_2 = 0");
}

/// 619: a note under a line that doesn't read keeps its indent, as the red lines do, through a save and
/// a load; with the variable declared the whole block reads.
#[test]
fn a_note_keeps_its_indent_until_its_block_reads() {
    let r = rules();
    let mut g = super::support::everything_open(&r, &[]);
    let body = "if LIMIT > 3:\n  # why\n  if credits > 5:\n    # deeper\n    #\n    idle\n  idle\n";
    let statuses = |g: &GameState, text: &str| -> Vec<&'static str> {
        parse_draft(&r, g, text, 0).lines.iter().map(|l| l.status).filter(|s| *s != "blank").collect()
    };
    let read = parse_draft(&r, &g, body, 0).entries;
    assert_eq!(to_text(&read), body);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: read.clone() }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Kept".into() }).unwrap();
    let mut g: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { program: 1, loadout: 0 }).unwrap();
    for p in &g.run.programs[..2] {
        assert_eq!(to_text(&p.entries), body);
    }
    let whole = format!("var LIMIT = 2\n{body}");
    assert_eq!(statuses(&g, &whole), ["ok", "ok", "note", "ok", "note", "note", "ok", "ok"]);
    // Declared by another program: the tabs' lines are read again where they stand.
    super::support::write(&r, &mut g, "var LIMIT = 2");
    let e = &g.run.programs[1].entries;
    assert!(e.iter().all(|e| !matches!(e.op, Op::Unparsed { .. })), "{e:?}");
    assert_eq!(e.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 1, 1, 2, 2, 2, 1]);
    assert!(matches!(&e[1].op, Op::Note { text } if text == "why"));
    assert_eq!(to_text(e), body);
    // And gone again: back to what it was.
    super::support::write(&r, &mut g, "idle");
    assert_eq!(to_text(&g.run.programs[1].entries), body);
    // A note at the most a line holds is not cut for its indent.
    let long = format!("if LIMIT > 3:\n  # {}\n", "x".repeat(r.p.programs.line_text_max));
    let read = parse_draft(&r, &g, &long, 0).entries;
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: read }).unwrap();
    assert_eq!(to_text(&g.run.programs[0].entries), long);
}
