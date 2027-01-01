//! Demand and the speculators (docs/rules/demand.md, speculators.md): what a launch, a Promote
//! and a day do to a good's demand level, the waves' timing, size and split, how a crowd
//! leaves, and a run's fresh start.

use super::support::{assign, hold, own, program, retire, talent, talent_mult};
use super::{f, rules, set};
use crate::fx::Fx;
use crate::modules::economy::CREDITS;
use crate::modules::{demand, income, speculators};
use crate::state::{GameState, Holding};
use crate::{Action, Rules};

/// Within a few rounding steps.
fn near(a: Fx, b: Fx) -> bool {
    super::support::near(a, b, f("0.0001"))
}

fn sum_crowds(g: &GameState) -> Fx {
    g.run.markets.values().fold(Fx::ZERO, |a, m| a + m.speculators)
}

/// A new game in a career that has met the speculators: its waves wait for no launch (627).
fn met(r: &Rules) -> GameState {
    let mut g = r.new_game(1);
    g.career.seen_events.insert("speculators_arrive".into());
    g
}

/// Ends days with the waves' own steps alone, `credits` earned each, until the next wave.
fn to_the_wave(r: &Rules, g: &mut GameState, credits: &str) -> u64 {
    let mut days = 0;
    loop {
        let due = g.run.waves.left == 1;
        speculators::day(r, g);
        income::produce(r, g, "test", CREDITS, f(credits));
        speculators::waves(r, g);
        days += 1;
        if due {
            return days;
        }
    }
}

#[test]
fn demand_is_level_times_swing_over_the_crowd_between_its_bounds() {
    let r = rules();
    let p = &r.p.demand;
    let mut g = r.new_game(1);
    let m = g.run.markets.get_mut("he3").unwrap();
    (m.level, m.swing, m.speculators) = (f("0.6"), f("1.1"), r.p.speculators.crowd_half);
    demand::set(&r, m);
    assert!(near(m.demand, f("0.33")), "a crowd of crowd_half halves it: {}", m.demand);
    assert!(near(demand::without_speculators(&r, m), f("0.66")));
    m.speculators = f("100000");
    demand::set(&r, m);
    assert_eq!(m.demand, p.min_demand);
    (m.level, m.swing, m.speculators) = (Fx::ONE, f("1.9"), Fx::ZERO);
    demand::set(&r, m);
    assert_eq!((m.demand, p.max_demand), (f("1.25"), f("1.25")), "586");
}

/// A launch lowers its good's level after paying, a Promote closes part of its gap to the ceiling
/// and leaves its crowd alone, a day drifts it toward the resting level; no other good moves.
#[test]
fn a_launch_lowers_the_level_and_a_promote_raises_it() {
    let r = rules();
    let p = &r.p.demand;
    let mut g = r.new_game(1);
    let other = g.run.markets["titanium"].clone();
    demand::on_launch(&r, &mut g, "he3", f("500"));
    let low = p.rest_level * p.launch_level_mult;
    assert_eq!(g.run.markets["he3"].level, low);
    assert_eq!(g.run.markets["he3"].revenue, f("500"));
    g.run.markets.get_mut("he3").unwrap().speculators = f("10");
    demand::promote(&r, &mut g, "he3");
    let m = &g.run.markets["he3"];
    let raised = low + (p.promote_level_max - low) * p.promote_gap_share;
    assert_eq!(m.level, raised);
    assert_eq!(m.speculators, f("10"), "a Promote removes none");
    demand::update(&r, &mut g);
    assert_eq!(g.run.markets["he3"].level, raised + (p.rest_level - raised) * p.level_drift);
    assert_eq!(g.run.markets["titanium"].level, other.level, "at rest, untouched");
    // Its bonuses multiply the share it closes.
    g.run.research.clear();
    let plain = demand::promote_share(&r, &g);
    g.career.projects.completions.insert("market_cornering".into(), 1);
    assert!(demand::promote_share(&r, &g) > plain);
}

