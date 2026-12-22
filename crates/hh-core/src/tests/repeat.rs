//! (430, Matt) Processors repeat, they don't speed up (docs/rules/programs.md, *Running*): a
//! program's pointer moves at most one costed line a day, and that line runs once per
//! processor running on the program.

use super::support::{own, put};
use super::{f, logic_open, outcomes, rules, set};
use crate::modules::economy;
use crate::modules::programs::variables::VARIABLES_FLAG;
use crate::state::{
    Amount, Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading, Repeat, ResultKind as K, SetValue,
    Verb,
};
use crate::{Action, Fx, Rules};

/// A game with program logic open and `n` processors, all on program A, with power to spare.
fn game(r: &Rules, n: u32) -> GameState {
    let mut g = logic_open(r);
    own(&mut g, "data_center", n);
    own(&mut g, "solar_panel", 10);
    set(&mut g, "energy", "100");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: n }).unwrap();
    g
}

fn at(g: &GameState) -> (u32, u32) {
    (g.run.programs[0].entry, g.run.programs[0].step)
}

fn build(b: &str, up_to: Option<u32>) -> Entry {
    Entry::new(Op::Build { building: b.into(), up_to })
}

/// A line's result this pass, as the view gives it: its kind, the runs that did something,
/// the runs due, whether its pass is still going, and what it was short of.
struct Res {
    kind: K,
    ran: Option<u32>,
    count: Option<u32>,
    so_far: bool,
    short: Option<String>,
}

fn result(r: &Rules, g: &GameState, line: usize) -> Res {
    let v = crate::view::build(r, g).programs[0].results[line].clone().expect("a result");
    Res { kind: v.kind, ran: v.ran, count: v.count, so_far: v.so_far, short: v.short.map(|s| s.resource) }
}

/// The item's bar, with commands the game has (it has no Mine or Smelt): two processors on
/// Buy Regolith then Buy Titanium buy two regolith on day 1 with only that line lit, and two
/// titanium on day 2.
#[test]
fn two_processors_run_one_line_twice_a_day() {
    let r = rules();
    let mut g = game(&r, 2);
    set(&mut g, "credits", "100");
    put(&r, &mut g, vec![Entry::command("buy_regolith", 1), Entry::command("buy_titanium", 1)]).unwrap();
    let (regolith, titanium) = (g.amount("regolith"), g.amount("titanium"));
    r.advance(&mut g, 1);
    assert_eq!(g.amount("regolith") - regolith, f("2"));
    assert_eq!(g.amount("titanium"), titanium);
    assert_eq!(outcomes(&g), [Some(O::Ran), None], "only the first line is lit");
    assert_eq!(at(&g), (1, 0));
    r.advance(&mut g, 1);
    assert_eq!(g.amount("regolith") - regolith, f("2"));
    assert_eq!(g.amount("titanium") - titanium, f("2"));
    assert_eq!(outcomes(&g), [None, Some(O::Ran)]);
    assert_eq!(at(&g), (0, 0));
}

/// A command's count is days on its line: `idle 3x` on two processors takes three days and
/// runs twice each day.
#[test]
fn a_count_is_days_on_the_line() {
    let r = rules();
    let mut g = game(&r, 2);
    set(&mut g, "credits", "0");
    put(&r, &mut g, vec![Entry::command("idle", 3), Entry::command("cloud_compute", 1)]).unwrap();
    for day in 1..=3u32 {
        r.advance(&mut g, 1);
        assert_eq!(g.amount("credits"), Fx::from_int(i64::from(2 * day)), "day {day}");
        assert_eq!(at(&g), if day < 3 { (0, day) } else { (1, 0) }, "day {day}");
    }
    assert_eq!(g.run.programs[0].repeats[&0], Repeat { done: 3, ..Repeat::default() }, "a dot a day");
    let v = result(&r, &g, 0);
    assert_eq!((v.kind, v.ran, v.count, v.so_far), (K::Success, Some(6), Some(6), false));
}

