//! (658, Matt) The command Warn Earth (docs/rules/production.md, *The alert level*): open from a second
//! timeline's first day, it pays and raises the alert level, and with the bar full it is done at no cost.
//! Beside it, what the Telescope alone builds by the first scout and what a full bar makes in a timeline.

use super::scouts::calendar_to;
use super::support::{at, execute, lines, own, until, why, write};
use super::{baseline_with, f, outcomes, revealed, rules, set};
use crate::fx::Fx;
use crate::modules::{programs, scouts, timeline};
use crate::state::{Entry, GameState, LineOutcome as O, Reading, ResultKind as K};
use crate::Rules;

const WARN: &str = "warn_earth";

/// Timeline 1 at the reveal, as play reaches it: Act 1's last quest done, and `if` known.
fn one(r: &Rules) -> GameState {
    let mut g = revealed(r, 3);
    g.career.completed_quests.insert("qdeep_space_telescope".into());
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    g
}

/// The calendar on to the running timeline's end.
fn fall(r: &Rules, g: &mut GameState) {
    let ended = g.saga.ended;
    while g.saga.ended == ended {
        timeline::tick(r, g);
    }
}

/// Timeline 2's first day, with the lines `until done` and `if` open.
fn second(r: &Rules) -> GameState {
    let mut g = one(r);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(r, &mut g, arrival);
    fall(r, &mut g);
    g
}

fn alert(g: &GameState) -> Fx {
    g.saga.timeline.as_ref().unwrap().swarm.concern
}

fn set_alert(g: &mut GameState, v: Fx) {
    g.saga.timeline.as_mut().unwrap().swarm.concern = v;
}

fn command() -> &'static crate::content::Command {
    crate::content::content().command(WARN).unwrap()
}

/// One day with plenty to pay with.
fn day(r: &Rules, g: &mut GameState) {
    set(g, "credits", "1000");
    set(g, "energy", "100");
    r.advance(g, 1);
}

/// Whether the page shows the command, Space's tile, the bar, and the reading `alert level`.
fn shown(r: &Rules, g: &GameState) -> [bool; 4] {
    let v = r.view(g);
    [
        v.commands.iter().any(|c| c.id == WARN && c.visible && c.unlocked),
        v.nav.iter().any(|t| t.id == "space" && t.visible),
        v.swarm.is_some(),
        v.readings.iter().any(|x| x.reading == Reading::AlertLevel),
    ]
}

/// Row 4, and part 5: timeline 1 has neither the command nor (before its first scout) the bar; a second
/// timeline has them all on its first day, before a day is played, with no scout, no Telescope and the bar at 0.
#[test]
fn it_opens_with_space_on_a_second_timelines_first_day() {
    let r = rules();
    let mut one = one(&r);
    assert_eq!(shown(&r, &one), [false; 4], "timeline 1, before its first scout");
    set(&mut one, "credits", "1000");
    set(&mut one, "energy", "100");
    assert!(programs::locked(&r, &one, &Entry::command(WARN, 1)).is_some());
    assert_eq!(execute(&r, &mut one, WARN), O::Failed);
    assert_eq!((alert(&one), one.amount("credits")), (Fx::ZERO, f("1000")));
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut one, first);
    assert_eq!(shown(&r, &one), [false, true, true, true], "timeline 1, from its first scout");

    let two = second(&r);
    assert_eq!((two.saga.timeline.as_ref().unwrap().day, two.run.day), (timeline::first_day(&r), 0));
    assert_eq!(shown(&r, &two), [true; 4]);
    let v = r.view(&two).swarm.into_inner().unwrap();
    assert_eq!((v.scouts.len(), v.concern, v.concern_per_day), (0, Fx::ZERO, Fx::ZERO));
    assert!(v.concern_parts.is_empty() && v.concern_built.is_empty());
}

/// A timeline 1 cut short before its first scout (a cheat's jump to the arrival) opens the same day one.
#[test]
fn a_timeline_one_with_no_scout_still_opens_space_in_the_next() {
    let r = rules();
    let mut g = one(&r);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    g.saga.timeline.as_mut().unwrap().day = arrival - 1;
    fall(&r, &mut g);
    assert_eq!(shown(&r, &g), [true; 4]);
}

