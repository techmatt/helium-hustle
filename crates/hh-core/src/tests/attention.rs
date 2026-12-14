//! Adversaries as entities: the gap, staying seen, a speculator's life (arrival, drifting
//! away), bursts and their splash, and (310) how they weaken Promote.

use super::{f, rules};
use crate::modules::attention::{attention, count, decay_day, gap_days, mark, ADVERSARIES, ENTITIES, SPECULATORS};
use crate::state::Adversary;

/// The gap's Attention decay is its days one by one, each `gap_fade_slow` (1.6) times
/// slower than a played day's (358): 8 gap days leave what 5 played days do, to the
/// daily factor's rounding (well under 0.5% over a whole 8-year gap). The count drops to
/// the entities whose marks the Attention still reaches.
#[test]
fn the_gap_decays_attention_by_its_days_and_trims_the_count() {
    let r = rules();
    assert_eq!(r.p.attention.gap_fade_slow, f("1.6"), "the sums below take 8 gap days for 5 played");
    for start in [None, Some("0"), Some("0.001"), Some("7.3"), Some("600"), Some("5000"), Some("90000")] {
        for played in [0u64, 5, 10, 100, 1825] {
            let days = played * 8 / 5;
            let mut g = r.new_game(1);
            for &who in ADVERSARIES {
                match start {
                    Some(v) => g.career.adversaries.insert(who.into(), Adversary { attention: f(v), count: 4 }),
                    None => g.career.adversaries.remove(who),
                };
            }
            let mut by_day = g.clone();
            for _ in 0..played {
                decay_day(&r, &mut by_day);
            }
            gap_days(&r, &mut g, days);
            for &who in ADVERSARIES {
                let (a, b) = (attention(&g, who), attention(&by_day, who));
                let slack = b * f("0.005") + f("0.001");
                assert!((a - b).max(b - a) <= slack, "{start:?} for {days} gap days: {a:?} against {b:?} played");
            }
            for &who in ENTITIES {
                let n = count(&g, who);
                assert!(n == 0 || attention(&g, who) >= mark(&r, who, n), "{who} keeps only what its Attention holds");
                assert!(
                    n == 4 || attention(&g, who) < mark(&r, who, n + 1),
                    "{who} drops no entity its Attention holds"
                );
            }
        }
    }
}

#[test]
fn an_adversary_stays_seen_once_it_has_arrived() {
    let r = rules();
    let seen =
        |g: &crate::state::GameState, who: &str| r.view(g).adversaries.iter().find(|a| a.id == who).unwrap().seen;
    let mut g = r.new_game(1);
    assert!(!seen(&g, SPECULATORS));
    g.career.adversaries.insert(SPECULATORS.into(), Adversary { attention: f("100000"), count: 1 });
    assert!(seen(&g, SPECULATORS));
    // A day on, their arrival event has happened: it keeps them seen after they leave.
    r.advance(&mut g, 1);
    g.career.adversaries.remove(SPECULATORS);
    assert!(seen(&g, SPECULATORS));
    // ATLAS has no count: his card is the view's `atlas`, there once he is met.
    assert!(r.view(&g).atlas.is_none());
    g.career.flags.insert(crate::modules::attention::atlas::MET_FLAG.into());
    assert!(r.view(&g).atlas.is_some());
}

/// Credits worth `p` of speculator Attention, earned through the rules' credit path.
fn earn(r: &crate::rules::Rules, g: &mut crate::state::GameState, p: &str) {
    let credits = f(p) / r.p.attention.speculators.per_unit;
    crate::modules::attention::produce(r, g, "test", crate::modules::economy::CREDITS, credits);
}

/// Credits earned raise the Attention by `speculator_per_credit` each, from a command's
/// pay as from a launch's.
#[test]
fn credits_earned_raise_the_speculator_attention() {
    let r = rules();
    let mut g = r.new_game(3);
    crate::modules::attention::produce(&r, &mut g, "test", crate::modules::economy::CREDITS, f("100"));
    assert_eq!(attention(&g, SPECULATORS), f("100") * r.p.attention.speculators.per_unit);
    // Another resource draws nothing.
    crate::modules::attention::produce(&r, &mut g, "test", "titanium", f("100"));
    assert_eq!(attention(&g, SPECULATORS), f("100") * r.p.attention.speculators.per_unit);
}