/// Some runs succeed and some fail: the line does what it can and its result is partial,
/// with what the failed runs were short of.
#[test]
fn a_build_that_can_pay_for_two_of_three_is_partial() {
    let r = rules();
    let mut g = game(&r, 3);
    // Few panels, so three more stay under the titanium Storage Depots hold.
    own(&mut g, "solar_panel", 2);
    own(&mut g, "storage_depot", 20);
    set(&mut g, "land", "100");
    set(&mut g, "credits", "100000");
    // Titanium for exactly two more Solar Panels.
    let b = crate::content::content().building("solar_panel").unwrap();
    let mut trial = g.clone();
    set(&mut trial, "titanium", "1000");
    let first = economy::price(&r, &trial, b)["titanium"];
    economy::buy(&r, &mut trial, "solar_panel").unwrap();
    let second = economy::price(&r, &trial, b)["titanium"];
    set(&mut g, "titanium", &(first + second).to_string());
    let owned = g.owned("solar_panel");
    put(&r, &mut g, vec![build("solar_panel", None), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), owned + 2);
    let v = result(&r, &g, 0);
    assert_eq!((v.kind, v.ran, v.count), (K::Partial, Some(2), Some(3)));
    assert_eq!(v.short.as_deref(), Some("titanium"));
    assert_eq!(outcomes(&g)[0], Some(O::Ran), "it ran: the gutter's dot");
    let t = g.run.today.steps[&0];
    assert_eq!((t.taken, t.full, t.failed), (3, 2, 1));
    // All fail: failed. All succeed: success.
    set(&mut g, "titanium", "0");
    put(&r, &mut g, vec![build("solar_panel", None)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(result(&r, &g, 0).kind, K::Failed);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    set(&mut g, "titanium", "100000");
    r.advance(&mut g, 1);
    assert_eq!(result(&r, &g, 0).kind, K::Success);
    assert_eq!(g.owned("solar_panel"), owned + 5);
}

/// An `up to N` line stops at its target mid-day: success, the later runs not taken.
#[test]
fn an_up_to_line_stops_at_its_target_mid_day() {
    let r = rules();
    let mut g = game(&r, 3);
    // Few panels, so three more stay under the titanium Storage Depots hold.
    own(&mut g, "solar_panel", 2);
    own(&mut g, "storage_depot", 20);
    set(&mut g, "land", "100");
    set(&mut g, "credits", "100000");
    set(&mut g, "titanium", "100000");
    let owned = g.owned("solar_panel");
    put(&r, &mut g, vec![build("solar_panel", Some(owned + 2))]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), owned + 2);
    assert_eq!(g.run.today.steps[&0].taken, 2);
    assert_eq!(result(&r, &g, 0).kind, K::Success);
    // At its target: done, once.
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), owned + 2);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(g.run.today.steps[&0].taken, 1);
    assert_eq!(result(&r, &g, 0).kind, K::Success);
}

/// `SET X = X + 1` on three processors adds 3; a `while` is checked once a day.
#[test]
fn set_repeats_and_a_condition_is_checked_once() {
    let r = rules();
    let mut g = game(&r, 3);
    g.career.flags.insert(VARIABLES_FLAG.into());
    r.apply(&mut g, &Action::SetVariable { name: "XX".into(), value: Fx::ZERO }).unwrap();
    let small =
        Condition { first: Clause::new(Reading::Variable { name: "XX".into() }, Cmp::Lt, f("100")), rest: None };
    let add = Entry::new(Op::Set { var: "XX".into(), value: SetValue::Add(Fx::ONE) });
    put(&r, &mut g, vec![Entry::new(Op::While { when: small }), add.indent()]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.today.steps[&0].taken, 1, "the while: one check, the day");
    assert_eq!(g.run.variables.get("XX").copied().unwrap_or_default(), Fx::ZERO);
    r.advance(&mut g, 1);
    assert_eq!(g.run.variables["XX"], f("3"));
    r.advance(&mut g, 1);
    assert_eq!(g.run.variables["XX"], f("6"), "round the body: the SET line again");
}

/// A verb with a goal acts once and is then done: the day's runs end there, a success, with
/// the tab's processors as they were. `set pads` short of its count too: one run points
/// every idle pad there is, so a later run that finds none left is no failure.
#[test]
fn a_verb_with_its_goal_held_ends_the_days_runs() {
    let r = rules();
    let pads = |g: &GameState| g.run.pads.iter().filter(|p| p.good.as_deref() == Some("titanium")).count();
    let set_pads = |n: u32| {
        Entry::new(Op::Act {
            verb: Verb::SetPads,
            target: Some("titanium".into()),
            tab: None,
            amount: Some(Amount::N(n)),
        })
    };
    for (up_to, pointed) in [(1, 1), (3, 2)] {
        let mut g = game(&r, 3);
        // Launch Pads opens with 1.4 Full Load.
        g.career.completed_quests.insert("qfull_load".into());
        own(&mut g, "launch_pad", 2);
        assert_eq!(g.run.pads.len(), 2);
        put(&r, &mut g, vec![set_pads(up_to), Entry::command("idle", 1)]).unwrap();
        set(&mut g, "credits", "0");
        r.advance(&mut g, 1);
        assert_eq!(pads(&g), pointed, "up to {up_to}");
        assert_eq!(g.run.programs[0].processors, 3);
        assert_eq!(g.run.today.steps[&0].taken, 1, "up to {up_to}: one run did it, the rest had nothing to do");
        assert_eq!(result(&r, &g, 0).kind, K::Success, "up to {up_to}");
        r.advance(&mut g, 1);
        assert_eq!(g.amount("credits"), f("3"), "up to {up_to}: the next line the next day, three runs");
    }
}

