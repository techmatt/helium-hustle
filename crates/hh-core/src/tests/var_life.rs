//! (527) How long a variable's value lasts (docs/rules/programs-variables.md, *How long a value
//! lasts*): the run, the timeline or for good, and what a line may name once no program declares it.

use super::support::{put_ok, reds, retire, write};
use super::{all_lines_open, f, fall, open_if, open_meta, revealed, rules};
use crate::modules::career::new_run;
use crate::modules::programs::variables::{self, value};
use crate::program_text::{parse, parse_draft, to_text};
use crate::rules::Rules;
use crate::state::{GameState, Loadout, Reading, VarLife, VarType, VarValue};
use crate::Action;

/// These saved programs in `g`'s Library, the first the startup program.
fn with(r: &Rules, mut g: GameState, saved: &[(&str, &str)]) -> GameState {
    for (name, text) in saved {
        let entries = parse(r, &g, text).entries;
        g.career.library.push(Loadout::new(*name, entries));
    }
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    g
}

fn timeline_one(r: &Rules) -> GameState {
    let mut g = revealed(r, 7);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    open_if(&mut g);
    open_meta(&mut g);
    g
}

fn life(name: &str, life: VarLife) -> Action {
    Action::SetVariableLife { name: name.into(), life }
}

fn remove(name: &str) -> Action {
    Action::RemoveVariable { name: name.into() }
}

fn listed(r: &Rules, g: &GameState) -> Vec<String> {
    r.view(g).variables.into_iter().filter(|v| *v.listed).map(|v| v.name).collect()
}

/// Matt's case: a startup program hands its tab to another, which only names the variable.
#[test]
fn a_program_loaded_over_the_one_that_declares_keeps_the_variable() {
    let r = rules();
    let base = "var AXIS = nationalist\nAXIS = rationalist\nload \"PhaseB\" into this";
    let mut g =
        with(&r, all_lines_open(&r), &[("BaseStartup", base), ("PhaseB", "if AXIS = rationalist:\n  idle\nidle")]);
    new_run(&r, &mut g);
    assert_eq!(variables::id(&g, "AXIS"), Some("nationalist"));
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[0].source, Some(1), "PhaseB is in the tab");
    assert!(g.run.declared.is_empty());
    assert_eq!(reds(&r, &g, 0), []);
    assert_eq!(variables::id(&g, "AXIS"), Some("rationalist"));
    // Listed by the line that names it, and by whom it was declared.
    let v = r.view(&g);
    let axis = &v.variables[0];
    assert_eq!((axis.name.as_str(), axis.kind, axis.life, axis.by), ("AXIS", VarType::Ideology, VarLife::Run, None));
    assert_eq!((axis.programs.declares.as_deref(), axis.programs.declared.as_deref()), (None, Some("BaseStartup")));
    assert_eq!(axis.programs.uses, ["Program A (PhaseB)"]);
    // A line typed now reads too, and holds its type; the panel edits no line that isn't there.
    write(&r, &mut g, "AXIS = humanist\nfund AXIS");
    let p = parse(&r, &g, "promote AXIS");
    assert_eq!(p.lines[0].status, "red");
    let start = VarValue::named(VarType::Ideology, "humanist").unwrap();
    let why = r.apply(&mut g, &Action::SetVariable { name: "AXIS".into(), value: start }).unwrap_err();
    assert_eq!(why, "no loaded program declares AXIS");
    assert!(r.apply(&mut g, &life("AXIS", VarLife::Forever)).is_err());
    assert_eq!(r.apply(&mut g, &remove("AXIS")).unwrap_err(), "AXIS is used by Program A (PhaseB), line 1");
    // The next run starts it over, the startup program loaded over saved lines (549).
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    new_run(&r, &mut g);
    assert_eq!(variables::id(&g, "AXIS"), Some("nationalist"));
    r.apply(&mut g, &Action::SetStartup { loadout: None }).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: Vec::new() }).unwrap();
    new_run(&r, &mut g);
    assert!(g.run.variables.is_empty() && g.run.kept.is_empty());
}

