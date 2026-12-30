//! Matt's Dec 5 building rulings (269): no switching off a building with no upkeep, Proving Grounds' growth, research's flat growth cut (Modular Construction, 350) and its floor,
//! and the Lava-Tube Vault.

use super::support::{buy, own};
use super::{f, rules, set, with_tech};
use crate::action::Action;
use crate::content::{content, BuildingEffect, ResearchEffect};
use crate::modules::economy;
use crate::state::Verb;
use crate::{Fx, Rules};

fn building(id: &str) -> &'static crate::content::Building {
    content().building(id).unwrap()
}

#[test]
fn a_building_with_no_upkeep_cant_be_switched_off() {
    let r = rules();
    let mut g = r.new_game(1);
    // A Solar Panel has no upkeep; a Data Center has.
    assert!(building("solar_panel").upkeep.is_empty() && !building("data_center").upkeep.is_empty());
    let off = |b: &str| Action::SetActive { building: b.into(), active: 0 };
    let e = r.apply(&mut g, &off("solar_panel")).unwrap_err();
    assert!(e.contains("no upkeep"), "{e}");
    assert_eq!(g.active("solar_panel"), 1);
    r.apply(&mut g, &Action::SetActive { building: "solar_panel".into(), active: 1 }).unwrap();
    r.apply(&mut g, &off("data_center")).unwrap();
    assert_eq!(g.active("data_center"), 0);
    // The card shows no toggle for it, and Run offers only switchable buildings.
    let v = r.view(&g);
    let card = |id: &str| v.buildings.iter().find(|b| b.id == id).unwrap();
    assert!(!card("solar_panel").pausable && card("data_center").pausable);
    let pv = crate::view::build(&r, &g);
    let pause = pv.verbs.iter().find(|x| x.verb == Verb::Run).unwrap();
    let targets = pause.targets.as_ref().unwrap();
    assert!(targets.iter().any(|c| c.value == "data_center"));
    assert!(!targets.iter().any(|c| c.value == "solar_panel"));
}

#[test]
fn proving_grounds_price_grows_by_a_tenth_per_copy() {
    let r = rules();
    let mut g = r.new_game(1);
    let b = building("proving_grounds");
    assert_eq!(b.cost_scaling, f("1.1"));
    let first = economy::price(&r, &g, b)["credits"];
    own(&mut g, "proving_grounds", 1);
    assert_eq!(economy::price(&r, &g, b)["credits"], (first * f("1.1")).round_whole());
    assert!(b.land > 0, "land stays its main cost");
}

/// Act 2 with Modular Construction done this run (350: the growth cut, research since).
fn with_growth_cut(r: &Rules) -> crate::GameState {
    let mut g = with_tech(r, &[]);
    g.run.research.insert("modular_construction".into());
    g
}

#[test]
fn modular_construction_takes_a_twentieth_off_each_building_it_reaches() {
    let r = rules();
    let g0 = with_tech(&r, &[]);
    let g = with_growth_cut(&r);
    for b in &content().buildings {
        let (before, after) = (economy::cost_step(&r, &g0, b), economy::cost_step(&r, &g, b));
        assert_eq!(before, b.cost_scaling, "{}: no cut without the research", b.id);
        let excepted = ["tachyon_condenser", "neodymium_mine", "dyson_foundry"].contains(&b.id.as_str());
        let reached = b.cost_scaling > f("1.1") && !excepted;
        let want = if reached { b.cost_scaling - f("0.05") } else { b.cost_scaling };
        assert_eq!(after, want, "{}", b.id);
    }
    // A Storage Depot's next price uses ×1.45 (the done-when's bar).
    let mut g = g;
    own(&mut g, "storage_depot", 2);
    let depot = building("storage_depot");
    let want = (depot.cost["credits"] * f("1.45") * f("1.45")).round_whole();
    assert_eq!(economy::price(&r, &g, depot)["credits"], want);
}

