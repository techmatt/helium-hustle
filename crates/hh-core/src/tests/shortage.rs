//! Who is paid upkeep first on a short day (604, Matt; docs/rules/economy.md, *Daily resolution*):
//! `content/upkeep_order.json`'s rows, and that a base whose energy dipped climbs back by itself.
//! `Order::Passes` plays the rule before 604 for the same games.

use super::support::{assign, hold, near, own, program};
use super::{act_2_lines_open, f, rules, set};
use crate::content::content;
use crate::modules::atlas;
use crate::modules::economy::{self, Order, ORDER};
use crate::state::{AtlasEffect, Entry, Flow};
use crate::{Action, Fx, GameState, Rules};

/// Matt's base in his play of Dec 30, by his log's last snapshot. His talents made 88 energy of its
/// 10 Solar Panels; here 11 with Panel Efficiency do. Programs take 8 a day, as his did.
const MATTS: &[(&str, u32)] = &[
    ("solar_panel", 11),
    ("data_center", 7),
    ("excavator", 11),
    ("ice_extractor", 8),
    ("smelter", 3),
    ("refinery", 3),
    ("fabricator", 4),
    ("electrolysis", 4),
    ("launch_pad", 3),
    ("research_lab", 3),
    ("arbitrage_engine", 2),
    ("fuel_cell", 4),
    ("meditation_garden", 4),
    ("battery", 3),
    ("storage_depot", 6),
];

/// Matt's base with `changed` counts, no energy and no propellant, programs taking 2 energy a run
/// on `procs` processors. ATLAS has no effect.
fn base(r: &Rules, changed: &[(&str, u32)], procs: u32) -> GameState {
    let mut g = act_2_lines_open(r);
    g.run.buildings.clear();
    g.run.research.insert("panel_efficiency".into());
    g.career.atlas = Default::default();
    for (b, n) in MATTS.iter().chain(changed) {
        own(&mut g, b, *n);
    }
    program(r, &mut g, &[("cloud_compute", 1)]);
    let held = g.run.programs[0].processors;
    if held != procs {
        assign(r, &mut g, 0, procs);
    }
    for (res, v) in [("ice", "270"), ("regolith", "516"), ("titanium", "260"), ("he3", "200"), ("circuits", "1")] {
        set(&mut g, res, v);
    }
    set(&mut g, "energy", "0");
    set(&mut g, "propellant", "0");
    g
}

/// Days of `g` under `order` until every building is paid in full, `max` at most.
fn recovers(r: &Rules, g: &mut GameState, order: Order, max: u32) -> Option<u32> {
    ORDER.set(order);
    let day = (1..=max).find(|_| {
        r.advance(g, 1);
        set(g, "boredom", "0");
        short(g).is_empty()
    });
    ORDER.set(Order::Rows);
    day
}

/// The buildings short on the last day.
fn short(g: &GameState) -> Vec<&str> {
    g.run.today.shorts.keys().filter_map(|k| k.strip_prefix("building:")).collect()
}

/// A Grid disruption at its strongest and longest, just landed.
fn disrupt(g: &mut GameState) {
    let e = AtlasEffect { full: f("0.6"), peak: f("0.6"), left: 274, days: 274 };
    g.career.atlas.effects.insert(atlas::GRID_DISRUPTION.into(), e);
}

/// Energy made a day, the mean of the last `n / 2` of `n` more days under `order`. `ship`: programs
/// find the pads empty each morning, so Load Pads takes all the Helium-3 in stock.
fn made(r: &Rules, g: &mut GameState, order: Order, n: u32, ship: bool) -> Fx {
    ORDER.set(order);
    let mut sum = Fx::ZERO;
    for d in 0..n {
        if ship {
            g.run.pads.iter_mut().for_each(|p| p.cargo = Fx::ZERO);
        }
        r.advance(g, 1);
        set(g, "boredom", "0");
        if d >= n / 2 {
            sum += g.run.today.flows["energy"].values().fold(Fx::ZERO, |a, x| a + x.produced);
        }
    }
    ORDER.set(Order::Rows);
    sum.mul_ratio(1, i64::from(n - n / 2))
}

