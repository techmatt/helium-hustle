//! Shipments: pads, their cargo, launches, demand and the activity feed's shipments.

use super::support::{own, program};
use super::{f, rules, set};
use crate::modules::economy;
use crate::{Action, Fx};

/// 405: a pad launch draws `energy_per_pad` and needs it on hand. Launch Pads checks pad by
/// pad, so energy runs out partway and the pad left keeps its cargo; a manual launch of a
/// part-loaded pad draws the full amount.
#[test]
fn a_launch_draws_energy_and_launch_pads_stops_where_it_runs_out() {
    let r = rules();
    let per = r.p.shipments.energy_per_pad;
    assert!(per > Fx::ZERO, "the test needs a launch energy");
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 2);
    for pad in g.run.pads.iter_mut().take(2) {
        pad.good = Some("he3".into());
        pad.cargo = r.p.shipments.pad_cargo_capacity;
    }
    set(&mut g, "propellant", "100");
    // Enough for one launch and a bit: the first pad goes, the second waits with its cargo.
    let energy = per + f("25");
    set(&mut g, "energy", &energy.to_string());
    crate::modules::shipments::launch_full(&r, &mut g, None);
    assert_eq!(g.run.pads[0].cargo, Fx::ZERO, "the first launched");
    assert_eq!(g.run.pads[1].cargo, r.p.shipments.pad_cargo_capacity, "the second keeps its cargo");
    assert_eq!(g.amount("energy"), energy - per);
    assert!(!crate::modules::shipments::can_launch(&r, &g, 1), "short of energy");
    assert!(r.apply(&mut g, &Action::Launch { pad: 1 }).is_err());
    // A manual partial launch draws the full amount.
    g.run.pads[1].cargo = f("5");
    set(&mut g, "energy", &per.to_string());
    r.apply(&mut g, &Action::Launch { pad: 1 }).unwrap();
    assert_eq!(g.amount("energy"), Fx::ZERO);
}

#[test]
fn shipments_load_launch_pay_and_cool_down() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "solar_panel", 3);
    assert_eq!(g.run.pads.len(), 1);
    set(&mut g, "he3", "20");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    program(&r, &mut g, &[("load_pads", 1)]);
    r.advance(&mut g, 1);
    assert_eq!(g.run.pads[0].cargo, f("4"));
    assert_eq!(g.amount("he3"), f("16"));
    // A full pad with fuel launches for base value × demand × cargo.
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "25");
    set(&mut g, "energy", "70");
    let pay = crate::modules::shipments::payout(&r, &g, 0);
    let demand = g.run.markets["he3"].demand;
    assert_eq!(pay, f("21") * demand * r.p.shipments.pad_cargo_capacity);
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.amount("credits"), pay);
    assert_eq!(g.amount("propellant"), f("9"));
    // 405: a launch draws `energy_per_pad`.
    assert_eq!(g.amount("energy"), f("70") - r.p.shipments.energy_per_pad);
    let back = r.p.shipments.launch_cooldown;
    assert_eq!((g.run.stats.shipments, g.run.pads[0].cooldown), (1, back));
    let m = &g.run.markets["he3"];
    assert_eq!(m.level, r.p.demand.rest_level * r.p.demand.launch_level_mult, "the launch lowered its level");
    assert!(m.demand < demand, "at once");
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "25");
    assert!(r.apply(&mut g, &Action::Launch { pad: 0 }).is_err(), "returning");
}