/// Row 1: it pays 2 credits and 1 energy, adds 0.75 times the growth multipliers (a talent's here) and no
/// boredom, with its own line in what built the bar and in the day's rise; the last step stops at full.
#[test]
fn a_run_pays_and_raises_the_alert_level() {
    let r = rules();
    let mut g = second(&r);
    g.career.cortex.ranks.insert("vigilance-concern".into(), 1);
    let mult = crate::modifiers::modifier(&r, &g, scouts::GROWTH_KEY);
    assert!(mult > Fx::ONE);
    let c = command();
    assert_eq!((c.costs["credits"], c.costs["energy"], c.warns()), (f("2"), f("1"), Some(f("0.75"))));
    set(&mut g, "credits", "10");
    set(&mut g, "energy", "10");
    let bored = g.amount("boredom");
    assert_eq!(execute(&r, &mut g, WARN), O::Ran);
    assert_eq!((g.amount("credits"), g.amount("energy"), g.amount("boredom")), (f("8"), f("9"), bored));
    assert_eq!(alert(&g), f("0.75") * mult);
    let v = r.view(&g);
    let sw = v.swarm.into_inner().unwrap();
    let built: Vec<_> = sw.concern_built.iter().map(|p| (p.label.as_str(), p.amount)).collect();
    assert_eq!(built, [("Warn Earth", f("0.75") * mult)]);
    assert_eq!(
        (sw.concern_parts[0].label.as_str(), sw.concern_parts[0].amount),
        ("Warn Earth, the last day", f("0.75"))
    );
    assert_eq!(sw.concern_parts.iter().map(|p| p.amount).sum::<Fx>(), sw.concern_per_day, "the parts add up");
    assert_eq!(sw.concern_per_day, f("0.75") * mult);
    let card = v.commands.iter().find(|c| c.id == WARN).unwrap();
    assert!(!card.description.contains('{'), "{}", card.description);
    // The last step stops at full.
    let max = r.p.scouts.concern_max;
    set_alert(&mut g, max - f("0.1"));
    assert_eq!(execute(&r, &mut g, WARN), O::Ran);
    assert_eq!((alert(&g), g.amount("credits")), (max, f("6")));
}

/// Row 2: short of credits or energy it fails as any command does, and says what it was short of.
#[test]
fn a_run_it_cannot_pay_for_fails() {
    let r = rules();
    let mut g = second(&r);
    for (credits, energy, short) in [("1", "10", "credits"), ("10", "0", "energy")] {
        set(&mut g, "credits", credits);
        set(&mut g, "energy", energy);
        assert_eq!(execute(&r, &mut g, WARN), O::Failed);
        assert_eq!(g.run.today.shorts["program:0:0"].resource, short);
        assert_eq!((g.amount("credits"), g.amount("energy"), alert(&g)), (f(credits), f(energy), Fx::ZERO));
    }
}

/// Row 3: with the bar full a line does nothing, costs nothing (and needs nothing), is a success, and says so.
#[test]
fn with_the_bar_full_a_line_says_so_at_no_cost() {
    let r = rules();
    let mut g = second(&r);
    write(&r, &mut g, "warn earth");
    let max = r.p.scouts.concern_max;
    set_alert(&mut g, max);
    g.run.buildings.clear();
    g.run.programs[0].processors = 1;
    for credits in ["1000", "0"] {
        set(&mut g, "credits", credits);
        set(&mut g, "energy", "0");
        let c = command();
        let out = programs::execute(&r, &mut g, c, "program:0", "program:0:0", Default::default());
        assert_eq!((out, g.amount("credits"), alert(&g)), (O::Done, f(credits), max));
    }
    day(&r, &mut g);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(why(&g, 0).as_deref(), Some("Alert is full"));
    let v = r.view(&g);
    let p = &v.programs[0];
    assert_eq!(p.results[0].as_ref().unwrap().kind, K::Success);
    let light = p.status.clone().unwrap();
    assert_eq!((light.steps, light.full), (1, 1), "{}", light.words());
    let says = p.says[0].as_ref().unwrap();
    assert!(says.pass.iter().any(|s| s.plain().ends_with("Alert is full")), "{:?}", says.pass);
    // Three processors, the first run filling the bar: it did one, and the rest say why not.
    set_alert(&mut g, max - f("0.1"));
    own(&mut g, "data_center", 3);
    own(&mut g, "solar_panel", 10);
    day(&r, &mut g);
    g.run.programs[0].processors = 3;
    set_alert(&mut g, max - f("0.1"));
    day(&r, &mut g);
    let v = r.view(&g);
    let words: Vec<String> = v.programs[0].says[0].as_ref().unwrap().pass.iter().map(|s| s.plain()).collect();
    assert!(words.iter().any(|w| w.contains("1 of 3") && w.contains("Alert is full")), "{words:?}");
}