/// A base mostly on Fuel Cells: `panels` Solar Panels at 8 energy each, 12 of each part of the chain
/// but for the Ice Extractors its ice needs.
fn on_cells(r: &Rules, panels: u32, procs: u32) -> GameState {
    base(r, &[("solar_panel", panels), ("fuel_cell", 12), ("electrolysis", 12), ("ice_extractor", 24)], procs)
}

/// The done-when's first: from no energy and no propellant, every building is paid again at once.
/// Before 604 it stayed stuck, no propellant ever made.
#[test]
fn matts_base_climbs_back_by_itself() {
    let r = rules();
    let mut g = base(&r, &[], 4);
    assert_eq!(recovers(&r, &mut g.clone(), Order::Rows, 10), Some(1));
    assert_eq!(recovers(&r, &mut g, Order::Passes, 100), None);
    assert!(short(&g).contains(&"electrolysis") && short(&g).contains(&"fuel_cell"), "{:?}", short(&g));
    assert_eq!(g.amount("propellant"), Fx::ZERO);
}

/// A full Grid disruption: the propellant chain runs all through it, and every building is paid
/// again before it has quite gone.
#[test]
fn matts_base_goes_through_a_full_grid_disruption() {
    let r = rules();
    let mut g = base(&r, &[], 4);
    disrupt(&mut g);
    r.advance(&mut g, 1);
    assert!(!short(&g).contains(&"fuel_cell") && !short(&g).contains(&"electrolysis"), "{:?}", short(&g));
    let day = recovers(&r, &mut g, Order::Rows, 280);
    assert!(day.is_some_and(|d| d < 274), "{day:?}");
}

/// The Ice Extractor is paid last in its row: first, it would take what little energy there is every
/// day, its ice at the cap, and the Electrolysis Plants never run.
#[test]
fn a_base_on_fuel_cells_recovers_and_ice_first_would_lock_it() {
    let r = rules();
    let full = f("204"); // 3 panels' 24 and 12 Fuel Cells' 180.
    for grid in [false, true] {
        let mut g = on_cells(&r, 3, 4);
        if grid {
            disrupt(&mut g);
        }
        assert_eq!(made(&r, &mut g.clone(), Order::Rows, 40, false), full, "grid {grid}");
        assert!(made(&r, &mut g.clone(), Order::Passes, 40, false) <= f("24"), "grid {grid}");
        assert!(made(&r, &mut g, Order::IceFirst, 40, false) <= f("24"), "grid {grid}");
    }
    // From no ice either: the first day's energy all makes ice, and the chain grows from it.
    let mut g = on_cells(&r, 1, 3);
    set(&mut g, "ice", "0");
    assert_eq!(made(&r, &mut g, Order::Rows, 40, false), f("188"));
}

/// Where it does lock: programs take every unit the day starts with, on processors no unpaid Data
/// Center switches off (the Cortex's 3). One panel makes 8 energy; a unit left starts the cells.
#[test]
fn only_programs_that_take_all_the_energy_keep_the_cells_off() {
    let r = rules();
    let cells = |sims: u32| {
        let mut g = on_cells(&r, 1, 0);
        hold(&mut g, "logic-root", None);
        economy::refresh(&mut g);
        g.run.research.insert("liquid_cooling".into());
        let entries = vec![Entry::command("run_simulations", 1)];
        r.apply(&mut g, &Action::SetProgram { program: 1, entries }).unwrap();
        assign(&r, &mut g, 0, 1); // Cloud Compute, 2 energy.
        assign(&r, &mut g, 1, sims); // 3 energy a run.
        made(&r, &mut g, Order::Rows, 40, false)
    };
    assert_eq!((cells(1), cells(2)), (f("188"), f("8")));
}

