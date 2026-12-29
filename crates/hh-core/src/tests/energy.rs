//! Item 300 (Matt, 2026-12-08): energy as a price. The Smelter, Cryo Data Center
//! and Proving Grounds take energy for each copy, so Batteries bound how many; a project may
//! take up to `energy_per_day` energy a day, from set rates and excess production together.

use super::support::{buy, own};
use super::{f, rules, set, with_tech};
use crate::action::Action;
use crate::content::content;
use crate::modules::{economy, projects};
use crate::{Fx, GameState, Rules};

fn card_energy(r: &Rules, g: &GameState, id: &str) -> Option<Fx> {
    r.view(g).buildings.iter().find(|b| b.id == id).unwrap().cost.get("energy").copied()
}

#[test]
fn three_buildings_show_an_energy_price_that_grows_with_their_cost_scaling() {
    let r = rules();
    let mut g = r.new_game(1);
    // Prices round to whole units: 25 × 1.5 = 37.5 shows 38.
    for (id, first, second) in
        [("smelter", "25", "38"), ("superconductive_data_center", "100", "150"), ("proving_grounds", "100", "110")]
    {
        own(&mut g, id, 0);
        assert_eq!(card_energy(&r, &g, id), Some(f(first)), "{id}'s first copy");
        own(&mut g, id, 1);
        assert_eq!(card_energy(&r, &g, id), Some(f(second)), "{id}'s second copy");
    }
    // No other building's price changed: only these three and the Fusion Plant take energy.
    let priced: Vec<&str> =
        content().buildings.iter().filter(|b| b.cost.contains_key("energy")).map(|b| b.id.as_str()).collect();
    assert_eq!(priced, ["smelter", "proving_grounds", "superconductive_data_center", "fusion_plant"]);
}

#[test]
fn a_smelter_whose_energy_price_is_past_the_cap_waits_for_a_battery() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.research.insert("basic_blueprints".into());
    g.run.research.insert("advanced_blueprints".into());
    own(&mut g, "smelter", 4);
    // Storage for its 102 regolith (a Depot stores no energy).
    own(&mut g, "storage_depot", 2);
    let cap = economy::cap(&r, &g, "energy").unwrap();
    assert_eq!(cap, f("100"));
    // The fifth: 25 × 1.5^4 = 126.56, 127 energy, past the cap of 100.
    assert_eq!(card_energy(&r, &g, "smelter"), Some(f("127")));
    set(&mut g, "credits", "100000");
    set(&mut g, "regolith", "500");
    set(&mut g, "energy", "100");
    let err = r.apply(&mut g, &buy("smelter")).unwrap_err();
    assert!(err.contains("than storage holds"), "{err}");
    let v = r.view(&g);
    let card = v.buildings.iter().find(|b| b.id == "smelter").unwrap();
    assert_eq!((card.affordable, card.over_cap.as_slice()), (false, &["energy".to_string()][..]));
    // A Battery (50) lifts the cap to 150; with the energy on hand the fifth is bought, and
    // its price comes out of the stock.
    set(&mut g, "titanium", "20");
    r.apply(&mut g, &buy("battery")).unwrap();
    assert!(r.view(&g).buildings.iter().find(|b| b.id == "smelter").unwrap().over_cap.is_empty());
    set(&mut g, "energy", "150");
    r.apply(&mut g, &buy("smelter")).unwrap();
    assert_eq!(g.owned("smelter"), 5);
    assert_eq!(g.amount("energy"), f("23"));
}

#[test]
fn a_project_takes_at_most_its_cap_of_energy_a_day() {
    let r = rules();
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    let p = content().project("lunar_laser_uplink").unwrap();
    assert!(projects::unlocked(&r, &g, p));
    let (most, credits) = (r.p.projects.energy_per_day, r.p.projects.credits_per_day);
    assert_eq!(projects::max_rate(&r, &g, p, "energy"), most);
    let other = credits.mul_ratio(1, r.p.projects.other_divisor);
    assert_eq!(projects::max_rate(&r, &g, p, "circuits"), other, "other resources keep theirs");
    assert_eq!(projects::max_rate(&r, &g, p, "credits"), credits);
    let set_rate = |g: &mut GameState, rate: Fx| {
        r.apply(g, &Action::SetProjectRate { project: p.id.clone(), resource: "energy".into(), rate })
    };
    assert!(set_rate(&mut g, most + Fx::EPSILON).is_err());
    set_rate(&mut g, most).unwrap();
    let v = r.view(&g);
    assert_eq!(v.projects.iter().find(|x| x.id == p.id).unwrap().max_rates["energy"], most, "the slider's most");
}

