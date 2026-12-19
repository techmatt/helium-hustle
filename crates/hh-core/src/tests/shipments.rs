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
    assert_eq!(g.run.pads[0].cargo, f("5"));
    assert_eq!(g.amount("he3"), f("15"));
    // A full pad with fuel launches for base value × demand × cargo.
    g.run.pads[0].cargo = f("100");
    set(&mut g, "propellant", "25");
    set(&mut g, "energy", "70");
    let pay = crate::modules::shipments::payout(&r, &g, 0);
    let demand = g.run.markets["he3"].demand;
    assert_eq!(pay, f("10") * demand * f("100"));
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.amount("credits"), pay);
    assert_eq!(g.amount("propellant"), f("5"));
    // 405: a launch draws `energy_per_pad`.
    assert_eq!(g.amount("energy"), f("70") - r.p.shipments.energy_per_pad);
    let back = r.p.shipments.launch_cooldown;
    assert_eq!((g.run.stats.shipments, g.run.pads[0].cooldown), (1, back));
    assert!(g.run.markets["he3"].saturation >= f("0.1"));
    g.run.pads[0].cargo = f("100");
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
    g.run.pads[0].cargo = f("100");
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
    assert_eq!(g.run.pads[0].cargo, f("5"), "back: Load fills it again");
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
    crate::modules::shipments::load(&r, &mut g, None);
    assert_eq!((g.run.pads[0].cargo, g.amount("he3")), (Fx::ZERO, f("20")), "Load skips a No-cargo pad");
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    crate::modules::shipments::load(&r, &mut g, None);
    assert!(g.run.pads[0].cargo > Fx::ZERO);
    assert!(r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("energy".into()) }).is_err());
}

#[test]
fn a_save_from_before_no_cargo_keeps_its_pads_goods() {
    // An old save's pad: its good a bare string, as before No cargo.
    let mut old =
        serde_json::to_value(crate::state::Pad { good: None, paused: false, cargo: f("5"), cooldown: 2 }).unwrap();
    old["good"] = serde_json::json!("titanium");
    let pad: crate::state::Pad = serde_json::from_value(old).unwrap();
    assert_eq!(pad.good.as_deref(), Some("titanium"));
    let old_action = r#"{"type":"set_pad_good","pad":0,"good":"he3"}"#;
    let a: Action = serde_json::from_str(old_action).unwrap();
    assert_eq!(a, Action::SetPadGood { pad: 0, good: Some("he3".into()) });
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
    assert!(lo >= f("0.01") && hi <= f("1"), "{lo} {hi}");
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

/// Promote is a counter that can also lift a little (Matt, 191): its term (the good's own
/// and the coupling share) counts up to what speculators take plus
/// `promote_lift` of the background, and launch saturation comes off after that limit.
#[test]
fn promote_counters_speculators_and_lifts_a_fifth_of_the_background() {
    use crate::modules::demand;
    let r = rules();
    let p = &r.p.demand;
    assert_eq!(p.promote_lift, f("0.2"));
    let day = |g: &mut crate::GameState, set: &dyn Fn(&mut crate::state::Market)| {
        for (good, m) in g.run.markets.iter_mut() {
            (m.speculators, m.saturation, m.promote) = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
            if good == "he3" {
                set(m);
            }
        }
        demand::update(&r, g);
        let m = &g.run.markets["he3"];
        let background = p.base_demand + demand::noise(&r, m, g.run.day);
        (m.demand, background, demand::suppression(&r, m.speculators), m.saturation)
    };
    let clamp = |x: Fx| x.max(p.min_demand).min(p.max_demand);
    let mut g = r.new_game(1);
    // No speculators: however much is promoted, 20% over the background.
    let (d, bg, taken, _) = day(&mut g, &|m| m.promote = f("5"));
    assert_eq!(taken, Fx::ZERO);
    assert_eq!(d, clamp(bg + bg * p.promote_lift));
    // A small promote counts whole.
    let (d, bg, _, _) = day(&mut g, &|m| m.promote = f("0.031"));
    assert_eq!(d, clamp(bg + f("0.03")));
    // Speculators are countered in full, then the same lift.
    let (d, bg, taken, _) = day(&mut g, &|m| (m.speculators, m.promote) = (f("50"), f("5")));
    assert!(taken > f("0.2"));
    assert_eq!(d, clamp(bg + bg * p.promote_lift));
    // The player's own launch saturation is never offset: it comes off after the limit.
    let (d, bg, _, sat) = day(&mut g, &|m| (m.saturation, m.promote) = (f("0.3"), f("5")));
    assert!(sat > f("0.29"));
    assert_eq!(d, clamp(bg + bg * p.promote_lift - sat));
    // The coupling share of another good's promote is inside the same limit.
    let other = g.run.markets.keys().find(|k| *k != "he3").unwrap().clone();
    for m in g.run.markets.values_mut() {
        (m.speculators, m.saturation, m.promote) = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
    }
    g.run.markets.get_mut(&other).unwrap().promote = f("50");
    demand::update(&r, &mut g);
    let m = &g.run.markets["he3"];
    let bg = p.base_demand + demand::noise(&r, m, g.run.day);
    assert_eq!(m.demand, clamp(bg + bg * p.promote_lift));
}