/// The fewest Solar Panels (8 energy each, 4 a day to programs) a base with `changed` comes back with
/// under `order`: no energy, propellant, Helium-3 or regolith in stock. `ship`: programs load all the
/// Helium-3.
fn comes_back_from(r: &Rules, changed: &[(&str, u32)], order: Order, ship: bool) -> Option<u32> {
    (1..=12).find(|&panels| {
        let mut g = shipping(r, &[changed, &[("solar_panel", panels)]].concat(), ship);
        made(r, &mut g, order, 200, ship) > Fx::from_int(i64::from(panels) * 8 + 5)
    })
}

/// Matt's base with `changed`, nothing in stock, 2 processors on Load Pads for Helium-3 or on
/// Cloud Compute (4 energy a day either way).
fn shipping(r: &Rules, changed: &[(&str, u32)], ship: bool) -> GameState {
    let mut g = base(r, changed, 2);
    if ship {
        program(r, &mut g, &[("load_pads", 1)]);
        g.run.pads.iter_mut().for_each(|p| p.good = Some("he3".into()));
    }
    set(&mut g, "he3", "0");
    set(&mut g, "regolith", "0");
    g
}

/// Amendment #21721's two. A Fusion Plant living off the day's Refineries, and Regolith Electrolysis
/// off the day's Excavators, get a later row's output the day it is made.
#[test]
fn plants_fed_by_a_later_row_run_the_same_day() {
    let r = rules();
    let fusion = [("fuel_cell", 0), ("fusion_plant", 3)];
    let soil = [("electrolysis", 0), ("regolith_electrolysis", 4)];
    let all = |c, order| made(&r, &mut shipping(&r, c, true), order, 60, true);
    // The Fusion Plants run in full in both; the cells only with the rows (the 88 is the panels').
    assert_eq!((all(&fusion, Order::Rows), all(&fusion, Order::Passes)), (f("268"), f("268")));
    assert_eq!((all(&soil, Order::Rows), all(&soil, Order::Passes)), (f("148"), f("88")));
    // The fewest Solar Panels each comes back with, from empty stocks. The one loss to the rule before
    // 604: with no Helium-3 shipped, its Refineries, paid before the ice chain, save some up.
    let least = |c, order, ship| comes_back_from(&r, c, order, ship);
    assert_eq!((least(&fusion, Order::Rows, true), least(&fusion, Order::Passes, true)), (Some(9), Some(9)));
    assert_eq!((least(&fusion, Order::Rows, false), least(&fusion, Order::Passes, false)), (Some(10), Some(5)));
    assert_eq!((least(&soil, Order::Rows, true), least(&soil, Order::Passes, true)), (Some(6), None));
}

/// A day that can pay everyone in full plays as before 604, to the last unit, whatever the rows: here
/// the Fusion Plants' own energy is needed for it, and the rows alone would leave them off.
#[test]
fn a_day_with_enough_is_the_same_as_before() {
    let r = rules();
    let mut a = base(&r, &[("fuel_cell", 0), ("fusion_plant", 3), ("solar_panel", 10)], 4);
    set(&mut a, "he3", "0");
    let mut b = a.clone();
    assert_eq!(recovers(&r, &mut a, Order::Rows, 1), Some(1));
    assert_eq!(recovers(&r, &mut b, Order::Passes, 1), Some(1));
    assert_eq!(a, b);
}

/// A building paid in several goes ends on its exact totals, and one left short is noted once, with
/// its whole day's need, all it had and the fraction it ran at.
#[test]
fn goes_add_up() {
    let r = rules();
    // 24 energy, and the cells' 60: 28 to the chain, 28 to the Data Centers, 11 to the Excavators.
    let mut g = base(&r, &[("solar_panel", 3), ("launch_pad", 30)], 0);
    r.advance(&mut g, 1);
    let paid = |b: &str| g.run.today.flows["energy"][&format!("building:{b}")].consumed;
    let full = ["electrolysis", "ice_extractor", "data_center", "excavator"].map(paid);
    assert_eq!(full, [f("12"), f("16"), f("28"), f("11")]);
    assert!(near(paid("launch_pad"), f("17"), f("0.0002")));
    let s = &g.run.today.shorts["building:launch_pad"];
    assert_eq!((s.resource.as_str(), s.need, s.had), ("energy", f("120"), f("17")));
    assert!(near(s.ran, s.had / s.need, f("0.00001")), "{s:?}");
    assert_eq!(g.run.buildings["launch_pad"].unpaid, 26, "4 of 30 paid");
}