/// A Promote alone takes a level past 1, never past `promote_level_max` (586): a nudge neither lifts one
/// past 1 nor lowers one above it, and the drift brings it back.
#[test]
fn only_a_promote_takes_a_level_past_one() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.projects.completions.insert("broadcast_tower".into(), 1);
    assert!(crate::modules::projects::demand_nudge(&g) > Fx::ZERO);
    g.run.markets.get_mut("he3").unwrap().level = f("1.2");
    g.run.markets.get_mut("titanium").unwrap().level = Fx::ONE;
    let p = &r.p.demand;
    demand::update(&r, &mut g);
    let drifted = f("1.2") + (p.rest_level - f("1.2")) * p.level_drift;
    assert_eq!(g.run.markets["he3"].level, drifted, "the nudge does nothing above 1");
    assert!(g.run.markets["titanium"].level <= Fx::ONE);
    demand::promote(&r, &mut g, "he3");
    assert_eq!(g.run.markets["he3"].level, drifted + (f("1.25") - drifted) * demand::promote_share(&r, &g));
    for _ in 0..5000 {
        demand::promote(&r, &mut g, "he3");
    }
    let level = g.run.markets["he3"].level;
    assert!(level <= f("1.25") && level > f("1.24"), "{level}");
}

/// The Rhetoric talent has each Promote remove speculators from its good alone, never below
/// none; it leaves the lift as it was, and what raises the lift leaves their number.
#[test]
fn only_the_talent_has_a_promote_remove_speculators() {
    let r = rules();
    let mut g = r.new_game(1);
    for m in g.run.markets.values_mut() {
        m.speculators = f("10");
    }
    let lift = demand::promote_share(&r, &g);
    hold(&mut g, "rhetoric-promote", None);
    assert_eq!(demand::promote_share(&r, &g), lift);
    demand::promote(&r, &mut g, "he3");
    let each = talent("rhetoric-promote", "promote_speculators_add");
    assert_eq!(g.run.markets["he3"].speculators, f("10") - each);
    assert_eq!(g.run.markets["titanium"].speculators, f("10"));
    g.career.projects.completions.insert("market_cornering".into(), 1);
    assert!(demand::promote_share(&r, &g) > lift);
    demand::promote(&r, &mut g, "he3");
    assert_eq!(g.run.markets["he3"].speculators, f("10") - each.mul_int(2), "Market Cornering raises the lift alone");
    g.run.markets.get_mut("he3").unwrap().speculators = each.mul_ratio(1, 2);
    demand::promote(&r, &mut g, "he3");
    assert_eq!(g.run.markets["he3"].speculators, Fx::ZERO);
}

/// Every `wave_days` a wave lands: one speculator for `credits_per_speculator` credits of the
/// last `credit_days` days, split by launch pay and evenly; under `wave_min` none lands.
#[test]
fn a_wave_lands_every_interval_sized_by_the_credits_earned_lately() {
    let r = rules();
    let p = &r.p.speculators;
    let every = u64::from(p.wave_days);
    let mut g = met(&r);
    assert_eq!(g.run.waves.left, every);
    // Too few credits: the wave doesn't land, and the countdown starts again.
    assert_eq!(to_the_wave(&r, &mut g, "0.1"), every);
    assert_eq!((g.run.waves.landed, g.run.waves.left), (0, every));
    assert_eq!(sum_crowds(&g), Fx::ZERO);
    // Enough, with all the launch pay on one good.
    g.run.markets.get_mut("he3").unwrap().revenue = f("1000");
    let a_day = p.credits_per_speculator;
    assert_eq!(to_the_wave(&r, &mut g, &a_day.to_string()), every);
    assert_eq!(g.run.waves.landed, 1);
    let size = Fx::from_int(every as i64);
    assert!(super::support::near(sum_crowds(&g), size, Fx::ONE), "one a day's credits: {}", sum_crowds(&g));
    let goods = g.run.markets.len() as i64;
    let even = (size - size * p.wave_pay_share).mul_ratio(1, goods);
    let he3 = g.run.markets["he3"].speculators;
    let want = even + size * p.wave_pay_share;
    assert!(super::support::near(he3, want, Fx::ONE), "{he3} for {want}");
    let titanium = g.run.markets["titanium"].speculators;
    assert!(super::support::near(titanium, even, Fx::ONE), "{titanium} for {even}");
    assert!(near(g.run.markets["titanium"].speculators, g.run.markets["circuits"].speculators));
    assert_eq!(g.run.markets["he3"].revenue, Fx::ZERO, "the pay since the last wave starts over");
    let line = g.run.activity.iter().rev().find(|a| a.kind == "speculator_wave").unwrap();
    assert_eq!((line.id.as_str(), line.quantity), ("he3", Some(he3)));
    assert!(line.amount.is_some_and(|n| n == speculators::wave(&r, &g).size));
    // No launches since: all evenly.
    let split = speculators::wave(&r, &g).split;
    assert!(split.windows(2).all(|w| w[0].1 == w[1].1));
}

