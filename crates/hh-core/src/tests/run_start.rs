//! Processors at a run's start (436, Matt): `start_processors` on Program A, the rest free,
//! in every new run (a retirement by hand, forced or by a program's `retire`, a fall, a won
//! timeline, Act 2's first run); a program takes more with its own `assign processors` line.

use super::support::{act, cheat, put, retire};
use super::{baseline_with, complete_chain_before, f, later, reach_arrival, revealed, rules};
use crate::action::{Action, Cheat};
use crate::modules::{cortex, programs};
use crate::state::{Amount, Entry, GameState, Verb};
use crate::Rules;

/// The baseline with four Data Centers at every run's start: four processors that a fall and
/// a won timeline keep (they wipe the talents).
fn four() -> Rules {
    let cfg =
        baseline_with(&[("economy", "starting_buildings", serde_json::json!({"solar_panel": 1, "data_center": 4}))]);
    Rules::new(&cfg).unwrap()
}

/// (on Program A, on the other tabs, free, the view's free count).
fn seats(r: &Rules, g: &GameState) -> (u32, u32, u32, u32) {
    let a = g.run.programs[0].processors;
    (a, programs::assigned(g) - a, programs::free(g), r.view(g).processors_free)
}

/// The item's bar: with the +3 processors talent held, a retirement starts the new run with
/// one processor on Program A and three free.
#[test]
fn a_retirement_with_the_processors_talent_starts_one_on_a_and_three_free() {
    let r = rules();
    let mut g = revealed(&r, 7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    r.apply(&mut g, &Action::CortexAdd { node: "logic-root".into(), part: None }).unwrap();
    assert_eq!(programs::capacity(&g), 4, "one Data Center and the talent's three");
    // Mid-run they are placed as before: the talent's three start free.
    assert_eq!(seats(&r, &g), (1, 0, 3, 3));
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 4 }).unwrap();
    retire(&r, &mut g);
    assert_eq!(programs::capacity(&g), 4, "the talent is kept through the retirement");
    assert_eq!(seats(&r, &g), (1, 0, 3, 3), "one on Program A, three free");
}

/// A startup program whose first line is `assign processors A 4` has four on A once that
/// line has run, and only then.
#[test]
fn a_startup_programs_assign_line_takes_the_free_processors() {
    let r = rules();
    let mut g = revealed(&r, 7);
    cheat(&r, &mut g, Cheat::ProgrammingUnlocks);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    r.apply(&mut g, &Action::CortexAdd { node: "logic-root".into(), part: None }).unwrap();
    let lines = vec![act(Verb::AssignProcessors, None, Some(0), Some(Amount::N(4))), Entry::command("idle", 1)];
    put(&r, &mut g, lines.clone()).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Opening".into() }).unwrap();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, lines, "the startup program, loaded");
    assert_eq!(seats(&r, &g), (1, 0, 3, 3), "before its first line runs");
    r.advance(&mut g, 1);
    assert_eq!(seats(&r, &g), (4, 0, 0, 0), "four on A once the line has run");
}

/// Every way a run starts places them alike: a new game, a retirement by hand, by a
/// program's `retire` line, a forced one, a fall and a won timeline.
#[test]
fn every_new_run_starts_one_on_a_and_the_rest_free() {
    let r = four();
    let want = (1, 0, 3, 3);
    assert_eq!(seats(&r, &r.new_game(7)), want, "a new game");

    // By hand, with the processors spread over the tabs first.
    let mut g = revealed(&r, 7);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 2 }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 2, processors: 2 }).unwrap();
    retire(&r, &mut g);
    assert_eq!((g.career.run_number, seats(&r, &g)), (2, want), "a retirement by hand");

    // By a program's `retire` line, on all four processors.
    super::open_meta(&mut g);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 4 }).unwrap();
    g.run.enabled_panels.insert(crate::modules::career::RETIREMENT_PANEL.into());
    put(&r, &mut g, vec![act(Verb::Retire, None, None, None)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, seats(&r, &g)), (3, want), "a program's retire line");

    // Forced, by boredom at its cap.
    r.apply(&mut g, &Action::SetProcessors { program: 1, processors: 3 }).unwrap();
    let cap = crate::modules::boredom::cap(&r, &g).expect("Act 2: a cap");
    g.run.resources.insert("boredom".into(), cap);
    r.advance(&mut g, 1);
    assert!(g.career.last_run.as_ref().is_some_and(|l| l.forced));
    assert_eq!((g.career.run_number, seats(&r, &g)), (4, want), "a forced retirement");

    // A fall.
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 4 }).unwrap();
    reach_arrival(&r, &mut g);
    assert_eq!((g.saga.ended, g.career.run_number), (1, 1), "the fall");
    assert_eq!(seats(&r, &g), want, "a fall");

    // A won timeline.
    let mut g = later(&r, 3);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 4 }).unwrap();
    cheat(&r, &mut g, Cheat::Warships { count: 160 });
    cheat(&r, &mut g, Cheat::ToArrival);
    let mut days = 0;
    while g.saga.ended == 0 {
        r.advance(&mut g, 1);
        days += 1;
        assert!(days < 2000, "the arrival never ended");
    }
    assert_eq!(g.saga.history[0].outcome, "won", "the mothership destroyed");
    assert_eq!(seats(&r, &g), want, "a won timeline");
}

/// Act 2's first run (the Telescope retires Act 1's): one on A, the rest free.
#[test]
fn act_2s_first_run_starts_one_on_a() {
    let r = four();
    let mut g = r.new_game(1);
    complete_chain_before(&mut g, "qdeep_space_telescope");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 4 }).unwrap();
    let telescope = crate::content::content().project("deep_space_telescope").unwrap();
    for res in telescope.costs.keys() {
        let c = crate::modules::projects::cost(&r, &g, telescope, res);
        g.career.projects.progress.entry(telescope.id.clone()).or_default().insert(res.clone(), c);
    }
    g.run.project_rates.insert(telescope.id.clone(), [("credits".to_string(), f("1"))].into());
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, g.career.retirements, g.run.day), (2, 1, 0), "the Telescope retired Act 1's run");
    assert_eq!(seats(&r, &g), (1, 0, 3, 3));
}

/// The number is the config's: `start_processors` 0 starts every one free, and more than
/// the run has starts them all on A.
#[test]
fn the_start_count_is_the_configs() {
    for (n, want) in [(0, (0, 0, 1, 1)), (5, (1, 0, 0, 0))] {
        let r = Rules::new(&baseline_with(&[("programs", "start_processors", serde_json::json!(n))])).unwrap();
        assert_eq!(seats(&r, &r.new_game(7)), want, "start_processors {n}");
    }
}
