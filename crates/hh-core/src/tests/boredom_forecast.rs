//! When boredom will retire the run, as the Retirement page says (643; docs/rules/boredom.md, *The
//! forecast*): held to the day the run really ends.

use super::support::{own, play_ready, write};
use super::{f, revealed, rules, set};
use crate::action::Cheat;
use crate::modules::boredom::{self, Forecast};
use crate::{Fx, GameState, Rules};

const CARD: &str = "retirement_card";

/// Act 2's first run with boredom growing and the card seen, on run day `day` with `amount` boredom.
fn start(r: &Rules, day: u64, amount: &str) -> GameState {
    let mut g = revealed(r, 3);
    g.career.flags.insert(boredom::BURNOUT_FLAG.into());
    g.career.seen_events.insert(CARD.into());
    g.run.day = day;
    set(&mut g, "boredom", amount);
    g
}

/// One Dream a day, its costs always there.
fn dreaming(r: &Rules, g: &mut GameState) {
    play_ready(g);
    g.run.research.insert("dream_protocols".into());
    write(r, g, "dream");
}

fn day(r: &Rules, g: &mut GameState) {
    set(g, "energy", "500");
    set(g, "he3", "50");
    r.advance(g, 1);
}

fn told(r: &Rules, g: &GameState) -> Forecast {
    boredom::forecast(r, g).unwrap()
}

/// Plays on until the run ends and holds the forecast to that day, and its line to the boredom on the way.
#[track_caller]
fn ends_as_told(r: &Rules, g: &GameState) -> u64 {
    let told = told(r, g);
    let days = told.days.expect("retires before the arrival");
    assert_eq!(told.ahead.last(), Some(&(g.run.day + days, boredom::cap(r, g).unwrap())));
    assert_eq!(told.sources[0].per_day, boredom::rate(r, g), "growth is the rules' own");
    let (mut h, run) = (g.clone(), g.career.run_number);
    for played in 1..=days {
        let (at, before) = (h.run.day, h.amount("boredom"));
        if let Some((_, b)) = told.ahead.iter().find(|(d, _)| *d == at) {
            assert_eq!(*b, before, "the line on day {at}");
        }
        day(r, &mut h);
        assert_eq!(h.career.run_number > run, played == days, "told {days} days, day {played}");
    }
    days
}

#[test]
fn an_idle_run_ends_on_the_day_told() {
    let r = rules();
    // Before, between and after the growth steps, on a step and past yearly rises.
    for (from, amount) in
        [(0, "0"), (150, "15"), (498, "198"), (1000, "330"), (1990, "700"), (2100, "0.5"), (2900, "40")]
    {
        let days = ends_as_told(&r, &start(&r, from, amount));
        if from == 498 {
            // The prompt's case: today's 0.2 a day alone would say 4,010 days.
            assert!(days < 3 * 365, "{days}");
        }
    }
}

#[test]
fn a_dreaming_run_and_one_with_domes_end_on_the_day_told() {
    let r = rules();
    for (from, amount) in [(300, "50"), (1400, "500"), (2050, "300")] {
        let mut g = start(&r, from, amount);
        dreaming(&r, &mut g);
        (0..25).for_each(|_| day(&r, &mut g));
        ends_as_told(&r, &g);
        let mut g = start(&r, from, amount);
        own(&mut g, "recreation_dome", 2);
        (0..25).for_each(|_| day(&r, &mut g));
        assert!(told(&r, &g).sources.iter().any(|s| s.source == "building:recreation_dome" && s.per_day == f("-0.4")));
        ends_as_told(&r, &g);
    }
}

/// Relief holding boredom at 0 takes off little, but counts in full: growth overtakes it on the day told.
#[test]
fn relief_with_nothing_left_to_take_counts_in_full() {
    let r = rules();
    let mut g = start(&r, 300, "3");
    dreaming(&r, &mut g);
    (0..30).for_each(|_| day(&r, &mut g));
    assert_eq!(g.amount("boredom"), Fx::ZERO);
    let t = told(&r, &g);
    let dream = t.sources.iter().find(|s| s.source == "command:dream").unwrap();
    assert!(dream.per_day < dream.taken && dream.taken < Fx::ZERO, "{dream:?}");
    assert!(t.net < Fx::ZERO);
    assert_eq!(t.ahead[1].1, Fx::ZERO, "never below 0");
    ends_as_told(&r, &g);
    let v = r.view(&g);
    let v = v.boredom.forecast.as_ref().unwrap();
    let row = |id: &str| v.rows.iter().find(|x| x.source == id).unwrap().taken;
    assert_eq!((row("command:dream"), row("growth")), (Some(dream.taken), None));
}