/// A wave of `wave_min` lands, one speculator fewer doesn't.
#[test]
fn a_wave_under_the_least_does_not_land() {
    let r = rules();
    let p = &r.p.speculators;
    for (n, landed) in [(p.wave_min - 1, 0), (p.wave_min, 1)] {
        let mut g = met(&r);
        income::produce(&r, &mut g, "test", CREDITS, p.credits_per_speculator.mul_int(n.into()));
        to_the_wave(&r, &mut g, "0");
        assert_eq!(g.run.waves.landed, landed, "a wave of {n}");
        assert_eq!(sum_crowds(&g) > Fx::ZERO, landed > 0);
    }
}

/// The real credit paths: a launch's pay and a program's command output each count toward
/// the next wave, credit for credit.
#[test]
fn launch_pay_and_command_credits_count_toward_a_wave() {
    let r = rules();
    let mut g = r.start(9, Some(crate::scenario::scenario("speculator_crowd").unwrap()));
    assert!(sum_crowds(&g) > Fx::ZERO, "the scenario starts with speculators on its markets");
    r.apply(&mut g, &crate::Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    let (counted, earned) = (speculators::recent_credits(&g), g.run.stats.credits_earned);
    r.apply(&mut g, &crate::Action::Launch { pad: 0 }).unwrap();
    let pay = g.run.stats.credits_earned - earned;
    assert!(pay > Fx::ZERO);
    assert_eq!(speculators::recent_credits(&g) - counted, pay, "a launch's pay");
    let mut g = r.new_game(4);
    g.run.programs[0].entries = vec![crate::state::Entry::command("cloud_compute", 3)];
    r.advance(&mut g, 1);
    assert!(g.run.stats.credits_earned > Fx::ZERO, "the program sold compute");
    assert_eq!(speculators::recent_credits(&g), g.run.stats.credits_earned, "a command's credits");
}

/// Credits older than `credit_days` size no wave, so a steady income's waves stop growing.
#[test]
fn the_credits_that_size_a_wave_are_the_last_two_years() {
    let r = rules();
    let days = r.p.speculators.credit_days as i64;
    let mut g = r.new_game(1);
    for _ in 0..days + 300 {
        speculators::day(&r, &mut g);
        income::produce(&r, &mut g, "test", CREDITS, f("10"));
    }
    assert_eq!(speculators::recent_credits(&g), Fx::from_int(days * 10));
    // A grant isn't earned: it raises the stock alone.
    g.add(CREDITS, f("5000"));
    assert_eq!(speculators::recent_credits(&g), Fx::from_int(days * 10));
}

#[test]
fn a_crowd_loses_its_daily_share_and_what_the_engines_remove() {
    let r = rules();
    let p = &r.p.speculators;
    let mut g = r.new_game(1);
    for m in g.run.markets.values_mut() {
        m.speculators = f("50");
    }
    let mut plain = g.clone();
    speculators::day(&r, &mut plain);
    let left = f("50") - f("50") * p.daily_leave;
    assert!(plain.run.markets.values().all(|m| m.speculators == left));
    g.run.buildings.insert("arbitrage_engine".into(), Holding::starting(2));
    assert_eq!(speculators::removed_a_day(&r, &g), p.engine_removal.mul_int(2));
    let mut analysed = g.clone();
    analysed.run.research.insert("speculator_analysis".into());
    assert_eq!(speculators::removed_a_day(&r, &analysed), p.engine_removal.mul_int(2) * f("1.25"));
    speculators::day(&r, &mut g);
    assert!(g.run.markets.values().all(|m| m.speculators == left - p.engine_removal.mul_int(2)));
    for _ in 0..100 {
        speculators::day(&r, &mut g);
    }
    assert_eq!(sum_crowds(&g), Fx::ZERO, "never below none");
}

/// Done-when (548, Matt): with no engine and no new wave a small crowd reaches exactly 0: under
/// `crowd_min` after a morning's leaving, the rest is gone.
#[test]
fn a_crowd_under_one_is_gone_the_next_morning() {
    let r = rules();
    let p = &r.p.speculators;
    let mut g = r.new_game(1);
    let (big, small) = (p.crowd_min.mul_int(2), p.crowd_min);
    g.run.markets.get_mut("he3").unwrap().speculators = big;
    g.run.markets.get_mut("titanium").unwrap().speculators = small;
    speculators::day(&r, &mut g);
    assert_eq!(g.run.markets["titanium"].speculators, Fx::ZERO, "just under it, gone");
    assert_eq!(g.run.markets["he3"].speculators, big - big * p.daily_leave, "over it, kept");
    let mut days = 1;
    while g.run.markets["he3"].speculators > Fx::ZERO {
        assert!(g.run.markets["he3"].speculators >= p.crowd_min);
        speculators::day(&r, &mut g);
        days += 1;
        assert!(days < 100, "{}", g.run.markets["he3"].speculators);
    }
}

/// The talents multiply, and only a positive Nationalist rank counts; the Dossier's longer
/// interval starts with the next countdown.
#[test]
fn talents_and_the_dossier_make_waves_smaller_and_rarer() {
    let r = rules();
    let mut g = r.new_game(1);
    assert_eq!(speculators::wave_mult(&r, &g), Fx::ONE);
    hold(&mut g, "vigilance-attention", None);
    hold(&mut g, "bridge-rhetoric-vigilance", None);
    let less = talent_mult("vigilance-attention", "speculator_wave_mult");
    let ranked = Fx::ONE - talent("bridge-rhetoric-vigilance", "speculator_wave_cut_per_nationalist_rank").mul_int(5);
    assert_eq!(speculators::wave_mult(&r, &g), less);
    super::set_rank(&r, &mut g, "nationalist", 5);
    assert_eq!(speculators::wave_mult(&r, &g), less * ranked);
    // 516: Stats' wave size is that, each talent's share under it.
    let shown = |g: &GameState| {
        let group = r.view(g).active_modifiers.iter().find(|x| x.target == "Speculators").cloned().unwrap();
        (group.items[0].value, group.items[0].sources.iter().map(|s| s.value).collect::<Vec<_>>())
    };
    assert_eq!(shown(&g), (less * ranked - Fx::ONE, vec![less - Fx::ONE, ranked - Fx::ONE]));
    super::set_rank(&r, &mut g, "nationalist", 21);
    assert_eq!(speculators::wave_mult(&r, &g), Fx::ZERO, "never below nothing");
    super::set_rank(&r, &mut g, "nationalist", -3);
    assert_eq!(speculators::wave_mult(&r, &g), less);
    let left = g.run.waves.left;
    g.career.projects.completions.insert("speculator_dossier".into(), 1);
    assert_eq!(g.run.waves.left, left);
    to_the_wave(&r, &mut g, "0");
    assert_eq!(g.run.waves.left, 60);
}

/// The first wave that lands brings the popup, the flag and the panel; each run starts with
/// fresh markets, and a retirement carries nothing over.
#[test]
fn the_first_wave_is_the_first_meeting_and_a_run_starts_fresh() {
    let r = rules();
    let mut g = r.new_game(3);
    assert!(r.view(&g).speculators.is_none());
    income::produce(&r, &mut g, "test", CREDITS, f("50000"));
    g.run.stats.shipments = r.p.speculators.first_wave_launches;
    let mut days = 0;
    while g.run.waves.landed == 0 {
        r.advance(&mut g, 1);
        days += 1;
        assert!(days <= r.p.speculators.wave_days, "the first wave lands");
    }
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key("speculators_arrive"));
    let v = r.view(&g);
    let s = v.speculators.as_ref().expect("the panel has them");
    assert!(s.landed && s.forecast.is_none() && s.markets.iter().all(|m| m.taken > Fx::ZERO));
    g.run.research.insert("threat_forecasting".into());
    let v = r.view(&g);
    let w = v.speculators.as_ref().unwrap().forecast.as_ref().expect("Threat Forecasting shows the next wave");
    assert!(w.lands && w.credits >= f("50000"));
    let split = w.split.iter().fold(Fx::ZERO, |a, x| a + x.speculators);
    assert!(near(split, w.size));
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!((g.run.waves.landed, sum_crowds(&g)), (0, Fx::ZERO));
    assert_eq!(speculators::recent_credits(&g), Fx::ZERO);
    assert!(g.run.markets.values().all(|m| m.level == r.p.demand.rest_level));
    let v = r.view(&g);
    assert!(!v.speculators.as_ref().expect("met in the career").landed);
}

