//! Adversaries as entities: the gap, staying seen, and a fund's life (arrival,
//! Disrupt, drifting away).

use super::{f, rules};
use crate::modules::attention::{count, decay_day, gap_days, mark, pressure, ADVERSARIES, SPECULATORS};
use crate::state::Adversary;

/// The gap's pressure decay is its days one by one, and the count drops to the
/// entities whose marks the pressure still reaches.
#[test]
fn the_gap_decays_pressure_by_its_days_and_trims_the_count() {
    let r = rules();
    for start in [None, Some("0"), Some("0.001"), Some("7.3"), Some("600"), Some("5000"), Some("90000")] {
        for days in [0u64, 1, 2, 100, 1825] {
            let mut g = r.new_game(1);
            for &who in ADVERSARIES {
                match start {
                    Some(v) => g.career.adversaries.insert(who.into(), Adversary { pressure: f(v), count: 4 }),
                    None => g.career.adversaries.remove(who),
                };
            }
            let mut by_day = g.clone();
            for _ in 0..days {
                decay_day(&r, &mut by_day);
            }
            gap_days(&r, &mut g, days);
            for &who in ADVERSARIES {
                assert_eq!(pressure(&g, who), pressure(&by_day, who), "{start:?} for {days} days");
                let n = count(&g, who);
                assert!(n == 0 || pressure(&g, who) >= mark(&r, who, n), "{who} keeps only what its pressure holds");
                assert!(n == 4 || pressure(&g, who) < mark(&r, who, n + 1), "{who} drops no entity its pressure holds");
            }
        }
    }
}

#[test]
fn an_adversary_stays_seen_once_it_has_arrived() {
    let r = rules();
    let seen = |g: &crate::state::GameState, who: &str| r.view(g).adversaries.iter().find(|a| a.id == who).unwrap().seen;
    let mut g = r.new_game(1);
    assert!(!seen(&g, "rivals"));
    g.career.adversaries.insert("rivals".into(), Adversary { pressure: f("100000"), count: 1 });
    assert!(seen(&g, "rivals"));
    // A day on, their arrival event has happened: it keeps them seen after they leave.
    r.advance(&mut g, 1);
    g.career.adversaries.remove("rivals");
    assert!(seen(&g, "rivals") && !seen(&g, "speculators"));
}

/// The done-when path: launching cargo brings funds in (more with more selling),
/// Disrupt Speculators drives one out, and once launches stop they drift away to 0.
#[test]
fn funds_arrive_with_launches_leave_by_disrupt_and_drift_away() {
    let r = rules();
    let mut g = r.new_game(7);
    assert_eq!(count(&g, SPECULATORS), 0);
    // Below the first mark nothing arrives, however long.
    crate::modules::attention::on_sale(&r, &mut g, f("300"));
    r.advance(&mut g, 60);
    assert_eq!(count(&g, SPECULATORS), 0, "no fund below the first mark");
    // Steady heavy selling: a fund comes, then more.
    let mut first = None;
    for day in 0..400 {
        crate::modules::attention::on_sale(&r, &mut g, f("40"));
        r.advance(&mut g, 1);
        if first.is_none() && count(&g, SPECULATORS) > 0 {
            first = Some(day);
        }
    }
    let n = count(&g, SPECULATORS);
    assert!(first.is_some() && n >= 2, "funds arrived (first on day {first:?}, {n} now)");
    assert!(g.run.activity.iter().any(|a| a.kind == "adversary_arrived" && a.id == SPECULATORS));
    assert!(g.run.events.contains_key("speculators_arrive"), "the first arrival keeps its popup");
    // Disrupt: one fund out per execution.
    crate::modules::demand::disrupt(&r, &mut g);
    assert_eq!(count(&g, SPECULATORS), n - 1);
    assert!(g.run.activity.iter().any(|a| a.kind == "adversary_driven_out"));
    // Launches stop: the pressure falls and the funds drift off (the module's day alone,
    // so no run ends on the way and the gap's trim plays no part).
    let mut drifted = 0;
    for _ in 0..3000 {
        let before = count(&g, SPECULATORS);
        let lines = g.run.activity.len();
        crate::modules::attention::day(&r, &mut g);
        if count(&g, SPECULATORS) < before {
            assert!(g.run.activity[lines..].iter().any(|a| a.kind == "adversary_left"), "a drift has its activity line");
            drifted += 1;
        }
        if count(&g, SPECULATORS) == 0 {
            break;
        }
    }
    assert_eq!(count(&g, SPECULATORS), 0, "back to 0 once launches stop");
    assert!(drifted > 0, "funds drifted away");
    // With no fund, no burst lands.
    let pools: Vec<_> = g.run.markets.values().map(|m| m.speculators).collect();
    let bursts = g.run.bursts;
    for m in g.run.markets.values_mut() {
        m.revenue = f("1000");
    }
    g.run.next_burst_day = g.run.day;
    crate::modules::demand::bursts(&r, &mut g);
    assert_eq!(g.run.bursts, bursts, "no burst with zero funds");
    assert!(g.run.markets.values().map(|m| m.speculators).zip(pools).all(|(a, b)| a <= b));
}

/// A burst lands its size times the fund count: the same draws with 3 funds put three
/// times 1 fund's speculators on the market.
#[test]
fn a_burst_scales_with_the_fund_count() {
    let r = rules();
    let landed = |funds: u32| {
        let mut g = r.new_game(5);
        g.career.adversaries.insert(SPECULATORS.into(), Adversary { pressure: f("1"), count: funds });
        for m in g.run.markets.values_mut() {
            m.revenue = f("1000");
            m.speculators = crate::fx::Fx::ZERO;
        }
        g.run.next_burst_day = g.run.day;
        crate::modules::demand::bursts(&r, &mut g);
        g.run.markets.values().map(|m| m.speculators).sum::<crate::fx::Fx>()
    };
    let one = landed(1);
    assert!(one > crate::fx::Fx::ZERO, "1 fund lands a burst");
    assert_eq!(landed(3), one.mul_int(3));
}