#[test]
fn a_new_dream_moves_the_day_out_for_20_days_and_then_holds() {
    let r = rules();
    let mut g = start(&r, 1000, "330");
    play_ready(&mut g);
    (0..25).for_each(|_| day(&r, &mut g));
    let end = |g: &GameState| g.run.day + told(&r, g).days.unwrap();
    let idle = end(&g);
    dreaming(&r, &mut g);
    let ends: Vec<u64> = (0..50)
        .map(|_| {
            day(&r, &mut g);
            end(&g)
        })
        .collect();
    assert!(ends[0] > idle && ends[..20].windows(2).all(|w| w[1] > w[0]), "{idle} {ends:?}");
    assert!(ends[19..].iter().all(|e| *e == ends[19]), "{ends:?}");
}

/// A program's cycle never moves the day at a steady pace, and nearly holds it: a mean over part of a
/// cycle did, by weeks.
#[test]
fn a_steady_cycle_of_lines_holds_the_day() {
    let r = rules();
    let (sell, two, twelve) = ("sell cloud compute\n", "dream\n", "dream\n".repeat(4));
    for (text, settles) in [(format!("{two}{}", sell.repeat(2)), 21), (format!("{twelve}{}", sell.repeat(8)), 30)] {
        let mut g = start(&r, 1000, "330");
        play_ready(&mut g);
        g.run.research.insert("dream_protocols".into());
        write(&r, &mut g, &text);
        (0..settles).for_each(|_| day(&r, &mut g));
        let end = g.run.day + told(&r, &g).days.unwrap();
        let (mut h, run) = (g.clone(), g.career.run_number);
        while h.career.run_number == run {
            g = h.clone();
            day(&r, &mut h);
            // Within the few days the line in the cycle is worth.
            if let Some(f) = boredom::forecast(&r, &h).filter(|_| h.career.run_number == run) {
                assert!(
                    (h.run.day + f.days.unwrap()).abs_diff(end) <= 8,
                    "{} against {end}",
                    h.run.day + f.days.unwrap()
                );
            }
        }
        assert!((g.run.day + 1).abs_diff(end) <= 8, "ended on {}, told {end}", g.run.day + 1);
    }
}

/// The next growth step, in the numbers the run will have then, modifiers in.
#[test]
fn the_next_step_is_the_growth_that_comes() {
    let r = rules();
    for (from, comes, yearly) in
        [(10, 200, false), (498, 500, false), (1500, 2000, true), (2100, 2365, true), (2365, 2730, true)]
    {
        let mut g = start(&r, from, "1");
        g.run.research.insert("abstract_theorems_d".into());
        let s = told(&r, &g).next.unwrap();
        assert_eq!((s.day, s.per_year.is_some()), (comes, yearly), "from {from}");
        g.run.day = comes;
        assert_eq!(s.rate, boredom::rate(&r, &g));
        if yearly {
            assert_eq!(s.per_year, Some(boredom::escalation_per_year(&r, &g)));
            g.run.day = comes + 365;
            assert_eq!(boredom::rate(&r, &g), boredom::phase_rate(&r, &g, 4));
        }
    }
}

#[test]
fn the_arrival_first_says_so() {
    let r = rules();
    let mut g = start(&r, 0, "0");
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1000;
    let f = told(&r, &g);
    assert_eq!((f.days, f.ahead.last().unwrap().0), (None, 1000));
    assert_eq!(f.next.map(|s| s.day), Some(200));
}