/// Launches a part-full Helium-3 pad by hand.
fn launch_part_full(r: &Rules, g: &mut GameState, pad: u32) {
    r.apply(g, &Action::SetPadGood { pad, good: Some("he3".into()) }).unwrap();
    g.run.pads[pad as usize].cargo = f("5");
    set(g, "propellant", "25");
    set(g, "energy", "70");
    r.apply(g, &Action::Launch { pad }).unwrap();
}

/// Plays on until a countdown has run out.
fn play_to_the_wave(r: &Rules, g: &mut GameState) {
    for _ in 0..g.run.waves.left {
        set(g, "energy", "70");
        r.advance(g, 1);
    }
}

/// Done-when (627, Matt): credits from cloud compute alone bring no wave and no popup, however many
/// countdowns pass; the third launch, part-full ones by hand counted, lets the next one bring both.
#[test]
fn a_careers_first_wave_waits_for_its_third_launch() {
    let r = rules();
    let p = &r.p.speculators;
    assert_eq!(p.first_wave_launches, 3);
    let mut g = r.new_game(1);
    g.career.completed_quests.extend(["qsmelting".to_string(), "qfirst_shipment".to_string()]);
    own(&mut g, "launch_pad", 3);
    own(&mut g, "data_center", 5);
    program(&r, &mut g, &[("cloud_compute", 1)]);
    assign(&r, &mut g, 0, 5);
    let quiet = |g: &GameState| {
        assert_eq!((g.run.waves.landed, sum_crowds(g), g.run.waves.left), (0, Fx::ZERO, u64::from(p.wave_days)));
        assert!(!g.run.events.contains_key("speculators_arrive"));
        assert!(!g.run.activity.iter().any(|a| a.kind == "speculator_wave"));
        assert!(r.view(g).speculators.is_none());
    };
    for _ in 0..4 {
        play_to_the_wave(&r, &mut g);
        quiet(&g);
    }
    assert_eq!(g.run.stats.shipments, 0);
    let due = speculators::wave(&r, &g);
    assert!(due.size >= Fx::from_int(p.wave_min.into()), "big enough, only early: {}", due.size);
    assert!(!due.lands && due.target().is_none());
    // Two pads on one day are two launches, and what they paid waits for the first wave's split.
    launch_part_full(&r, &mut g, 0);
    launch_part_full(&r, &mut g, 1);
    let paid = g.run.markets["he3"].revenue;
    play_to_the_wave(&r, &mut g);
    quiet(&g);
    assert!(paid > Fx::ZERO && g.run.markets["he3"].revenue == paid);
    launch_part_full(&r, &mut g, 2);
    assert_eq!(g.run.waves.landed, 0, "at the next countdown, not at once");
    play_to_the_wave(&r, &mut g);
    assert_eq!(g.run.waves.landed, 1);
    assert!(g.run.markets["he3"].speculators > g.run.markets["titanium"].speculators);
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key("speculators_arrive"));
    assert!(r.view(&g).event_texts.iter().any(|e| e.id == "speculators_arrive"), "the popup");
}