/// The Earth Tech view shows Overclocking at Industry row 2 (350; no add-on since 271), the
/// Vault's node at Aerospace row 6 (550; the Laser Uplink's at row 1), Earth Grid Expansion's at row 2 and the Mass Driver's at row 7 (513).
#[test]
fn the_earth_tech_view_shows_the_building_nodes() {
    let r = rules();
    let g = with_tech(&r, &[]);
    let v = r.view(&g).earth_tech.unwrap();
    let at = |track: &str, row: u32| {
        let t = v.tracks.iter().find(|t| t.id == track).unwrap();
        t.upgrades.iter().find(|u| u.row == row).map(|u| (u.id.to_string(), u.addon_effects.is_empty()))
    };
    let (id, no_addon) = at("industry", 2).unwrap();
    assert_eq!(id, "overclocking");
    assert!(no_addon);
    assert_eq!(at("space", 1).unwrap().0, "lunar_laser_uplink_tech");
    assert_eq!(at("space", 6).unwrap().0, "lava_tube_vaults");
    assert_eq!(at("space", 2).unwrap().0, "earth_grid_expansion_tech");
    assert_eq!(at("space", 7).unwrap().0, "mass_driver_tech");
    assert_eq!(at("space", 3).unwrap().0, "hornet_yards");
    assert_eq!(at("space", 4).unwrap().0, "momentum_tether_tech");
}

#[test]
fn the_floor_holds_a_cut_step_up() {
    // A config whose floor sits just under a Depot's cut step: the floor binds.
    let cfg = super::baseline_with(&[("economy", "building_growth_floor", serde_json::json!("1.46"))]);
    let r = Rules::new(&cfg).unwrap();
    let g = with_growth_cut(&r);
    assert_eq!(economy::unfloored_step(&r, &g, building("storage_depot")), f("1.45"));
    assert_eq!(economy::cost_step(&r, &g, building("storage_depot")), f("1.46"));
}

/// The ruling's check (Matt, Dec 5): with every research growth cut and every Cortex
/// building growth cut held at full rank at once (more than any one setup can hold), no
/// building the cuts reach comes down to the floor. Reaching it is a design bug to record,
/// not to fix by changing content.
#[test]
fn growth_floor_never_reached() {
    let r = rules();
    let c = content();
    let floor = r.p.economy.building_growth_floor;
    let mut cuts: Vec<(Fx, &[String])> = Vec::new();
    for e in c.research.iter().flat_map(|x| x.effects()) {
        if let ResearchEffect::BuildingGrowthCut { amount, except } = e {
            cuts.push((*amount, except));
        }
    }
    assert!(!cuts.is_empty(), "Modular Construction is in content");
    let mut m = Fx::ONE;
    for t in &c.cortex.effects {
        for term in t.effects.iter().filter(|x| x.key == "building_cost_growth_mult") {
            let node = t.talent.split('#').next().unwrap();
            let ranks = c.cortex.nodes.iter().find(|n| n.id == node).map_or(1, |n| n.ranks);
            m = m * (Fx::ONE + term.per_rank.mul_int(i64::from(ranks)));
        }
    }
    let mut hits = Vec::new();
    for b in c.buildings.iter().filter(|b| economy::growth_cut_applies(&r, b)) {
        let flat = cuts.iter().filter(|(_, ex)| !ex.contains(&b.id)).fold(Fx::ZERO, |s, (a, _)| s + *a);
        let step = economy::cut_step(b.cost_scaling - flat, m);
        if step <= floor {
            hits.push(format!("{} (×{} with every cut)", b.id, step));
        }
    }
    assert!(hits.is_empty(), "buildings at the growth floor under the full stack (a design bug): {hits:?}");
}