/// 403: a launched pad is returning for `launch_cooldown` days: Load Pads leaves it empty, it
/// keeps its good, `idle pads` doesn't count it and `returning pads` does; on the day the timer
/// runs out it loads again.
#[test]
fn a_returning_pad_neither_loads_nor_counts_idle_until_back() {
    use crate::state::Reading;
    let r = rules();
    let read = |g: &crate::state::GameState, what: Reading| crate::modules::programs::reading(&r, g, &what);
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "solar_panel", 3);
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "25");
    set(&mut g, "energy", "100");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    let back = r.p.shipments.launch_cooldown;
    assert!(back > 1, "the test needs a timer of a few days");
    assert_eq!((g.run.pads[0].cooldown, g.run.pads[0].good.as_deref()), (back, Some("he3")), "keeps its good");
    assert_eq!(read(&g, Reading::IdlePads), Some(Fx::ZERO), "a returning pad is not idle");
    assert_eq!(read(&g, Reading::ReturningPads), Some(Fx::ONE));
    program(&r, &mut g, &[("load_pads", 1)]);
    // A manual launch between days loses no day: the next `back` ticks' Loads see it returning.
    for day in 0..back {
        set(&mut g, "he3", "50");
        r.advance(&mut g, 1);
        assert_eq!(g.run.pads[0].cargo, Fx::ZERO, "day {day}: returning, Load skips it");
    }
    assert_eq!(g.run.pads[0].cooldown, 0);
    assert_eq!(read(&g, Reading::ReturningPads), Some(Fx::ZERO));
    r.advance(&mut g, 1);
    assert_eq!(g.run.pads[0].cargo, f("4"), "back: Load fills it again");
}

/// 513 (Matt): one Load places one Load's cargo in all: the highest-priority good's pads first,
/// within a good the fullest that isn't full, ties in pad order, and what doesn't fit or whose
/// good has run out goes on to the next pad. `load pads <good>` keeps to that good's pads.
#[test]
fn one_load_fills_one_pad_and_passes_on_what_does_not_fit() {
    use crate::modules::shipments::{load, PadWork};
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 4);
    let cap = r.p.shipments.pad_cargo_capacity;
    let place = |g: &mut crate::state::GameState, pads: [(&str, Fx); 4]| {
        for (p, (good, cargo)) in g.run.pads.iter_mut().zip(pads) {
            p.good = Some(good.into());
            p.cargo = cargo;
        }
    };
    let cargo = |g: &crate::state::GameState| g.run.pads.iter().map(|p| p.cargo).collect::<Vec<_>>();
    let base = [("titanium", Fx::ZERO), ("he3", f("10")), ("he3", f("20")), ("he3", f("20"))];
    let first = |g: &mut crate::state::GameState, good: &str| {
        g.run.loading_priority.retain(|x| x != good);
        g.run.loading_priority.insert(0, good.into());
    };
    first(&mut g, "he3");
    place(&mut g, base);
    set(&mut g, "he3", "50");
    set(&mut g, "titanium", "50");
    // The fullest He-3 pad, the first of the two alike.
    load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [Fx::ZERO, f("10"), f("24"), f("20")]);
    // One short of full takes 1; the other 3 go on to the next fullest.
    g.run.pads[2].cargo = cap - Fx::ONE;
    load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [Fx::ZERO, f("10"), cap, f("23")]);
    // He-3 runs out after 1: the rest is Titanium's.
    set(&mut g, "he3", "1");
    load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [f("3"), f("10"), cap, f("24")]);
    // Titanium first, or named.
    place(&mut g, base);
    set(&mut g, "he3", "50");
    load(&r, &mut g, PadWork { good: Some("titanium"), above: None });
    assert_eq!(cargo(&g)[0], f("4"));
    first(&mut g, "titanium");
    load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [f("8"), f("10"), f("20"), f("20")]);
}

/// 513 (Matt's bar): two full-size pads and Shipping Efficiency: one processor on `load pads`
/// ships about 5 cargo a day, both pads cycling; a second Load line the same day loads 5 more.
#[test]
fn one_processor_on_load_pads_keeps_two_big_pads_cycling() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 2);
    own(&mut g, "storage_depot", 20);
    own(&mut g, "data_center", 3);
    g.run.research.insert("shipping_efficiency".into());
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    assert_eq!(cap, f("100"), "a new pad");
    for p in &mut g.run.pads {
        p.good = Some("he3".into());
    }
    let fill = |g: &mut crate::state::GameState| {
        for (res, n) in [("he3", "500"), ("propellant", "200"), ("energy", "200")] {
            set(g, res, n);
        }
        set(g, "boredom", "0");
    };
    // A second Load the same day: 5 more in all, never 5 a pad.
    let mut twice = g.clone();
    let all = |g: &crate::state::GameState| g.run.pads.iter().fold(Fx::ZERO, |a, p| a + p.cargo);
    fill(&mut twice);
    crate::modules::shipments::load(&r, &mut twice, Default::default());
    assert_eq!(all(&twice), f("5"));
    crate::modules::shipments::load(&r, &mut twice, Default::default());
    assert_eq!(all(&twice), f("10"));
    // One processor loads; the launches are by hand as a pad fills.
    program(&r, &mut g, &[("load_pads", 1)]);
    let days = 400;
    let mut shipped = [0u32; 2];
    for _ in 0..days {
        fill(&mut g);
        r.advance(&mut g, 1);
        for i in 0..2 {
            if g.run.pads[i].cargo >= cap {
                fill(&mut g);
                r.apply(&mut g, &Action::Launch { pad: i as u32 }).unwrap();
                shipped[i] += 1;
            }
        }
    }
    let a_day = cap.mul_int(i64::from(shipped[0] + shipped[1])) / Fx::from_int(days);
    assert!(a_day >= f("4.5") && a_day <= f("5"), "{a_day:?} a day, {shipped:?}");
    assert!(shipped[0].abs_diff(shipped[1]) <= 1, "both cycle: {shipped:?}");
}

