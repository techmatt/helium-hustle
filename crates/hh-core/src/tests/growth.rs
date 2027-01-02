//! 550 (Matt, Dec 28): what makes the player and Earth stronger has no ceiling. The credits record,
//! the launches' share of shipyard output, the ships' prices and limits, and Orbital Drydock.

use super::support::nearly_paid;
use super::{f, reach_arrival, revealed, rules};
use crate::content::content;
use crate::modules::{income, projects, scouts, timeline};
use crate::{Fx, GameState};

const YARDS: &str = "orbital_drydock";

#[test]
fn the_credits_record_never_levels_off() {
    let r = rules();
    let mult = |credits: &str, waves: u32| {
        let bonus = timeline::wave_bonus(&r, waves);
        timeline::credit_mult_for(&r, &timeline::Record { value: f(credits), bonus, ..Default::default() })
    };
    for (credits, want) in [("0", "1"), ("950000", "1.263"), ("10000000", "2.315")] {
        assert_eq!(mult(credits, 0).round_to(f("0.001")), f(want), "{credits} credits");
    }
    // The wave bonus multiplies the effect, never the leading 1.
    assert_eq!(mult("0", 3), Fx::ONE);
    assert_eq!(mult("950000", 2) - Fx::ONE, (mult("950000", 0) - Fx::ONE) * f("1.2"));
}

/// The record counts credits before its own multiplier, so the same timeline again leaves it as
/// it was, though more credits were earned.
#[test]
fn the_same_timeline_twice_leaves_the_credits_record_equal() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let play = |g: &mut GameState| {
        for _ in 0..19 {
            income::produce(&r, g, "test", "credits", f("50000"));
        }
        reach_arrival(&r, g);
    };
    play(&mut g);
    let first = timeline::records(&r, &g).credits;
    let mult = timeline::credit_mult(&r, &g);
    assert_eq!((first.timeline, first.value), (1, f("950000")));
    assert!(mult > f("1.26"));
    play(&mut g);
    let [a, b] = [&g.saga.history[0], &g.saga.history[1]];
    assert_eq!(a.credits_base, b.credits_base);
    assert!(b.credits_earned > a.credits_earned, "the record paid more the second time");
    assert_eq!((timeline::records(&r, &g).credits, timeline::credit_mult(&r, &g)), (first, mult));
}

/// What a row with `fund_days` takes of credits a day for a copy at `price`: rounded up (667).
fn credits_a_day(r: &crate::Rules, p: &crate::content::Project, price: crate::Fx) -> crate::Fx {
    price.mul_ratio(1, i64::from(p.fund_days.unwrap())).round_up_to(r.p.projects.limit_step)
}

/// A ship costs its row's price (658) and takes that over its `fund_days` in credits a day,
/// rounded up; a heavy is three lights, at the same most a day. Of its good, and AEGIS's energy, it
/// takes what any project does (667).
#[test]
fn a_ships_most_a_day_follows_its_price() {
    let r = rules();
    let g = revealed(&r, 7);
    let c = content();
    let at = |id: &str, res: &str| {
        let p = c.project(id).unwrap();
        (projects::cost(&r, &g, p, res), projects::max_rate(&r, &g, p, res))
    };
    // (Off the rows, so a price moves no test.)
    let a_day = |id: &str| {
        let p = c.project(id).unwrap();
        credits_a_day(&r, p, p.costs["credits"])
    };
    let most = a_day("ship_tender");
    let goods = r.p.projects.goods_per_day;
    for (light, heavy, good) in [
        ("ship_tender", "ship_dreadnought", "titanium"),
        ("ship_hornet", "ship_ranger", "circuits"),
        ("ship_cutter", "ship_carrier", "propellant"),
    ] {
        let price = c.project(light).unwrap().costs["credits"];
        assert_eq!(at(light, "credits"), (price, most));
        assert_eq!(at(heavy, "credits"), (price.mul_int(3), most));
        assert_eq!(at(light, good).1, goods, "as any project's");
        assert_eq!(at(heavy, good).0, at(light, good).0.mul_int(3));
    }
    let (credits, energy) = (r.p.projects.credits_per_day, r.p.projects.energy_per_day);
    let aegis = ["credits", "energy", "he3"].map(|res| at("aegis", res).1);
    assert_eq!(aegis, [a_day("aegis"), energy, goods]);
    assert_eq!(at("science_institute_grant", "credits").1, credits, "every other project's as it was");
}