/// 577 (Matt): a Meditation Garden costs 400 credits and 60 regolith, ×1.5 a copy, and uses 2 energy
/// a day, so it switches off like any building with upkeep; only the working ones add to a Dream.
#[test]
fn a_garden_uses_energy_and_only_the_working_ones_help_a_dream() {
    let r = rules();
    let mut g = with_tech(&r, &["meditation_garden_build"]);
    let costs = |g: &crate::GameState| {
        let c = r.view(g).building("meditation_garden").unwrap().cost.clone();
        (c["credits"], c["regolith"])
    };
    assert_eq!(costs(&g), (f("400"), f("60")));
    own(&mut g, "meditation_garden", 1);
    assert_eq!(costs(&g), (f("600"), f("90")));
    own(&mut g, "meditation_garden", 4);
    let v = r.view(&g);
    let card = v.building("meditation_garden").unwrap();
    assert!(card.pausable);
    assert!(card.lines.iter().any(|l| l.kind == "upkeep" && l.resource == "energy" && l.math.value == f("2")));
    let pv = crate::view::build(&r, &g);
    let run = pv.verbs.iter().find(|x| x.verb == Verb::Run).unwrap();
    assert!(run.targets.as_ref().unwrap().iter().any(|c| c.value == "meditation_garden"));
    // Each working one: 0.5 × the Humanist rank's factor, on Dream's card and in the rule.
    let relief = |g: &crate::GameState| crate::modules::dream::relief(&r, g);
    let named = |g: &crate::GameState| {
        let v = r.view(g);
        let math = v.commands.iter().find(|c| c.id == "dream").unwrap().boredom_math.as_ref().unwrap().clone();
        assert_eq!(math.value, -relief(g));
        math.factors.into_iter().find(|x| x.label.contains("Meditation Garden")).map(|x| (x.label, x.value))
    };
    assert_eq!(named(&g), Some(("4 Meditation Gardens".into(), f("-2"))));
    let each = f("0.5") * crate::modules::ideology::tool_factor(&r, &g, "humanist");
    let all = relief(&g);
    r.apply(&mut g, &Action::SetActive { building: "meditation_garden".into(), active: 3 }).unwrap();
    assert_eq!(all - relief(&g), each);
    assert_eq!(named(&g), Some(("3 Meditation Gardens".into(), f("-1.5"))));
    // A shortage: 3 of 6 energy pays for one whole copy of three.
    for b in ["solar_panel", "data_center"] {
        own(&mut g, b, 0);
    }
    set(&mut g, "energy", "3");
    r.advance(&mut g, 1);
    assert_eq!(g.working("meditation_garden"), 1);
    assert_eq!(named(&g), Some(("1 Meditation Garden".into(), f("-0.5"))));
}

#[test]
fn the_vault_raises_every_cap_a_depot_does_many_times_over() {
    let r = rules();
    let vault = building("lava_tube_vault");
    assert_eq!(vault.land, 0);
    assert!(vault.upkeep.is_empty(), "no upkeep, so it can't be switched off");
    let depot = building("storage_depot");
    let stores = |b: &crate::content::Building| -> Vec<(String, Fx)> {
        b.effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::Store { resource, amount } => Some((resource.clone(), *amount)),
                _ => None,
            })
            .collect()
    };
    // Its `store_as` multiple, read back from its regolith (286: no longer the content number
    // typed here): every store the Depot's times it, and more than one Depot.
    let depot_regolith = stores(depot).iter().find(|(res, _)| res == "regolith").unwrap().1;
    let times = stores(vault).iter().find(|(res, _)| res == "regolith").unwrap().1 / depot_regolith;
    assert!(times > Fx::ONE, "a Vault holds more than a Depot: ×{times}");
    let want: Vec<(String, Fx)> = stores(depot).into_iter().map(|(res, a)| (res, a * times)).collect();
    assert_eq!(stores(vault), want);
    // Locked until its Earth Tech row is held.
    let g = with_tech(&r, &[]);
    assert!(!economy::unlocked(&g, vault));
    let mut g2 = with_tech(&r, &["lava_tube_vaults"]);
    assert!(economy::unlocked(&g2, vault));
    // Built, it raises the regolith cap by that many Depots' worth.
    own(&mut g2, "storage_depot", 8);
    let before = economy::cap(&r, &g2, "regolith").unwrap();
    for (res, amount) in &vault.cost {
        set(&mut g2, res, &amount.to_string());
    }
    // Its titanium needs the Depots' titanium room.
    let titanium = vault.cost.get("titanium").copied().unwrap_or(Fx::ZERO);
    assert!(titanium <= economy::cap(&r, &g2, "titanium").unwrap(), "eight Depots hold the Vault's titanium");
    r.apply(&mut g2, &buy("lava_tube_vault")).unwrap();
    let after = economy::cap(&r, &g2, "regolith").unwrap();
    let m = crate::modifiers::modifier(&r, &g2, economy::STORAGE_CAP_MULT);
    assert_eq!(after - before, depot_regolith * times * m);
    assert!(r.apply(&mut g2, &Action::SetActive { building: "lava_tube_vault".into(), active: 0 }).is_err());
}

