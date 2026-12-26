//! (503) Variables in a `load {...}` line's braces (docs/rules/programs-variables.md): the loaded
//! line keeps the name and reads it as it runs, and the `load` line counts as naming it.

use super::blank_lines::game;
use super::support::{lines, put, write};
use super::{f, outcomes, rules};
use crate::modules::programs::variables;
use crate::program_text::{entry_text, parse};
use crate::rules::Rules;
use crate::state::{Entry, GameState, LineOutcome as O, Op, VarType, VarValue};
use crate::Action;

const FOUR: [&str; 4] = [
    "load {fund AXIS up to rank 5} into B",
    "load {build solar panel up to PANELS} into B",
    "load {BATCH x idle} into B",
    "load {MODE = 2} into this",
];

fn set(r: &Rules, g: &mut GameState, name: &str, value: VarValue) {
    r.apply(g, &Action::SetVariable { name: name.into(), value }).unwrap();
}

fn with_table(r: &Rules) -> GameState {
    let mut g = game(r);
    super::open_meta(&mut g);
    set(r, &mut g, "AXIS", VarValue::named(VarType::Ideology, "humanist").unwrap());
    for (name, n) in [("PANELS", "3"), ("BATCH", "2"), ("MODE", "1")] {
        set(r, &mut g, name, f(n).into());
    }
    g
}

fn red(r: &Rules, g: &GameState, text: &str) -> Option<String> {
    let l = parse(r, g, text).lines.remove(0);
    (l.status == "red").then(|| l.reason.unwrap_or_default())
}

/// The four lines read, write back as written, and load what the same line typed there is.
#[test]
fn each_line_loads_as_typed_in_the_tab() {
    let r = rules();
    for line in FOUR {
        let mut g = with_table(&r);
        write(&r, &mut g, line);
        // Saved, so the load into its own tab isn't held back.
        r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Loader".into() }).unwrap();
        assert_eq!(entry_text(&g.run.programs[0].entries[0]), line);
        assert!(crate::modules::programs::locked(&r, &g, &g.run.programs[0].entries[0]).is_none(), "{line}");
        r.advance(&mut g, 1);
        let inner = &line[line.find('{').unwrap() + 1..line.find('}').unwrap()];
        let tab = if line.ends_with("this") { 0 } else { 1 };
        assert_eq!(g.run.programs[tab].entries, lines(&r, &g, inner), "{line}: the names stay");
        assert!(g.run.programs[tab].inline);
        if tab == 1 {
            assert_eq!(outcomes(&g)[0], Some(O::Ran), "{line}");
            // Done while the tab holds the lines as written, whatever the variable is now.
            set(&r, &mut g, "PANELS", f("7").into());
            r.advance(&mut g, 1);
            assert_eq!(outcomes(&g)[0], Some(O::Done), "{line}");
        } else {
            r.advance(&mut g, 1);
            assert_eq!(variables::value(&g, "MODE"), f("2"));
        }
    }
}

/// A variable changed after the load counts from the line's next run, as in a tab typed by hand.
#[test]
fn a_loaded_line_reads_its_variable_as_it_runs() {
    let r = rules();
    let mut g = with_table(&r);
    write(&r, &mut g, "load {MODE = MODE + BATCH} into B");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 0 }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 1, processors: 1 }).unwrap();
    let before = variables::value(&g, "MODE");
    r.advance(&mut g, 1);
    assert_eq!(variables::value(&g, "MODE"), before + f("2"));
    set(&r, &mut g, "BATCH", f("5").into());
    r.advance(&mut g, 1);
    assert_eq!(variables::value(&g, "MODE"), before + f("7"));
}