#[test]
fn loading_tops_a_pad_up_partially_with_what_is_held() {
    // Loading is no purchase (commands.md): Load pays its full energy, then a pad takes
    // what cargo there is, short of a full load.
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "solar_panel", 3);
    set(&mut g, "he3", "2");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    program(&r, &mut g, &[("load_pads", 1)]);
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[0], Some(crate::state::LineOutcome::Ran));
    assert_eq!(g.run.pads[0].cargo, f("2"));
    assert_eq!(g.amount("he3"), Fx::ZERO);
}

#[test]
fn switching_a_loaded_pads_cargo_returns_all_of_it_past_the_cap() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    let (good, other) = ("he3", "titanium");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some(good.into()) }).unwrap();
    let cap = economy::cap(&r, &g, other).unwrap();
    // Room for all of it: back to the stockpile, nothing lost, no line.
    set(&mut g, good, "0");
    g.run.pads[0].cargo = f("5");
    let lines = g.run.activity.len();
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some(other.into()) }).unwrap();
    assert_eq!((g.amount(good), g.run.pads[0].cargo, g.run.pads[0].good.as_deref()), (f("5"), Fx::ZERO, Some(other)));
    assert_eq!(g.run.activity.len(), lines);
    // Two short of the cap: all 12 return, past the cap (267: an unload is a one-off
    // transfer), and it stays there through the day's clamp.
    g.run.pads[0].cargo = f("12");
    set(&mut g, other, &(cap - f("2")).to_string());
    let lines = g.run.activity.len();
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some(good.into()) }).unwrap();
    assert_eq!(g.amount(other), cap + f("10"));
    assert_eq!(g.run.activity.len(), lines, "nothing lost");
    assert_eq!(g.run.pads[0].cargo, Fx::ZERO);
    r.advance(&mut g, 1);
    assert!(g.amount(other) >= cap + f("10"));
    // Back to No cargo: the cargo returns the same way.
    g.run.pads[0].cargo = f("3");
    set(&mut g, good, "0");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: None }).unwrap();
    assert_eq!((g.amount(good), g.run.pads[0].cargo, g.run.pads[0].good.as_deref()), (f("3"), Fx::ZERO, None));
}

#[test]
fn a_new_pad_has_no_cargo_and_loads_nothing_until_one_is_picked() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "solar_panel", 10);
    set(&mut g, "he3", "20");
    assert_eq!(g.run.pads[0].good, None);
    let v = r.view(&g);
    assert_eq!(v.pads[0].good, None);
    crate::modules::shipments::load(&r, &mut g, Default::default());
    assert_eq!((g.run.pads[0].cargo, g.amount("he3")), (Fx::ZERO, f("20")), "Load skips a No-cargo pad");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    crate::modules::shipments::load(&r, &mut g, Default::default());
    assert!(g.run.pads[0].cargo > Fx::ZERO);
    assert!(r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("energy".into()) }).is_err());
}

#[test]
fn demand_stays_in_its_band_and_moves() {
    let r = rules();
    let mut g = r.new_game(7);
    let (mut lo, mut hi) = (Fx::MAX, Fx::MIN);
    for _ in 0..600 {
        r.advance(&mut g, 1);
        for m in g.run.markets.values() {
            lo = lo.min(m.demand);
            hi = hi.max(m.demand);
        }
    }
    assert!(lo >= r.p.demand.min_demand && hi <= r.p.demand.max_demand, "{lo} {hi}");
    assert!(hi - lo > f("0.3"), "noise and speculators move demand: {lo} {hi}");
}