/// Raised by one in each run, through four runs and a fall, each step through a saved game.
#[test]
fn a_timeline_var_lasts_the_timeline_and_a_forever_var_the_save() {
    let r = rules();
    let reload = |g: &GameState| {
        let back: GameState = GameState::from_json(&g.to_json()).unwrap();
        assert_eq!(&back, g);
        back
    };
    for (word, after_fall) in [("", "0"), ("timeline ", "0"), ("forever ", "4")] {
        let text = format!("{word}var COUNT = 0\nif run day = 0:\n  COUNT = COUNT + 1\nidle");
        let mut g = with(&r, timeline_one(&r), &[("Counter", &text)]);
        retire(&r, &mut g);
        for run in 0..4 {
            let kept = if word.is_empty() { 0 } else { run };
            assert_eq!(value(&g, "COUNT"), f(&kept.to_string()), "{word}: run {run} starts");
            r.advance(&mut g, 5);
            assert_eq!(value(&g, "COUNT"), f(&(kept + 1).to_string()), "{word}: once a run");
            g = reload(&g);
            if run < 3 {
                retire(&r, &mut g);
                g = reload(&g);
            }
        }
        fall(&r, &mut g);
        assert_eq!(g.run.day, 0, "the next timeline's first run");
        assert_eq!(value(&reload(&g), "COUNT"), f(after_fall), "{word}: past the fall");
        // Another game with this library starts at the line's value.
        let mut other = timeline_one(&r);
        r.apply(&mut other, &Action::ImportLibrary { library: g.career.library.clone() }).unwrap();
        r.apply(&mut other, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
        assert_eq!(value(&other, "COUNT"), f("0"), "{word}: a new game");
    }
}

/// With no program that declares or names it, a lasting value waits unlisted, over runs too.
#[test]
fn a_lasting_value_no_program_names_waits_unlisted() {
    let r = rules();
    let mut g = all_lines_open(&r);
    write(&r, &mut g, "forever var PLAN = 1\nvar STEP = 1\nPLAN = 6\nidle");
    r.advance(&mut g, 1);
    write(&r, &mut g, "idle");
    assert!(listed(&r, &g).is_empty());
    // Blocks offers it all the same: any line may name it.
    let v = r.view(&g);
    assert_eq!(v.variables.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["PLAN", "STEP"]);
    let plan = Reading::Variable { name: "PLAN".into() };
    assert!(v.readings.iter().any(|x| x.reading == plan));
    new_run(&r, &mut g);
    assert_eq!(g.run.variables.keys().collect::<Vec<_>>(), ["PLAN"]);
    write(&r, &mut g, "if PLAN = 6:\n  idle\nidle");
    assert_eq!(listed(&r, &g), ["PLAN"]);
    let v = r.view(&g);
    let plan = &v.variables[0];
    assert_eq!(
        (plan.life, plan.start.clone(), plan.current.clone()),
        (VarLife::Forever, Some(f("1").into()), f("6").into())
    );
    assert_eq!(plan.programs.declared.as_deref(), Some("Program A"));
    // A run's name is gone with the run, and red.
    assert_eq!(parse(&r, &g, "STEP = 2").lines[0].status, "red");
    // Declared again, it keeps its value; Add's line likewise.
    r.apply(
        &mut g,
        &Action::AddVariable { program: 0, name: "PLAN".into(), value: f("3").into(), life: VarLife::Timeline },
    )
    .unwrap();
    assert!(to_text(&g.run.programs[0].entries).starts_with("timeline var PLAN = 3\n"));
    assert_eq!(value(&g, "PLAN"), f("6"));
    // It lasts as that line says now.
    assert_eq!(g.run.kept["PLAN"].life, VarLife::Timeline);
    // Another type takes its own start.
    write(&r, &mut g, "idle");
    write(&r, &mut g, "forever var PLAN = titanium");
    assert_eq!(variables::id(&g, "PLAN"), Some("titanium"));
}

#[test]
fn changing_a_lifetime_keeps_the_value() {
    let r = rules();
    let mut g = all_lines_open(&r);
    write(&r, &mut g, "var PLAN = 1\nPLAN = 6\nidle");
    r.advance(&mut g, 1);
    // By the panel, while a line uses it; in Text; and to a run's, which ends with the run.
    r.apply(&mut g, &life("PLAN", VarLife::Forever)).unwrap();
    assert_eq!(to_text(&g.run.programs[0].entries), "forever var PLAN = 1\nPLAN = 6\nidle\n");
    assert!(g.run.programs[0].unsaved());
    assert_eq!(value(&g, "PLAN"), f("6"));
    write(&r, &mut g, "timeline var PLAN = 1\nidle");
    assert_eq!((value(&g, "PLAN"), g.run.kept["PLAN"].life), (f("6"), VarLife::Timeline));
    // The panel's start and type keep the lifetime.
    r.apply(&mut g, &Action::SetVariable { name: "PLAN".into(), value: f("2").into() }).unwrap();
    r.apply(&mut g, &Action::SetVariableType { name: "PLAN".into(), kind: VarType::Ideology }).unwrap();
    assert!(to_text(&g.run.programs[0].entries).starts_with("timeline var PLAN = "));
    // Typed as another type and as a run's: its own start, gone with the run.
    let typed = parse_draft(&r, &g, "var PLAN = 1\nidle", 0).entries;
    put_ok(&r, &mut g, typed);
    assert_eq!((value(&g, "PLAN"), g.run.kept["PLAN"].life), (f("1"), VarLife::Run));
    write(&r, &mut g, "idle");
    new_run(&r, &mut g);
    assert!(g.run.variables.is_empty());
}

/// A line half typed and then finished as it last stood is declared again, as one typed in one go is;
/// another start is an edit of it.
#[test]
fn a_half_typed_line_keeps_a_lasting_value() {
    let r = rules();
    let mut g = all_lines_open(&r);
    write(&r, &mut g, "forever var PLAN = 1\nPLAN = 6\nidle");
    r.advance(&mut g, 1);
    for (start, now) in [("1", "6"), ("2", "2")] {
        write(&r, &mut g, "idle");
        let half = parse(&r, &g, "forever var PLAN =\nidle").entries;
        put_ok(&r, &mut g, half);
        write(&r, &mut g, &format!("forever var PLAN = {start}\nidle"));
        assert_eq!(value(&g, "PLAN"), f(now), "finished as {start}");
    }
}

/// The program that declared a variable is named as it is named now.
#[test]
fn a_renamed_program_declared_it_before() {
    let r = rules();
    let mut g =
        with(&r, all_lines_open(&r), &[("Base", "var STEP = 1\nload \"Next\" into this"), ("Next", "STEP = 2")]);
    new_run(&r, &mut g);
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::RenameLoadout { loadout: 0, name: "Opening".into() }).unwrap();
    assert_eq!(r.view(&g).variables[0].programs.declared.as_deref(), Some("Opening"));
}