/// A repeated line is through the day the bar is full, whatever days its count has left: it never falls.
#[test]
fn a_repeated_line_ends_once_the_bar_is_full() {
    let r = rules();
    let max = r.p.scouts.concern_max;
    let mut g = second(&r);
    let text = "50x warn earth\nidle";
    let entries = lines(&r, &g, text);
    super::support::put_ok(&r, &mut g, entries);
    day(&r, &mut g);
    day(&r, &mut g);
    assert_eq!(at(&g), 0, "it repeats while the bar isn't full");
    set_alert(&mut g, max - f("0.1"));
    day(&r, &mut g);
    assert_eq!((alert(&g), at(&g)), (max, 1), "the day that fills it ends the line");
    // In an `until done`: the pass that fills it had days short of the goal, and the next is done in one.
    let entries = lines(&r, &g, "until done:\n  50x warn earth\nidle");
    super::support::put_ok(&r, &mut g, entries);
    set_alert(&mut g, max - f("1"));
    for _ in 0..4 {
        day(&r, &mut g);
    }
    assert_eq!(alert(&g), max);
    assert_eq!(outcomes(&g)[1], Some(O::Done));
}

/// Row 5: in an `until done` it is done when the bar is full, not once it has run; an `if` that skips it
/// leaves that goal unmet, as any goal's.
#[test]
fn until_done_goes_round_till_the_bar_is_full() {
    let r = rules();
    let max = r.p.scouts.concern_max;
    let mut g = second(&r);
    super::support::put_ok(&r, &mut g, vec![until(), Entry::command(WARN, 1).indent(), Entry::command("idle", 1)]);
    day(&r, &mut g);
    for _ in 0..4 {
        day(&r, &mut g);
        assert_eq!((outcomes(&g)[1], at(&g)), (Some(O::Ran), 1), "it ran, the bar isn't full: round again");
    }
    set_alert(&mut g, max - f("0.1"));
    day(&r, &mut g);
    assert_eq!((outcomes(&g)[1], alert(&g), at(&g)), (Some(O::Ran), max, 2), "the run that fills it ends the block");
    // Full from the start: one look, and on.
    day(&r, &mut g);
    day(&r, &mut g);
    day(&r, &mut g);
    assert_eq!((outcomes(&g)[1], at(&g)), (Some(O::Done), 2));
    // Skipped by a false `if`.
    let text = "until done:\n  if credits < 0:\n    warn earth\nidle";
    for (level, next) in [(Fx::ZERO, 1), (max, 3)] {
        let entries = lines(&r, &g, text);
        super::support::put_ok(&r, &mut g, entries);
        set_alert(&mut g, level);
        day(&r, &mut g);
        day(&r, &mut g);
        assert_eq!(at(&g), next, "at {level}");
    }
}

/// The Telescope standing from a timeline's first day, and nothing else: a quarter of the bar by the first scout.
#[test]
fn the_telescope_alone_fills_a_quarter_by_the_first_scout() {
    let r = Rules::new(&baseline_with(&[("earth_tech", "passive_per_day", serde_json::json!("0"))])).unwrap();
    let mut g = second(&r);
    crate::modules::projects::mark_completed(&mut g, "deep_space_telescope");
    calendar_to(&r, &mut g, timeline::day_of_year(&r, r.p.scouts.first_year) - 1);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(sw.scouts.is_empty() && sw.concern_from.len() <= 2, "{:?}", sw.concern_from);
    let percent = scouts::fill(&r, sw).to_f64() * 100.0;
    assert!((24.0..=26.0).contains(&percent), "{percent}%");
}

/// Full output runs from 1,950 ship points a year in 2120 to 3,150 in 2200, and a bar full all timeline makes
/// what it did when they were 1,350 and 3,750.
#[test]
fn full_output_is_flatter_and_its_total_the_same() {
    let r = Rules::new(&baseline_with(&[("earth_tech", "passive_per_day", serde_json::json!("0"))])).unwrap();
    let mut g = second(&r);
    let output = |g: &GameState| scouts::points_per_year(&r, g).to_f64();
    assert!((output(&g) - 1950.0).abs() < 0.01, "2120: {}", output(&g));
    set_alert(&mut g, r.p.scouts.concern_max);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival - 1);
    assert!((output(&g) - 3150.0).abs() < 0.1, "2200: {}", output(&g));
    let made = g.saga.timeline.as_ref().unwrap().swarm.made.to_f64();
    let before = (1350.0 + 3750.0) / 2.0 * 80.0;
    assert!((made / before - 1.0).abs() < 0.01, "{made} against {before}");
}