/// (667) Every limit is a multiple of the step, and no cost of a row with `fund_days` outlasts its
/// credits, however many copies are done: a late Orbital Drydock's goods take more than the usual
/// most a day.
#[test]
fn limits_are_round_and_a_rows_goods_keep_in_step_with_its_credits() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let (step, goods) = (r.p.projects.limit_step, r.p.projects.goods_per_day);
    let days = |cost: crate::Fx, rate: crate::Fx| (cost.steps() + rate.steps() - 1) / rate.steps();
    let mut raised = false;
    for n in 0..16 {
        g.career.projects.completions.insert(YARDS.into(), n);
        for p in &content().projects {
            let of = |res: &str| (projects::cost(&r, &g, p, res), projects::max_rate(&r, &g, p, res));
            let credits = of("credits");
            for res in p.costs.keys() {
                let (cost, most) = of(res);
                assert_eq!(most, most.round_up_to(step), "{} {res}: round", p.id);
                if p.fund_days.is_some() {
                    assert!(days(cost, most) <= days(credits.0, credits.1), "{} {res}: in step at copy {n}", p.id);
                }
            }
        }
        raised |= projects::max_rate(&r, &g, content().project(YARDS).unwrap(), "propellant") > goods;
    }
    assert!(raised, "a late copy's propellant would outlast its credits at the usual most");
}

/// Orbital Drydock (amendment #20176) is the timeline's, like the Science Institute Grant: copies
/// add up through its retirements and go with a fall, the grown price and any part payment too.
#[test]
fn orbital_drydock_copies_add_up_through_a_retirement_and_go_with_a_fall() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let p = content().project(YARDS).unwrap();
    assert!(!projects::unlocked(&r, &g, p), "not before Feed the Shipyards");
    g.career.flags.insert(scouts::LAUNCH_BONUS_FLAG.into());
    g.career.flags.insert(scouts::SEEN_FLAG.into());
    let next = |g: &GameState| (projects::cost(&r, g, p, "credits"), projects::max_rate(&r, g, p, "credits"));
    let line = |g: &GameState| {
        let v = r.view(g).swarm.into_inner().unwrap();
        v.production_mult_parts.iter().find(|x| x.label.starts_with("Orbital")).map(|x| (x.label.clone(), x.amount))
    };
    let price = p.costs["credits"];
    let growth = p.repeat.as_ref().unwrap().cost_growth;
    let third = (price * growth * growth, credits_a_day(&r, p, price * growth * growth));
    assert_eq!((next(&g), line(&g)), ((price, credits_a_day(&r, p, price)), None));
    let before = scouts::points_per_year(&r, &g);
    for n in 1..=2 {
        assert!(projects::unlocked(&r, &g, p));
        nearly_paid(&r, &mut g, YARDS);
        r.advance(&mut g, 1);
        assert_eq!(projects::completions(&g, p), n);
    }
    // Copies add: +10%, one line of its own; the most a day grows with the price.
    let two = Some(("Orbital Drydock ×2".to_string(), f("1.1")));
    assert_eq!((line(&g), next(&g)), (two.clone(), third));
    assert!(scouts::points_per_year(&r, &g) >= before * f("1.1"));
    g.career.projects.progress.insert(YARDS.into(), [("credits".to_string(), f("5000"))].into());
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!((line(&g), next(&g).0), (two, third.0), "through a retirement");
    assert!(projects::progress(&g, p).is_some());
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert_eq!((projects::completions(&g, p), line(&g), next(&g).0), (0, None, price), "a fall takes them");
    assert_eq!(projects::progress(&g, p), None, "and what was paid toward the next");
    assert!(projects::unlocked(&r, &g, p), "open again from the first day");
}

/// A Max rate stays the most a day as the price grows, and another set rate stays as it was, so a
/// copy left on Max is still paid in about `fund_days`.
#[test]
fn a_rate_left_at_max_rises_with_the_next_copys_price() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let p = content().project(YARDS).unwrap();
    g.career.flags.insert(scouts::LAUNCH_BONUS_FLAG.into());
    // Every rate at the most a day, then titanium's by hand.
    nearly_paid(&r, &mut g, YARDS);
    projects::set_rate(&r, &mut g, YARDS, "titanium", f("2")).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(projects::completions(&g, p), 1);
    let rate = |res: &str| g.run.project_rates[YARDS][res];
    let next = p.costs["credits"] * p.repeat.as_ref().unwrap().cost_growth;
    let most = credits_a_day(&r, p, next);
    assert_eq!((rate("credits"), rate("titanium")), (most, f("2")));
}
