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
