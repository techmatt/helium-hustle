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

/// Ends a day of `g` with `made` energy past the cap, and gives the credits it earned.
fn day_past_the_cap(r: &Rules, g: &mut GameState, made: &str) -> Fx {
    let cap = economy::cap(r, g, "energy").unwrap();
    g.run.today = Default::default();
    g.run.resources.insert("energy".into(), cap + f(made));
    g.run.today.produced.insert("energy".into(), f(made));
    let credits = g.amount("credits");
    economy::clamp(r, g);
    assert_eq!(g.amount("energy"), cap, "the stock stays at its cap");
    g.amount("credits") - credits
}

fn energy_paid(g: &GameState, id: &str) -> Fx {
    let p = content().project(id).unwrap();
    projects::progress(g, p).and_then(|m| m.get("energy")).copied().unwrap_or(Fx::ZERO)
}

/// 613 (Matt): once the Power Export Treaty is completed, energy past the cap is sold before
/// projects take any, with the excess switch on or off and with a rate set or not. Before it,
/// an open project takes up to 50 a day of it, a set rate's part counted.
#[test]
fn the_treaty_sells_energy_past_its_cap_before_projects_get_any() {
    let r = rules();
    let uplink = content().project("lunar_laser_uplink").unwrap();
    let rate = |g: &mut GameState, n: &str| {
        let a = Action::SetProjectRate { project: uplink.id.clone(), resource: "energy".into(), rate: f(n) };
        r.apply(g, &a).unwrap();
    };
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    // No Treaty: the project takes its most a day, the rest is lost.
    assert_eq!(day_past_the_cap(&r, &mut g, "120"), Fx::ZERO);
    assert_eq!(energy_paid(&g, &uplink.id), f("50"), "at most 50 a day");
    assert_eq!(projects::excess_rate(&g, uplink, "energy"), f("50"));
    assert_eq!(g.run.today.overflow["energy"], f("70"));
    assert!(r.view(&g).excess_sales.is_empty());
    // A rate of 40 leaves room for 10 of the excess (the rate drains at step 8, not at the clamp).
    rate(&mut g, "40");
    day_past_the_cap(&r, &mut g, "120");
    assert_eq!(energy_paid(&g, &uplink.id), f("60"));
    rate(&mut g, "0");
    // The Treaty: all of it is sold, the switch on or off, a rate set or not.
    projects::mark_completed(&mut g, "power_exchange");
    let all = day_past_the_cap(&r, &mut g, "120");
    assert!(all > Fx::ZERO);
    assert_eq!(energy_paid(&g, &uplink.id), f("60"), "the project gets none");
    assert_eq!(projects::excess_rate(&g, uplink, "energy"), Fx::ZERO, "and its card says none");
    assert_eq!(g.run.today.overflow.get("energy"), None, "what the Treaty sold is not lost (489)");
    rate(&mut g, "40");
    assert_eq!(day_past_the_cap(&r, &mut g, "120"), all);
    r.apply(&mut g, &Action::SetExcessFunding { on: false }).unwrap();
    assert_eq!(day_past_the_cap(&r, &mut g, "120"), all);
    let sales = r.view(&g).excess_sales;
    assert_eq!(sales.iter().map(|x| (x.project, x.resource)).collect::<Vec<_>>(), [("Power Export Treaty", "Energy")]);
}

/// 613: with the Treaty completed a set rate still pays the project (the drain comes before the
/// clamp), the view marks the rest sold and none to projects, and with no rate "Done in" counts
/// no excess from the day before the Treaty.
#[test]
fn with_the_treaty_a_project_gets_only_its_set_rate() {
    let r = rules();
    let uplink = content().project("lunar_laser_uplink").unwrap();
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    own(&mut g, "solar_panel", 30);
    let cap = economy::cap(&r, &g, "energy").unwrap();
    g.run.resources.insert("energy".into(), cap);
    // All but the energy is paid.
    let paid: std::collections::BTreeMap<String, Fx> =
        uplink.costs.iter().filter(|(res, _)| *res != "energy").map(|(res, n)| (res.clone(), *n)).collect();
    g.career.projects.progress.insert(uplink.id.clone(), paid);
    r.advance(&mut g, 1);
    assert!(energy_paid(&g, &uplink.id) > Fx::ZERO && projects::days_to_done(&r, &g, uplink).is_some());
    projects::mark_completed(&mut g, "power_exchange");
    assert_eq!(projects::days_to_done(&r, &g, uplink), None, "yesterday's excess won't come again");
    let energy = |g: &GameState| r.view(g).resources.into_iter().find(|x| x.id == "energy").unwrap();
    let was = energy_paid(&g, &uplink.id);
    let v = energy(&g);
    assert!(v.sold > Fx::ZERO && v.to_projects == Fx::ZERO && v.overflow == Fx::ZERO, "{v:?}");
    r.advance(&mut g, 1);
    assert_eq!(energy_paid(&g, &uplink.id), was);
    r.apply(&mut g, &Action::SetProjectRate { project: uplink.id.clone(), resource: "energy".into(), rate: f("20") })
        .unwrap();
    let less = energy(&g);
    r.advance(&mut g, 1);
    assert_eq!(energy_paid(&g, &uplink.id), was + f("20"), "the project is paid first");
    assert_eq!(less.sold, v.sold - f("20"), "and the Treaty sells the rest");
    assert!(projects::days_to_done(&r, &g, uplink).is_some());
}

/// 613 (Matt): only the Treaty's own resource is kept from projects, and before it is completed
/// the excess may pay for the Treaty itself, which sells what is left that same day.
#[test]
fn excess_energy_may_pay_off_the_treaty_and_other_goods_still_fund_projects() {
    let r = rules();
    let mut g = with_tech(&r, &["lunar_laser_uplink_tech"]);
    let treaty = content().project("power_exchange").unwrap();
    super::set_rank(&r, &mut g, "nationalist", 5);
    r.advance(&mut g, 1);
    let costs = |res: &str| projects::cost(&r, &g, treaty, res);
    let (energy, all): (Fx, std::collections::BTreeMap<String, Fx>) =
        (costs("energy"), treaty.costs.keys().map(|res| (res.clone(), costs(res))).collect());
    let mut paid = all;
    paid.insert("energy".into(), energy - f("10"));
    g.career.projects.progress.insert(treaty.id.clone(), paid);
    assert!(projects::unlocked(&r, &g, treaty));
    assert!(day_past_the_cap(&r, &mut g, "120") > Fx::ZERO, "what is left sells");
    assert_eq!(projects::completions(&g, treaty), 1);
    // Titanium over its cap goes to projects as before.
    let grant = content().project("foundation_grant").unwrap();
    g.run.enabled_projects.insert(grant.id.clone());
    let cap = economy::cap(&r, &g, "titanium").unwrap();
    g.run.today = Default::default();
    g.run.resources.insert("titanium".into(), cap + f("5"));
    g.run.today.produced.insert("titanium".into(), f("5"));
    economy::clamp(&r, &mut g);
    assert_eq!(projects::excess_rate(&g, grant, "titanium"), f("5"));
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