/// 329 (322's deferred row): a resource at its cap whose surplus a project takes says so in
/// the view (`to_projects`), not as a plain rate; with excess sending off it is lost (`overflow`).
#[test]
fn a_capped_resource_feeding_a_project_reads_to_projects() {
    let r = rules();
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    own(&mut g, "solar_panel", 30);
    let cap = economy::cap(&r, &g, "energy").unwrap();
    g.run.resources.insert("energy".into(), cap);
    let energy = |g: &GameState| r.view(g).resources.into_iter().find(|x| x.id == "energy").unwrap();
    let v = energy(&g);
    assert!(v.to_projects > Fx::ZERO, "the surplus funds the Uplink: {v:?}");
    assert!(v.to_projects <= f("50"), "at most its daily limit");
    r.apply(&mut g, &Action::SetExcessFunding { on: false }).unwrap();
    let off = energy(&g);
    assert_eq!(off.to_projects, Fx::ZERO);
    assert!(off.overflow > Fx::ZERO, "lost at the cap instead");
}

/// The done-when's second bar: with excess sending on and energy at its cap, an open project
/// that costs energy gains at most 50 a day of it, and the Power Export Treaty sells only
/// what is left.
#[test]
fn excess_energy_funds_a_project_up_to_50_and_the_exchange_sells_the_rest() {
    let r = rules();
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    projects::mark_completed(&mut g, "power_exchange");
    let uplink = content().project("lunar_laser_uplink").unwrap();
    let cap = economy::cap(&r, &g, "energy").unwrap();
    let day = |g: &mut GameState, made: &str| {
        g.run.today = Default::default();
        g.run.resources.insert("energy".into(), cap + f(made));
        g.run.today.produced.insert("energy".into(), f(made));
        let credits = g.amount("credits");
        economy::clamp(&r, g);
        g.amount("credits") - credits
    };
    let paid = |g: &GameState| projects::progress(g, uplink).and_then(|m| m.get("energy")).copied().unwrap_or(Fx::ZERO);
    // Excess off: the Treaty sells all 120.
    r.apply(&mut g, &Action::SetExcessFunding { on: false }).unwrap();
    let all_sold = day(&mut g, "120");
    assert_eq!(paid(&g), Fx::ZERO);
    assert_eq!(g.amount("energy"), cap);
    // On: 50 to the Uplink, the Treaty sells 70 of it.
    r.apply(&mut g, &Action::SetExcessFunding { on: true }).unwrap();
    let sold = day(&mut g, "120");
    assert_eq!(paid(&g), f("50"), "at most 50 a day");
    assert_eq!(projects::excess_rate(&g, uplink, "energy"), f("50"));
    assert_eq!(g.amount("energy"), cap, "the stock stays at its cap");
    assert_eq!(g.run.today.overflow.get("energy"), None, "what the Treaty sold is not lost (489)");
    assert_eq!(sold * f("120"), all_sold * f("70"), "the Treaty sold 70 of 120");
    // Less over the cap than the limit: the project takes it all, nothing sells.
    assert_eq!(day(&mut g, "30"), Fx::ZERO);
    assert_eq!(paid(&g), f("80"));
    // A set rate shares the 50: a rate of 40 leaves room for 10 of the excess.
    r.apply(&mut g, &Action::SetProjectRate { project: uplink.id.clone(), resource: "energy".into(), rate: f("40") })
        .unwrap();
    day(&mut g, "120");
    assert_eq!(paid(&g), f("90"), "10 from the excess (the rate drains at step 8, not at the clamp)");
}

/// Projects drain (step 8) after buildings' upkeep (step 7): a set energy rate never takes the
/// energy today's upkeep needs, but it takes the stock that would have carried a short day.
#[test]
fn a_set_energy_rate_takes_only_what_upkeep_left_but_empties_the_buffer() {
    let r = rules();
    let mut base = with_tech(&r, &["lunar_laser_uplink_tech"]);
    base.run.research.insert("basic_blueprints".into());
    // Upkeep well past production: a stock of energy carries a day.
    own(&mut base, "smelter", 30);
    set(&mut base, "regolith", "500");
    set(&mut base, "energy", "100");
    let mut funded = base.clone();
    r.apply(
        &mut funded,
        &Action::SetProjectRate { project: "lunar_laser_uplink".into(), resource: "energy".into(), rate: f("50") },
    )
    .unwrap();
    let titanium = |g: &GameState| g.run.today.produced.get("titanium").copied().unwrap_or(Fx::ZERO);
    r.advance(&mut base, 1);
    r.advance(&mut funded, 1);
    assert_eq!(titanium(&funded), titanium(&base), "day 1: the buildings ran on the same energy");
    let uplink = content().project("lunar_laser_uplink").unwrap();
    let took = projects::progress(&funded, uplink).and_then(|m| m.get("energy")).copied().unwrap_or(Fx::ZERO);
    assert!(took > Fx::ZERO && took <= f("50"));
    assert_eq!(funded.amount("energy"), base.amount("energy") - took, "it took what upkeep left");
    r.advance(&mut base, 1);
    r.advance(&mut funded, 1);
    assert!(titanium(&funded) < titanium(&base), "day 2: short of the buffer the project took");
}