/// A `timeline var` passes into a super timeline, as timeline projects do, and ends with it.
#[test]
fn a_timeline_var_passes_into_a_super_timeline() {
    let r = rules();
    let mut g = timeline_one(&r);
    write(&r, &mut g, "timeline var COUNT = 0\nvar STEP = 0\nCOUNT = 6\nSTEP = 6\nidle");
    r.advance(&mut g, 2);
    assert_eq!((value(&g, "COUNT"), value(&g, "STEP")), (f("6"), f("6")));
    g.career.flags.insert("vault".into());
    g.career.completed_quests.insert("qfilling_vault".into());
    g.run.resources.insert("tachyon".into(), f("3000"));
    r.apply(&mut g, &Action::Deposit { resource: "tachyon".into() }).unwrap();
    r.apply(&mut g, &Action::BeginSuperTimeline).unwrap();
    assert!(g.saga.timeline.as_ref().unwrap().super_timeline);
    assert_eq!(g.run.variables.get("COUNT"), Some(&f("6").into()));
    assert_eq!(g.run.variables.get("STEP"), Some(&f("0").into()), "started over by the tab kept (549)");
}

/// × takes the value with the line, unless another program's line declares the name.
#[test]
fn removing_a_variable_lets_its_value_go() {
    let r = rules();
    let mut g = with(&r, all_lines_open(&r), &[("Other", "forever var PLAN = 3\nidle")]);
    write(&r, &mut g, "forever var PLAN = 1\nPLAN = 6\nload \"Other\" into C");
    r.advance(&mut g, 1);
    write(&r, &mut g, "forever var PLAN = 1\nload \"Other\" into C");
    r.apply(&mut g, &remove("PLAN")).unwrap();
    assert_eq!(value(&g, "PLAN"), f("6"), "Other's line gives it now");
    r.apply(&mut g, &remove("PLAN")).unwrap();
    assert!(g.run.variables.is_empty() && g.run.kept.is_empty());
    write(&r, &mut g, "forever var PLAN = 1");
    assert_eq!(value(&g, "PLAN"), f("1"));
}

/// The first line in load order gives the lifetime too, and the view shows a line that differs whole.
#[test]
fn the_first_line_in_load_order_gives_the_lifetime() {
    let r = rules();
    let mut g = with(&r, all_lines_open(&r), &[("Other", "forever var PLAN = 1\nidle")]);
    write(&r, &mut g, "timeline var PLAN = 1\nload \"Other\" into C");
    assert_eq!(g.run.declared["PLAN"].life, VarLife::Timeline);
    let v = r.view(&g);
    assert_eq!(v.variables[0].programs.others[0].value, "forever var PLAN = 1");
}

/// The words before `var`: any case, one space or more, and every rule of a `var` line.
#[test]
fn the_longer_forms_follow_the_rules_of_a_var_line() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let text = "Timeline  VAR AXIS = nationalist\nFOREVER var VAR = 2\nidle\n";
    let entries = parse(&r, &g, text).entries;
    put_ok(&r, &mut g, entries);
    assert_eq!(reds(&r, &g, 0), []);
    assert_eq!(to_text(&g.run.programs[0].entries), "timeline var AXIS = nationalist\nforever var VAR = 2\nidle\n");
    assert_eq!(g.run.programs[0].entry, 2, "no step");
    let red =
        |text: &str| parse(&r, &g, text).lines.iter().rev().find(|l| l.status == "red").and_then(|l| l.reason.clone());
    assert!(red("idle\nforever var PLAN = 1").unwrap().contains("move it up"));
    assert!(red("forever var PLAN = run day").unwrap().contains("written out"));
    assert!(red("timeline var").unwrap().contains("which variable"));
    assert!(red("load {forever var PLAN = 1} into B").unwrap().contains("no var lines in braces"));
    assert!(red("var PLAN = 1\nforever var PLAN = 1").unwrap().contains("already declares PLAN"));
    // A new list may take a name only a kept value holds.
    write(&r, &mut g, "forever var PLAN = 1");
    write(&r, &mut g, "idle");
    write(&r, &mut g, "var STEP = 1\nPLAN = [1, 2]\nSTEP = PLAN[2]");
    assert_eq!(reds(&r, &g, 0), []);
}