/// The real credit paths: a launch's pay and a program's command output each raise
/// the Attention by what they paid × `speculator_per_credit`.
#[test]
fn launch_pay_and_command_credits_raise_the_attention() {
    let r = rules();
    let per = r.p.attention.speculators.per_unit;
    let mut g = r.start(9, Some(crate::scenario::scenario("speculator_crowd").unwrap()));
    g.career.adversaries.clear();
    r.apply(&mut g, &crate::Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    g.run.pads[0].cargo = f("100");
    let earned = g.run.stats.credits_earned;
    r.apply(&mut g, &crate::Action::Launch { pad: 0 }).unwrap();
    let pay = g.run.stats.credits_earned - earned;
    assert!(pay > crate::fx::Fx::ZERO);
    assert_eq!(attention(&g, SPECULATORS), pay * per, "a launch's pay");
    // A day of a program's Sell Cloud Compute, from no Attention (the day's decay first).
    let mut g = r.new_game(4);
    let line = crate::state::Entry::command("cloud_compute", 3);
    g.run.programs[0].entries = vec![line];
    r.advance(&mut g, 1);
    let made = g.run.stats.credits_earned;
    assert!(made > crate::fx::Fx::ZERO, "the program sold compute");
    assert_eq!(attention(&g, SPECULATORS), made * per, "a command's credits");
}

/// The done-when path: earning credits brings speculators in (more with more income),
/// and once income stops they drift away to 0.
#[test]
fn speculators_arrive_with_income_and_drift_away() {
    let r = rules();
    let mut g = r.new_game(7);
    assert_eq!(count(&g, SPECULATORS), 0);
    // Below the first mark nothing arrives, however long.
    earn(&r, &mut g, "300");
    r.advance(&mut g, 60);
    assert_eq!(count(&g, SPECULATORS), 0, "no speculator below the first mark");
    // Steady heavy income: a speculator comes, then more.
    let mut first = None;
    for day in 0..400 {
        earn(&r, &mut g, "40");
        r.advance(&mut g, 1);
        if first.is_none() && count(&g, SPECULATORS) > 0 {
            first = Some(day);
        }
    }
    let n = count(&g, SPECULATORS);
    assert!(first.is_some() && n >= 2, "speculators arrived (first on day {first:?}, {n} now)");
    assert!(g.run.activity.iter().any(|a| a.kind == "adversary_arrived" && a.id == SPECULATORS));
    assert!(g.run.events.contains_key("speculators_arrive"), "the first arrival keeps its popup");
    // Income stops: the Attention falls and the speculators drift off (the module's day
    // alone, so no run ends on the way and the gap's trim plays no part).
    let mut drifted = 0;
    for _ in 0..3000 {
        let before = count(&g, SPECULATORS);
        let lines = g.run.activity.len();
        crate::modules::attention::day(&r, &mut g);
        if count(&g, SPECULATORS) < before {
            assert!(
                g.run.activity[lines..].iter().any(|a| a.kind == "adversary_left"),
                "a drift has its activity line"
            );
            drifted += 1;
        }
        if count(&g, SPECULATORS) == 0 {
            break;
        }
    }
    assert_eq!(count(&g, SPECULATORS), 0, "back to 0 once income stops");
    assert!(drifted > 0, "speculators drifted away");
    // With no speculator, no burst lands.
    let pools: Vec<_> = g.run.markets.values().map(|m| m.speculators).collect();
    let bursts = g.run.bursts;
    for m in g.run.markets.values_mut() {
        m.revenue = f("1000");
    }
    g.run.burst_charge = crate::fx::Fx::from_int(g.run.burst_interval as i64);
    crate::modules::demand::bursts(&r, &mut g);
    assert_eq!(g.run.bursts, bursts, "no burst with zero speculators");
    assert!(g.run.markets.values().map(|m| m.speculators).zip(pools).all(|(a, b)| a <= b));
}

/// One burst on empty pools with `count` speculators (revenue on one good alone, so
/// it is the target), Nationalist optionally far past its rank-10 passive: the pools after.
fn burst_with(count: u32, nationalist_high: bool) -> (crate::state::GameState, Vec<(String, crate::fx::Fx)>) {
    let r = rules();
    let mut g = r.new_game(5);
    g.career.adversaries.insert(SPECULATORS.into(), Adversary { attention: f("1"), count });
    if nationalist_high {
        g.run.ideology.insert("nationalist".into(), f("100000"));
        assert!(crate::modules::ideology::passive_on(&r, &g, "nationalist"));
    }
    for m in g.run.markets.values_mut() {
        m.revenue = crate::fx::Fx::ZERO;
        m.speculators = crate::fx::Fx::ZERO;
    }
    g.run.markets.get_mut("he3").unwrap().revenue = f("1000");
    g.run.burst_charge = crate::fx::Fx::from_int(g.run.burst_interval as i64);
    crate::modules::demand::bursts(&r, &mut g);
    let pools = g.run.markets.iter().map(|(k, m)| (k.clone(), m.speculators)).collect();
    (g, pools)
}

/// The target gains the burst's full size × the count; each other good a splash of
/// `size × splash_scale(count) × u`, u drawn per good, so the others differ; the scale
/// grows with the count up to its cap.
#[test]
fn a_burst_lands_on_its_target_and_splashes_the_others() {
    let r = rules();
    let p = &r.p.demand;
    let target = |pools: &[(String, crate::fx::Fx)]| pools.iter().find(|(k, _)| k == "he3").unwrap().1;
    let (_, one) = burst_with(1, false);
    let (g, many) = burst_with(6, false);
    assert!(target(&one) > crate::fx::Fx::ZERO, "1 speculator lands a burst");
    assert_eq!(target(&many), target(&one).mul_int(6), "the target's gain scales with the count");
    let add = target(&many);
    let scale = crate::modules::demand::splash_scale(&r, 6);
    assert_eq!(scale, p.splash_max.min(p.splash_per_speculator.mul_int(6)));
    assert!(crate::modules::demand::splash_scale(&r, 1) < scale, "a bigger crowd splashes more");
    let others: Vec<_> = many.iter().filter(|(k, _)| k != "he3").map(|(_, v)| *v).collect();
    assert!(!others.is_empty());
    for &v in &others {
        let lo = add * scale * p.splash_share_min;
        let hi = add * scale * p.splash_share_max;
        // One rounding either side of the band.
        assert!(v >= lo.plus_steps(-2) && v <= hi.plus_steps(2), "splash {v} in {lo}..{hi}");
        assert!(v < add, "a splash is less than the target's gain");
    }
    assert!(others.windows(2).any(|w| w[0] != w[1]), "the splashed goods move by different amounts");
    let line = g.run.activity.iter().rev().find(|a| a.kind == "speculator_burst").unwrap();
    assert_eq!(line.amount, Some(add));
    assert_eq!(line.quantity, Some(others.iter().copied().sum()));
}

/// A high Nationalist rank doesn't stop a burst (Matt, 162: burst cancellation removed).
#[test]
fn a_high_nationalist_rank_does_not_stop_bursts() {
    let (g, pools) = burst_with(2, true);
    assert_eq!(g.run.bursts, 1);
    assert!(pools.iter().all(|(_, v)| *v > crate::fx::Fx::ZERO), "target and splash land");
    assert_eq!(burst_with(2, false).1, pools, "the rank changes nothing about the burst");
}

/// Each working Arbitrage Engine drains a flat amount from every pool a day,
/// splashed pools included.
#[test]
fn arbitrage_engines_drain_every_pool() {
    let r = rules();
    let (mut g, _) = burst_with(6, false);
    for m in g.run.markets.values_mut() {
        m.speculators = f("50");
    }
    let mut plain = g.clone();
    crate::modules::demand::update(&r, &mut plain);
    let engines = crate::state::Holding { owned: 2, active: 2, bonus: 0, free: 0, unpaid: 0, fracked: 0 };
    g.run.buildings.insert("arbitrage_engine".into(), engines);
    crate::modules::demand::update(&r, &mut g);
    let working = g.working("arbitrage_engine") as i64;
    assert_eq!(working, 2);
    for (k, m) in &g.run.markets {
        let without = plain.run.markets[k].speculators;
        assert_eq!(
            m.speculators,
            (without - r.p.demand.arbitrage_decay_per_engine.mul_int(working)).max(crate::fx::Fx::ZERO)
        );
    }
}

/// The done-when play-through (162): the `speculator_crowd` scenario, its pads on the
/// four goods and its program loading and launching them. When the first burst lands,
/// the target's demand loses the most and every other market loses some, by amounts
/// that differ. Demand is compared with the same game whose burst splashes nothing
/// and lands nothing (the pools zeroed the day it lands), so noise and saturation
/// cancel out.
#[test]
fn a_crowd_of_speculators_drops_the_target_and_splashes_the_others() {
    let r = rules();
    let mut g = r.start(9, Some(crate::scenario::scenario("speculator_crowd").unwrap()));
    assert_eq!(count(&g, SPECULATORS), 5);
    for (i, good) in ["he3", "titanium", "circuits", "propellant"].iter().enumerate() {
        let a = crate::Action::SetPadGood { pad: i as u32, good: Some(good.to_string()) };
        r.apply(&mut g, &a).unwrap();
    }
    let mut day = 0;
    while g.run.bursts == 0 {
        r.advance(&mut g, 1);
        day += 1;
        assert!(day < 400, "a burst lands within its interval");
    }
    let line = g.run.activity.iter().rev().find(|a| a.kind == "speculator_burst").unwrap().clone();
    assert!(count(&g, SPECULATORS) >= 4, "the crowd is still here");
    // Tomorrow's demand with the burst's pools, and without.
    let mut clean = g.clone();
    for m in clean.run.markets.values_mut() {
        m.speculators = crate::fx::Fx::ZERO;
    }
    r.advance(&mut g, 1);
    r.advance(&mut clean, 1);
    let drop: Vec<(String, crate::fx::Fx)> =
        g.run.markets.iter().map(|(k, m)| (k.clone(), clean.run.markets[k].demand - m.demand)).collect();
    let target = drop.iter().find(|(k, _)| *k == line.id).unwrap().1;
    let others: Vec<_> = drop.iter().filter(|(k, _)| *k != line.id).map(|(_, d)| *d).collect();
    assert!(target > f("0.1"), "the target market visibly drops: {drop:?}");
    assert!(others.iter().all(|&d| d > crate::fx::Fx::ZERO && d < target), "the others drop less: {drop:?}");
    assert!(others.windows(2).any(|w| w[0] != w[1]), "by varying amounts: {drop:?}");
}

/// 310: the speculators here weaken Promote (its term × 1 / (1 + weakening × count)),
/// Speculator Analysis softens that, and a market's clean demand (the read of what they
/// take) counts neither their take nor the weakening.
#[test]
fn speculators_weaken_promote_and_speculator_analysis_softens_it() {
    let r = rules();
    let w = r.p.demand.promote_speculator_weakening;
    assert!(w > crate::fx::Fx::ZERO);
    let mut g = r.new_game(3);
    assert_eq!(crate::modules::demand::promote_strength(&r, &g), f("1"), "none here: full strength");
    // Four speculators, held there (the Attention at the fourth's mark: no arrival, no drift).
    g.career.adversaries.insert(SPECULATORS.into(), Adversary { attention: mark(&r, SPECULATORS, 4), count: 4 });
    let weak = crate::modules::demand::promote_strength(&r, &g);
    assert_eq!(weak, f("1") / (f("1") + w.mul_int(4)));
    for m in g.run.markets.values_mut() {
        m.speculators = f("50");
        m.promote = f("0.3");
        m.saturation = crate::fx::Fx::ZERO;
    }
    let mut soft = g.clone();
    soft.run.research.insert("speculator_analysis".into());
    let softer = crate::modules::demand::promote_strength(&r, &soft);
    assert!(softer > weak && softer < f("1"), "Analysis softens it: {softer} vs {weak}");
    crate::modules::demand::update(&r, &mut g);
    crate::modules::demand::update(&r, &mut soft);
    assert_eq!(count(&g, SPECULATORS), 4);
    for (k, m) in &g.run.markets {
        assert!(soft.run.markets[k].demand > m.demand, "{k}: Promote wins back more with Analysis");
        assert!(m.clean > m.demand, "{k}: the clean demand has no take");
    }
}