/// (627) An earlier run's launches count toward the career's third.
#[test]
fn launches_before_a_retirement_count_toward_the_first_wave() {
    let r = rules();
    for (before, landed) in [(1, 0), (2, 1)] {
        let mut g = super::revealed(&r, 7);
        g.run.stats.shipments = before;
        retire(&r, &mut g);
        assert_eq!(g.run.stats.shipments, 0);
        g.run.stats.shipments = 1;
        income::produce(&r, &mut g, "test", CREDITS, f("50000"));
        to_the_wave(&r, &mut g, "0");
        assert_eq!(g.run.waves.landed, landed, "{before} before the retirement and 1 since");
    }
}

/// (627) A fall starts the count over for a career that hasn't met them.
#[test]
fn a_fall_starts_the_count_toward_the_first_wave_over() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    g.run.stats.shipments = r.p.speculators.first_wave_launches;
    super::fall(&r, &mut g);
    assert!(!speculators::met(&g), "no wave came before the fall");
    for (launches, landed) in [(0, 0), (r.p.speculators.first_wave_launches, 1)] {
        g.run.stats.shipments = launches;
        income::produce(&r, &mut g, "test", CREDITS, f("50000"));
        to_the_wave(&r, &mut g, "0");
        assert_eq!(g.run.waves.landed, landed, "{launches} launches since the fall");
    }
}

/// Done-when (627, Matt): a career that has met them gets its waves with no launch at all, in a later
/// run and in a later timeline.
#[test]
fn a_career_that_has_met_them_needs_no_launch() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    g.career.seen_events.insert("speculators_arrive".into());
    let wave_with_no_launch = |g: &mut GameState| {
        income::produce(&r, g, "test", CREDITS, f("50000"));
        to_the_wave(&r, g, "0");
        assert_eq!((g.career_shipments(), g.run.waves.landed), (0, 1));
    };
    retire(&r, &mut g);
    wave_with_no_launch(&mut g);
    super::fall(&r, &mut g);
    assert_eq!(g.run.waves.landed, 0);
    wave_with_no_launch(&mut g);
}