/// A row is settled before a higher one gets another try: the Launch Pads take the Excavators' row's
/// last energy, not the Regolith Electrolysis the Excavators have just fed.
#[test]
fn a_row_is_settled_before_a_higher_one_tries_again() {
    let r = rules();
    let mut g = bare(&r, &[("regolith_electrolysis", 1), ("excavator", 2), ("launch_pad", 3)]);
    set(&mut g, "energy", "12");
    r.advance(&mut g, 1);
    let paid = |b: &str| g.run.today.flows["energy"].get(&format!("building:{b}")).map_or(Fx::ZERO, |x| x.consumed);
    assert!(near(paid("launch_pad"), f("10"), f("0.0002")), "{}", paid("launch_pad"));
    assert!(paid("regolith_electrolysis") < f("0.001"));
}

/// One refused on a later try for another input than it lacked at first is short of that one: the
/// Regolith Electrolysis first finds no regolith, then has it and no energy.
#[test]
fn a_shortfall_names_what_stopped_the_last_try() {
    let r = rules();
    let mut g = bare(&r, &[("regolith_electrolysis", 1), ("data_center", 2), ("excavator", 4)]);
    set(&mut g, "energy", "12");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("energy"), Fx::ZERO);
    assert_eq!(g.run.today.shorts["building:regolith_electrolysis"].resource, "energy");
    assert_eq!(g.run.today.unmet.get("regolith"), None);
}

/// A base of `buildings` alone, nothing in stock, no program running.
fn bare(r: &Rules, buildings: &[(&str, u32)]) -> GameState {
    let mut g = act_2_lines_open(r);
    g.run.buildings.clear();
    g.career.atlas = Default::default();
    for (b, n) in buildings {
        own(&mut g, b, *n);
    }
    for res in ["energy", "regolith", "propellant", "ice"] {
        set(&mut g, res, "0");
    }
    program(r, &mut g, &[]);
    g
}

/// Energy's breakdown lists who uses it in the order they are paid, programs first, one that got none
/// in its place too; no other resource's rows are.
#[test]
fn energys_breakdown_lists_its_users_in_the_order_they_are_paid() {
    let r = rules();
    let mut g = base(&r, &[("fuel_cell", 0), ("solar_panel", 6)], 4);
    r.advance(&mut g, 1);
    // A program that bought energy some days ago still uses it today.
    let bought = Flow { produced: f("5"), consumed: Fx::ZERO };
    g.run.flow_average.entry("energy".into()).or_default().insert("program:0".into(), bought);
    let v = r.view(&g);
    let energy = v.breakdown.iter().find(|b| b.resource == "energy").unwrap();
    let users: Vec<&str> = energy.rows.iter().filter(|x| x.in_pay_order).map(|x| x.source.as_str()).collect();
    let mut order = vec!["program:0".to_string()];
    let paid = content().upkeep_order.iter().flat_map(|x| &x.buildings);
    order.extend(paid.filter(|b| g.active(b) > 0 && *b != "fuel_cell").map(|b| format!("building:{b}")));
    assert_eq!(users, order);
    assert!(energy.rows[..energy.rows.len() - users.len()].iter().all(|x| !x.in_pay_order), "they come last");
    let gardens = energy.rows.iter().find(|x| x.source == "building:meditation_garden").unwrap();
    assert_eq!(gardens.consumed, Fx::ZERO, "they got none and are listed");
    assert!(v.breakdown.iter().filter(|b| b.resource != "energy").all(|b| b.rows.iter().all(|x| !x.in_pay_order)));
}
