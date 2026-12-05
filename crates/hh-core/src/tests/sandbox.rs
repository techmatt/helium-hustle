//! Sandbox (256, `Cheat::Sandbox`, docs/rules/cheats.md): boredom and the calendar frozen,
//! no retirement, Earth Tech's own growth paused while sends count, and nothing toward
//! achievements, timeline records or career bests; switched off, play resumes from there.

use super::rules;
use crate::action::{Action, Cheat};
use crate::content::AXES;
use crate::modules::economy::{BOREDOM, CREDITS};
use crate::modules::{achievements, boredom, earth_tech, timeline};
use crate::{Fx, GameState, Rules};

/// Timeline 1 running, the Retirement panel open and Burnout fired (boredom grows).
fn setup(r: &Rules, seed: u64) -> GameState {
    let mut g = super::revealed(r, seed);
    g.run.enabled_panels.insert("retirement".into());
    g.career.flags.insert(boredom::BURNOUT_FLAG.into());
    g
}

fn cheat(r: &Rules, g: &mut GameState, c: Cheat) {
    r.apply(g, &Action::Cheat { cheat: c }).unwrap();
}

fn date(g: &GameState) -> u64 {
    g.saga.timeline.as_ref().unwrap().day
}

/// Days until the run retires (at most `most`), or `None`.
fn days_to_retire(r: &Rules, g: &mut GameState, most: u64) -> Option<u64> {
    let run = g.career.run_number;
    (1..=most).find(|_| {
        r.advance(g, 1);
        g.career.run_number != run
    })
}

#[test]
fn sandbox_plays_past_boredoms_retirement_with_the_date_held_then_resumes() {
    let r = rules();
    let mut g = setup(&r, 5);
    let cap = boredom::cap(&r, &g);
    cheat(&r, &mut g, Cheat::SetBoredom { amount: cap - Fx::ONE });
    let retires = days_to_retire(&r, &mut g.clone(), 5000).expect("without Sandbox boredom retires the run");

    cheat(&r, &mut g, Cheat::Sandbox { on: true });
    assert!(r.view(&g).sandbox, "the view carries the bottom bar's tag");
    let (run, day, on, bored, phase) =
        (g.career.run_number, g.run.day, date(&g), g.amount(BOREDOM), g.run.boredom_phase);
    let played = retires * 3 + 400;
    r.advance(&mut g, played);
    assert_eq!(g.career.run_number, run, "no forced retirement");
    assert_eq!(g.run.day, day + played, "the run's day counter goes on");
    assert_eq!(g.run.sandbox_days, played);
    assert_eq!(date(&g), on, "the date stands");
    assert_eq!(g.amount(BOREDOM), bored, "boredom is frozen");
    assert_eq!(g.run.boredom_phase, phase, "so is its phase");
    assert_eq!(boredom::rate(&r, &g), Fx::ZERO);
    assert!(!r.is_legal(&g, &Action::Retire) && !r.view(&g).can_retire, "no retiring in Sandbox");

    let best = g.career.best_run_days;
    cheat(&r, &mut g, Cheat::Sandbox { on: false });
    assert!(!r.view(&g).sandbox && r.is_legal(&g, &Action::Retire));
    r.advance(&mut g, 1);
    assert_eq!(date(&g), on + 1, "the calendar resumes");
    assert!(g.amount(BOREDOM) > bored, "boredom grows again");
    assert_eq!(boredom::phase(&r, boredom::clock(&g)), phase, "from the phase it froze in");
    let left = days_to_retire(&r, &mut g, 5000).expect("and retires the run");
    assert!(left < retires, "from where it froze");
    assert_eq!(g.career.best_run_days, best, "a run with Sandbox days sets no career best");
}

#[test]
fn sandbox_pauses_earth_techs_own_growth_but_a_send_counts() {
    let r = rules();
    let mut g = setup(&r, 7);
    let mut control = g.clone();
    cheat(&r, &mut g, Cheat::Sandbox { on: true });
    let tracks = g.saga.timeline.as_ref().unwrap().earth_tech.tracks.clone();
    r.advance(&mut g, 60);
    r.advance(&mut control, 60);
    assert_ne!(control.saga.timeline.as_ref().unwrap().earth_tech.tracks, tracks, "passive growth without Sandbox");
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech.tracks, tracks, "none in Sandbox");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    g.run.resources.insert(earth_tech::EARTH_TECH_POINTS.into(), Fx::from_int(10));
    r.advance(&mut g, 1);
    assert!(g.saga.timeline.as_ref().unwrap().earth_tech_made > made, "what HELIOS sends still counts");
}

#[test]
fn sandbox_counts_toward_no_record_or_achievement() {
    let r = rules();
    let mut g = setup(&r, 9);
    cheat(&r, &mut g, Cheat::Sandbox { on: true });
    let t0 = g.saga.timeline.clone().unwrap();
    let run_credits = g.run.stats.credits_earned;
    g.produce_unboosted("test", CREDITS, Fx::from_int(100));
    timeline::invest(&mut g, AXES[0], Fx::from_int(5));
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.credits_earned, &t.invested), (t0.credits_earned, &t0.invested), "no timeline record moves");
    assert!(g.run.stats.credits_earned > run_credits, "the run's own totals still count");

    g.run.resources.insert("circuits".into(), Fx::from_int(1000));
    achievements::check(&mut g);
    assert!(!g.career.achievements.contains("silicon_valley"), "no achievement in Sandbox");
    r.advance(&mut g, 1);
    cheat(&r, &mut g, Cheat::Sandbox { on: false });
    achievements::check(&mut g);
    assert!(!g.career.achievements.contains("silicon_valley"), "nor later in a run with Sandbox days");
    let mut honest = setup(&r, 9);
    honest.run.resources.insert("circuits".into(), Fx::from_int(1000));
    achievements::check(&mut honest);
    assert!(honest.career.achievements.contains("silicon_valley"), "the same stock earns it in an honest run");
}

#[test]
fn sandbox_holds_insight_and_shows_no_earth_tech_growth() {
    let r = rules();
    let mut g = setup(&r, 11);
    cheat(&r, &mut g, Cheat::Sandbox { on: true });
    g.run.resources.insert(crate::modules::cortex::INSIGHT.into(), Fx::from_int(3));
    let before = g.amount(crate::modules::cortex::INSIGHT);
    r.advance(&mut g, 5);
    assert_eq!(g.amount(crate::modules::cortex::INSIGHT), before, "Insight is held: no timeline record from Sandbox");
    let v = r.view(&g);
    let et = v.earth_tech.as_ref().expect("Earth Tech runs in Act 2");
    assert_eq!(et.passive, Fx::ZERO, "no passive growth shown while it is paused");
    assert!(et
        .tracks
        .iter()
        .all(|t| t.from_passive == Fx::ZERO && t.from_focus == Fx::ZERO && t.from_project == Fx::ZERO));
}