#[test]
fn the_activity_feed_logs_shipments_and_quests_and_keeps_the_newest() {
    let r = rules();
    let a = &super::script_state(900).run.activity;
    assert!(a.iter().any(|x| x.kind == "quest" && x.id == "qpower_boot_sequence"));
    let ship = a.iter().find(|x| x.kind == "shipment").expect("a shipment by day 900");
    assert!(ship.amount.is_some_and(|v| v > Fx::ZERO) && ship.quantity.is_some());
    assert!(a.len() <= r.p.events.activity_kept);
    assert!(a.windows(2).all(|w| w[0].day <= w[1].day), "oldest first");
}

/// 644: a launch's pay carries the label of the demand it sells at, on the pad, the Mass Driver, the Markets
/// table and the feed's line: the market's with its speculators, or Big Launch's 125% for a full one.
/// The line's label moves no fingerprint, and a line without one still loads.
#[test]
fn a_launchs_pay_carries_its_demands_label() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "mass_driver", 1);
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    let pad = |g: &crate::GameState| {
        let p = r.view(g).pads.remove(0);
        (p.tier, p.tier_full)
    };
    assert_eq!(pad(&g), (None, None), "No cargo");
    assert_eq!(r.view(&g).mass_driver.unwrap().tier, None, "No cargo");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    assert_eq!(pad(&g), (None, Some("HIGH")), "nothing to pay yet: 50% is HIGH");
    for (demand, label) in
        [("0.249999", "LOW"), ("0.25", "MEDIUM"), ("0.499999", "MEDIUM"), ("0.5", "HIGH"), ("0.75", "VERY HIGH")]
    {
        // 30 speculators' cut is in `demand`; the demand before it is not what sells.
        let m = g.run.markets.get_mut("he3").unwrap();
        (m.demand, m.level, m.swing, m.speculators) = (f(demand), Fx::ONE, Fx::ONE, f("30"));
        g.run.pads[0].cargo = cap;
        g.run.pads[0].cooldown = 0;
        g.run.driver.good = Some("he3".into());
        set(&mut g, "propellant", "100");
        set(&mut g, "energy", "1000");
        assert_eq!(pad(&g), (Some(label), Some(label)), "{demand}");
        let v = r.view(&g);
        assert_eq!(v.mass_driver.as_ref().unwrap().tier, Some(label));
        let market = v.markets.iter().find(|m| m.good == "he3").unwrap();
        assert_eq!((market.tier, market.pay.tier), (label, "VERY HIGH"), "sold at, and before the speculators");
        assert!(market.demand.is_none(), "before Market Awareness");
        r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
        let line = g.run.activity.last().unwrap();
        assert_eq!((line.kind.as_str(), line.tier.as_deref()), ("shipment", Some(label)));
    }
    // Big Launch's price is the full launch's alone.
    g.run.top_price = true;
    g.run.markets.get_mut("he3").unwrap().demand = f("0.1");
    g.run.pads[0].cargo = f("5");
    assert_eq!(pad(&g), (Some("LOW"), Some("VERY HIGH")));
    g.run.pads[0].cargo = cap;
    assert_eq!(pad(&g), (Some("VERY HIGH"), Some("VERY HIGH")));
    g.run.pads[0].cooldown = 0;
    set(&mut g, "energy", "1000");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.run.activity.last().unwrap().tier.as_deref(), Some("VERY HIGH"));

    let mut plain = g.clone();
    plain.run.activity.iter_mut().for_each(|a| a.tier = None);
    assert_eq!(g.fingerprint(), plain.fingerprint(), "display only");
    assert_ne!(g.to_json(), plain.to_json());
    assert_eq!(crate::GameState::from_json(&plain.to_json()).unwrap(), plain, "a save from before it loads");
    assert_eq!(crate::GameState::from_json(&g.to_json()).unwrap(), g, "a save keeps it");
}