/// From the card on, in every later run from its first day; never in Act 1, in Sandbox or with the swarm here.
#[test]
fn it_shows_from_the_card_on() {
    let r = rules();
    let shown = |g: &GameState| boredom::forecast(&r, g).is_some();
    let mut g = revealed(&r, 3);
    g.career.flags.insert(boredom::BURNOUT_FLAG.into());
    assert!(!shown(&g), "before the card");
    let cap = boredom::cap(&r, &g).unwrap();
    g.run.resources.insert("boredom".into(), cap * f("0.5"));
    r.advance(&mut g, 1);
    assert!(g.career.seen_events.contains(CARD) && shown(&g));
    super::support::retire(&r, &mut g);
    assert!(g.run.day == 0 && shown(&g), "the next run's first day");
    // The card gone to Events as a player retires before it.
    let mut early = revealed(&r, 3);
    early.career.flags.insert(boredom::BURNOUT_FLAG.into());
    super::support::retire(&r, &mut early);
    assert!(shown(&early));
    let mut sandbox = g.clone();
    super::support::cheat(&r, &mut sandbox, Cheat::Sandbox { on: true });
    assert!(!shown(&sandbox));
    g.saga.timeline.as_mut().unwrap().battle.begun = true;
    assert!(!shown(&g), "the swarm is here");
    let mut act1 = r.new_game(3);
    act1.career.flags.insert(boredom::BURNOUT_FLAG.into());
    act1.career.seen_events.insert(CARD.into());
    assert!(!shown(&act1));
}

/// A quest's relief is no part of the average, nor is the cap's cut; a command's boredom is.
#[test]
fn one_time_relief_is_left_out() {
    let r = rules();
    let mut g = start(&r, 600, "300");
    g.relieve_boredom(crate::modules::events::SOURCE, f("100"));
    let t = told(&r, &g);
    assert_eq!((t.sources.len(), t.net), (1, boredom::rate(&r, &g)));
    super::support::execute(&r, &mut g, "cloud_compute");
    let t = told(&r, &g);
    assert!(t.net > boredom::rate(&r, &g), "{:?}", t.sources);
}

/// The chart's past: bounded however long the run, day by day from 0, and out of the fingerprint. A game
/// saved without it starts again from its next day.
#[test]
fn the_line_is_bounded_and_out_of_the_fingerprint() {
    let r = rules();
    let mut g = start(&r, 1500, "400");
    g.run.boredom_line = Default::default();
    let mut real = std::collections::BTreeMap::new();
    for _ in 0..600 {
        let amount = (g.run.day % 7).to_string();
        set(&mut g, "boredom", &amount);
        real.insert(g.run.day, g.amount("boredom"));
        r.advance(&mut g, 1);
        assert!(g.run.boredom_line.points.len() < 128);
    }
    let past = r.view(&g).boredom.forecast.as_ref().unwrap().past.clone();
    assert_eq!((past[0].0, past.last().unwrap()), (1500, &(g.run.day, g.amount("boredom"))));
    assert!(past.len() > 64 && past.windows(2).all(|w| w[0].0 < w[1].0));
    for (d, b) in &past[..past.len() - 1] {
        assert_eq!(b, &real[d], "day {d}");
    }
    let mut plain = g.clone();
    plain.run.boredom_line = Default::default();
    plain.run.boredom_recent = Default::default();
    assert_ne!(g, plain);
    assert_eq!(g.fingerprint(), plain.fingerprint());
    assert_eq!(GameState::from_json(&g.to_json()).unwrap(), g, "a save keeps it");
    let mut old = GameState::from_json(&plain.to_json()).unwrap();
    assert_eq!(r.view(&old).boredom.forecast.as_ref().unwrap().past.len(), 1, "from today on");
    r.advance(&mut old, 1);
    assert_eq!(old.run.boredom_recent.days, 1);
}

/// A launch by hand before the run's first day counts in that day, not as a day of its own.
#[test]
fn what_is_done_before_the_first_day_counts_in_it() {
    let r = rules();
    let mut g = start(&r, 600, "300");
    super::support::retire(&r, &mut g);
    assert_eq!(g.run.boredom_recent.days, 0);
    g.relieve_boredom("full_launch", f("1"));
    r.advance(&mut g, 1);
    assert_eq!(g.run.boredom_recent.days, 1);
    assert_eq!(g.run.boredom_recent.by["full_launch"][0].offered, f("-1"));
}