/// `assign processors` cutting its own tab stops the day's runs at the new count.
#[test]
fn assign_processors_cutting_its_own_tab_stops_the_runs() {
    let r = rules();
    let mut g = game(&r, 3);
    let assign = Entry::new(Op::Act {
        verb: Verb::AssignProcessors,
        target: None,
        tab: Some(crate::state::Tab::At(0)),
        amount: Some(Amount::N(1)),
    });
    put(&r, &mut g, vec![assign, Entry::command("idle", 1)]).unwrap();
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].processors, 1);
    assert_eq!(g.run.today.steps[&0].taken, 1);
    assert_eq!(result(&r, &g, 0).kind, K::Success);
    r.advance(&mut g, 1);
    assert_eq!(g.amount("credits"), Fx::ONE, "one processor now: Idle once");
}

/// Fewer processors working than assigned: the line repeats once per processor that runs.
#[test]
fn a_line_repeats_once_per_processor_that_runs() {
    let r = rules();
    let mut g = game(&r, 3);
    set(&mut g, "credits", "0");
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    // One Data Center's upkeep unpaid: two processors work.
    g.run.resources.insert("processors".into(), f("2"));
    assert_eq!(crate::modules::programs::running(&g), [2, 0, 0, 0, 0]);
    crate::modules::programs::run(&r, &mut g);
    assert_eq!(g.amount("credits"), f("2"));
    // None running: no step, the pointer where it was.
    g.run.resources.insert("processors".into(), Fx::ZERO);
    let before = (at(&g), g.amount("credits"));
    crate::modules::programs::run(&r, &mut g);
    assert_eq!((at(&g), g.amount("credits")), before);
}

/// A `load` into its own tab on several processors: the first run loads, the rest are
/// dropped, and the new lines start the next day.
#[test]
fn a_load_into_its_own_tab_starts_its_lines_the_next_day() {
    let r = rules();
    let mut g = game(&r, 2);
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Idle".into() }).unwrap();
    let load = Entry::new(Op::Act {
        verb: Verb::LoadProgram,
        target: Some("Idle".into()),
        tab: Some(crate::state::Tab::At(0)),
        amount: None,
    });
    put(&r, &mut g, vec![load]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Loader".into() }).unwrap();
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].entries, vec![Entry::command("idle", 1)]);
    assert_eq!(g.amount("credits"), Fx::ZERO, "the new lines wait for the next day");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("credits"), f("2"));
}

/// 425's finding is gone: a pass can only end at a day's end, so a finished pass shows
/// whole (its last line's red too) until the next day's step, whatever the processors.
#[test]
fn a_finished_pass_shows_whole_with_several_processors() {
    let r = rules();
    let mut g = game(&r, 2);
    put(&r, &mut g, vec![Entry::command("idle", 1), build("solar_panel", None)]).unwrap();
    set(&mut g, "titanium", "0");
    r.advance(&mut g, 2);
    assert_eq!(at(&g), (0, 0), "wrapped to the top");
    let kinds = |g: &GameState| -> Vec<_> {
        crate::view::build(&r, g).programs[0].results.iter().map(|x| x.as_ref().map(|v| v.kind)).collect()
    };
    assert_eq!(kinds(&g), [Some(K::Success), Some(K::Failed)]);
    r.advance(&mut g, 1);
    assert_eq!(kinds(&g), [Some(K::Success), None], "the next day's step starts the new pass");
}

/// A repeated line's day with some runs short is a partial day in the gutter's record, and
/// the pass's result counts every run.
#[test]
fn a_repeated_lines_mixed_day_is_partial() {
    let r = rules();
    let mut g = game(&r, 2);
    // Credits for three Buy Regolith: day 1 buys two, day 2 buys one and fails one.
    set(&mut g, "credits", "30");
    put(&r, &mut g, vec![Entry::command("buy_regolith", 2), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    let v = result(&r, &g, 0);
    assert_eq!((v.kind, v.ran, v.count, v.so_far), (K::Success, Some(2), Some(4), true));
    r.advance(&mut g, 1);
    let rep = g.run.programs[0].repeats[&0];
    assert_eq!((rep.done, rep.failed, rep.partial, rep.first_partials), (2, 0, 1, 0b10));
    let v = result(&r, &g, 0);
    assert_eq!((v.kind, v.ran, v.count, v.so_far), (K::Partial, Some(3), Some(4), false));
}