/// Removing a variable or changing its type is refused by the `load` line as by any other.
#[test]
fn a_load_line_holds_the_variables_in_its_braces() {
    let r = rules();
    let mut g = with_table(&r);
    write(&r, &mut g, "idle\nload {idle; BATCH x idle} into B");
    let used = "BATCH is used by Program A, line 2";
    assert_eq!(r.apply(&mut g, &Action::RemoveVariable { name: "BATCH".into() }).unwrap_err(), used);
    let change = Action::SetVariableType { name: "BATCH".into(), kind: VarType::Ideology };
    assert_eq!(r.apply(&mut g, &change).unwrap_err(), used);
    write(&r, &mut g, "idle");
    r.apply(&mut g, &Action::RemoveVariable { name: "BATCH".into() }).unwrap();
}

/// A name the table lacks and a type that doesn't fit are said on the `load` line.
#[test]
fn an_error_in_the_braces_names_its_line() {
    let r = rules();
    let mut g = with_table(&r);
    for (line, says) in [
        ("load {idle; NEW x idle} into B", "in the braces, line 2: no variable NEW (add it in the Variables panel)"),
        ("load {NEW = 2} into B", "in the braces: no variable NEW (add it in the Variables panel)"),
        ("load {idle; AXIS = 5} into B", "in the braces, line 2: AXIS is an ideology"),
        ("load {AXIS x idle} into B", "in the braces: AXIS is an ideology: a number goes there"),
    ] {
        let why = red(&r, &g, line).unwrap_or_else(|| panic!("{line} reads"));
        assert!(why.starts_with(says), "{line}: {why}");
        // The program refuses it too, whatever the client.
        let (op, var) = crate::program_text::parse_line(line).unwrap();
        assert!(put(&r, &mut g, vec![Entry { var, ..Entry::new(op) }]).is_err(), "{line}");
    }
}

/// A list's name in the braces is refused as it is outside them.
#[test]
fn a_list_named_in_the_braces_says_so() {
    let r = rules();
    let g = with_table(&r);
    for (line, lead) in [("promote GOODS", ""), ("load {idle; promote GOODS} into B", "in the braces, line 2: ")] {
        let l = parse(&r, &g, &format!("GOODS = [titanium, helium-3]\n{line}")).lines.remove(1);
        let says = format!("{lead}GOODS is a list: only a line VARIABLE = GOODS[key] reads one");
        assert_eq!(l.reason.as_deref(), Some(says.as_str()), "{line}");
    }
}

/// A saved program keeps them, and its load brings back one the table lacks; one of another type
/// there leaves the line red.
#[test]
fn a_saved_program_keeps_the_variables_in_its_braces() {
    let r = rules();
    let mut g = with_table(&r);
    write(&r, &mut g, "load {BATCH x idle; fund AXIS} into B");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Mine".into() }).unwrap();
    let kept: Vec<&String> = g.career.library[0].variables.keys().collect();
    assert_eq!(kept, ["AXIS", "BATCH"]);
    let saved = g.run.programs[0].entries.clone();
    write(&r, &mut g, "idle");
    for name in ["AXIS", "BATCH"] {
        r.apply(&mut g, &Action::RemoveVariable { name: name.into() }).unwrap();
    }
    let load = Action::LoadLoadout { loadout: 0, program: 0 };
    let mut other = g.clone();
    r.apply(&mut g, &load).unwrap();
    assert_eq!(g.run.programs[0].entries, saved);
    assert_eq!(variables::value(&g, "BATCH"), f("2"));
    set(&r, &mut other, "BATCH", VarValue::named(VarType::Ideology, "humanist").unwrap());
    r.apply(&mut other, &load).unwrap();
    let e = &other.run.programs[0].entries[0];
    assert!(matches!(e.op, Op::Unparsed { .. }), "{e:?}");
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back, g);
}

/// Before Metaprogramming the line is locked, as any `load` line.
#[test]
fn it_waits_for_metaprogramming() {
    let r = rules();
    let mut g = with_table(&r);
    let e = lines(&r, &g, FOUR[2]).remove(0);
    g.career.flags.remove(crate::modules::programs::META_FLAG);
    let why = crate::modules::programs::locked(&r, &g, &e);
    assert_eq!(why.as_deref(), Some(crate::modules::programs::META_LOCKED));
}