/// 329 (322's deferred row): a locked building's card names what it needs, owned or not
/// (Foundation Grant's bonus copies said "Locked" with no why); an unlocked one names nothing.
#[test]
fn a_locked_building_names_its_requirement() {
    let r = rules();
    let mut g = with_tech(&r, &[]);
    let reason =
        |g: &crate::GameState, id: &str| r.view(g).buildings.iter().find(|b| b.id == id).unwrap().lock_reason.clone();
    assert_eq!(reason(&g, "solar_panel"), None);
    assert_eq!(reason(&g, "excavator"), None, "First Light is done");
    assert_eq!(reason(&g, "smelter").as_deref(), Some("Needs research: Basic Blueprints"));
    // 544: of two needs, the first still unmet.
    assert_eq!(reason(&g, "refinery").as_deref(), Some("Needs research: Basic Blueprints"));
    let mut taught = g.clone();
    taught.run.research.insert("basic_blueprints".into());
    assert_eq!(reason(&taught, "refinery").as_deref(), Some("Opens once 1.3 — First Shipment is done"));
    assert_eq!(reason(&g, "lava_tube_vault").as_deref(), Some("Needs Earth Tech: Lava-Tube Vault"));
    assert_eq!(reason(&g, "fuel_cell").as_deref(), Some("Needs Earth Tech: Fuel Cell Array"));
    own(&mut g, "smelter", 2);
    assert_eq!(reason(&g, "smelter").as_deref(), Some("Needs research: Basic Blueprints"));
    let g2 = with_tech(&r, &["lava_tube_vaults"]);
    assert_eq!(reason(&g2, "lava_tube_vault"), None);
}

/// 513: the Microwave Receiver is a project now and some rows left: a save that holds the building,
/// a Mass Driver with cargo and what the removed rows gave loads and plays on.
#[test]
fn a_save_holding_what_513_removed_loads_and_plays_on() {
    let r = rules();
    let mut g = with_tech(&r, &["mass_driver_tech"]);
    own(&mut g, "mass_driver", 3);
    g.run.driver.good = Some("he3".into());
    g.run.driver.cargo = f("63");
    let mut v: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
    v["run"]["buildings"]["microwave_receiver"] = v["run"]["buildings"]["mass_driver"].clone();
    v["career"]["projects"]["completions"]["earth_grid_expansion"] = 1.into();
    for row in ["electrochemistry_credits", "meditation_fund_discount", "ice_extractor_research"] {
        v["saga"]["timeline"]["earth_tech"]["reached"][row] = 0.into();
    }
    let mut old = crate::GameState::from_json(&v.to_string()).unwrap();
    for _ in 0..4 {
        r.view(&old);
        r.advance(&mut old, 100);
    }
    assert_eq!(old.run.driver.good.as_deref(), Some("he3"));
}