/// 644: each good's chart is its demand, and (650) its level, as each of the last `history_days` days ended,
/// launches by hand between days in, today last: bounded, as long as a young run, gone with the run, unseen
/// before Market Awareness, and no part of the fingerprint. Its bands start at the labels' own cutoffs.
#[test]
fn a_demand_chart_is_the_demand_of_its_last_days() {
    let r = rules();
    let days = r.p.demand.history_days;
    let mut g = r.new_game(3);
    own(&mut g, "launch_pad", 1);
    assert!(r.view(&g).markets.iter().all(|m| m.chart.is_none()), "before Market Awareness");
    g.run.research.insert("market_awareness".into());
    let (mut seen, mut levels): (Vec<Fx>, Vec<Fx>) = Default::default();
    for day in 0..days + 20 {
        if day % 25 == 7 {
            g.run.pads[0].good = Some("he3".into());
            (g.run.pads[0].cargo, g.run.pads[0].cooldown) = (f("5"), 0);
            set(&mut g, "propellant", "100");
            set(&mut g, "energy", "1000");
            r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
        }
        let v = r.view(&g);
        let m = v.markets.iter().find(|m| m.good == "he3").unwrap();
        let c = m.chart.as_ref().unwrap();
        seen.push(g.run.markets["he3"].demand);
        levels.push(g.run.markets["he3"].level);
        let want = &seen[seen.len().saturating_sub(days)..];
        assert_eq!(c.values, want, "day {day}");
        assert_eq!(c.levels, levels[levels.len().saturating_sub(days)..], "day {day}");
        assert_eq!((c.values.last(), c.days), (m.demand.as_ref(), days));
        for (i, b) in c.bands.iter().enumerate() {
            let at = |demand| crate::modules::demand::TIERS[crate::modules::demand::tier(&r, demand)];
            assert_eq!(at(b.from), b.tier);
            assert!(i == 0 || at(b.from - Fx::EPSILON) == c.bands[i - 1].tier, "{b:?}");
        }
        for (mark, best) in [(&c.high, want.iter().max()), (&c.low, want.iter().min())] {
            assert_eq!(Some(&mark.demand), best);
            assert_eq!(want.iter().rev().position(|x| Some(x) == best), Some(mark.days_ago), "the latest");
        }
        r.advance(&mut g, 1);
    }
    for history in [&g.run.demand_history, &g.run.level_history] {
        assert!(history.values().all(|x| x.len() == days - 1), "bounded");
    }
    let mut old = g.clone();
    old.run.demand_history.clear();
    old.run.level_history.clear();
    assert_eq!(g.fingerprint(), old.fingerprint(), "display only");
    assert_eq!(crate::GameState::from_json(&g.to_json()).unwrap(), g, "a save keeps it");
    // A save from before it draws from today on.
    let mut old = crate::GameState::from_json(&old.to_json()).unwrap();
    let length = |g: &crate::GameState| r.view(g).markets[0].chart.as_ref().unwrap().values.len();
    assert_eq!(length(&old), 1);
    r.advance(&mut old, 1);
    assert_eq!(length(&old), 2);
    crate::modules::career::retire(&r, &mut g, false);
    assert!(g.run.demand_history.is_empty() && g.run.level_history.is_empty(), "a new run starts its own");
}

/// 650: the chart's paler line steps down on a launch's day and up on a Promote's, by the level's own rule.
#[test]
fn a_demand_charts_level_steps_with_launches_and_promotes() {
    let r = rules();
    let p = &r.p.demand;
    let mut g = r.new_game(3);
    g.run.research.insert("market_awareness".into());
    let steps = |g: &crate::GameState| -> Vec<Fx> {
        let v = r.view(g);
        v.markets.iter().find(|m| m.good == "he3").unwrap().chart.as_ref().unwrap().levels.clone()
    };
    r.advance(&mut g, 1);
    crate::modules::demand::promote(&r, &mut g, "he3");
    r.advance(&mut g, 1);
    crate::modules::demand::on_launch(&r, &mut g, "he3", Fx::ONE);
    let x = steps(&g);
    assert_eq!(x.len(), 3);
    assert_eq!(x[0], p.rest_level);
    assert_eq!(x[1], p.rest_level + (p.promote_level_max - p.rest_level) * p.promote_gap_share);
    let drifted = x[1] + (p.rest_level - x[1]) * p.level_drift;
    assert_eq!(x[2], drifted * p.launch_level_mult);
}
