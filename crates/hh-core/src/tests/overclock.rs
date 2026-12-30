//! Overclock (577; docs/rules/commands.md, *Overclock*): one processor holds the limit, factories use
//! more materials and no more energy, a shortage takes the raised upkeep, the talent's share stays
//! with the runs made under it, and the card and the breakdown show it all.

use super::support::{execute, hold, own, program};
use super::{f, rules, set, with_tech};
use crate::modules::programs;
use crate::view::LineMath;
use crate::{Fx, GameState, Rules};

const MINING: &str = "overclock_mining";
const FACTORIES: &str = "overclock_factories";

/// Overclocking open, power for days, and nothing else built.
fn ready(r: &Rules) -> GameState {
    let mut g = with_tech(r, &["overclocking"]);
    g.run.buildings.clear();
    own(&mut g, "solar_panel", 40);
    own(&mut g, "data_center", 1);
    set(&mut g, "energy", "100");
    set(&mut g, "science", "1000");
    set(&mut g, "regolith", "1000");
    g
}

fn day(r: &Rules, g: &mut GameState) {
    set(g, "energy", "100");
    r.advance(g, 1);
}

/// What `building` made and used of `res` on the last day.
fn flow(g: &GameState, building: &str, res: &str) -> (Fx, Fx) {
    let x = g.run.today.flows.get(res).and_then(|m| m.get(&format!("building:{building}"))).copied();
    x.map_or((Fx::ZERO, Fx::ZERO), |x| (x.produced, x.consumed))
}

fn line(r: &Rules, g: &GameState, building: &str, kind: &str, res: &str) -> LineMath {
    let v = r.view(g);
    let b = v.building(building).unwrap();
    b.lines.iter().find(|l| l.kind == kind && l.resource == res).unwrap().math.clone()
}

/// Done-when: one processor running nothing but Overclock Mining reaches +30% and holds it, never
/// more; +50% with Overclock Boost.
#[test]
fn one_processor_holds_the_limit() {
    let r = rules();
    for (boost, limit) in [(false, "1.3"), (true, "1.5")] {
        let mut g = ready(&r);
        if boost {
            g.run.research.insert("overclock_boost".into());
        }
        program(&r, &mut g, &[(MINING, 1)]);
        g.run.programs[0].processors = 1;
        let mut held = false;
        for _ in 0..40 {
            day(&r, &mut g);
            let now = programs::overclock_factor(&r, &g, "extraction");
            assert!(now <= f(limit));
            assert!(!held || now == f(limit), "it holds the limit once there");
            held = now == f(limit);
        }
        assert!(held, "boost {boost}");
        assert_eq!(programs::overclock_factor(&r, &g, "processing"), Fx::ONE, "mining alone");
    }
}

/// Done-when: a Refinery's regolith rises by its output's share and its energy doesn't, on the
/// card and in the stock.
#[test]
fn factories_use_more_materials_and_no_more_energy() {
    let r = rules();
    let mut g = ready(&r);
    own(&mut g, "refinery", 2);
    set(&mut g, "he3", "0");
    let mut h = g.clone();
    for _ in 0..3 {
        execute(&r, &mut h, FACTORIES);
    }
    let up = programs::overclock_factor(&r, &h, "processing");
    assert_eq!(up, f("1.157625"));
    // The card: both lines × the overclock, by the command's name; the energy line plain.
    for (kind, res) in [("produces", "he3"), ("upkeep", "regolith")] {
        let (was, now) = (line(&r, &g, "refinery", kind, res), line(&r, &h, "refinery", kind, res));
        assert_eq!(now.value, was.value * up, "{kind} {res}");
        let named: Vec<_> = now.factors.iter().filter(|x| x.label == "Overclock Factories").collect();
        assert!(matches!(named[..], [x] if x.value == up && !x.add), "{:?}", now.factors);
    }
    let energy = |g: &GameState| line(&r, g, "refinery", "upkeep", "energy").value;
    assert_eq!(energy(&h), energy(&g));
    // The day: the same shares, and the stock falls by what the card says.
    let had = h.amount("regolith");
    let card = line(&r, &h, "refinery", "upkeep", "regolith").value.mul_int(2);
    day(&r, &mut g);
    day(&r, &mut h);
    assert_eq!(flow(&h, "refinery", "he3").0, flow(&g, "refinery", "he3").0 * up);
    assert_eq!(flow(&h, "refinery", "regolith").1, flow(&g, "refinery", "regolith").1 * up);
    assert_eq!(flow(&h, "refinery", "energy").1, flow(&g, "refinery", "energy").1);
    assert_eq!(had - h.amount("regolith"), card);
}

/// Extractors use no material: only their output rises. A building of another category (the Research
/// Lab, on Circuit Boards) keeps both.
#[test]
fn an_overclock_reaches_its_own_buildings_alone() {
    let r = rules();
    let mut g = ready(&r);
    for b in ["excavator", "smelter", "research_lab"] {
        own(&mut g, b, 1);
    }
    set(&mut g, "circuits", "50");
    let mut h = g.clone();
    execute(&r, &mut h, MINING);
    day(&r, &mut g);
    day(&r, &mut h);
    assert_eq!(flow(&h, "excavator", "regolith").0, flow(&g, "excavator", "regolith").0 * f("1.05"));
    for (b, res) in [("excavator", "energy"), ("smelter", "regolith"), ("research_lab", "circuits")] {
        assert_eq!(flow(&h, b, res), flow(&g, b, res), "{b} {res}");
    }
}

/// Short of a material, the building runs at the share of its raised need, as any shortage.
#[test]
fn a_shortage_takes_the_raised_upkeep() {
    let r = rules();
    let mut g = ready(&r);
    own(&mut g, "refinery", 1);
    for _ in 0..8 {
        execute(&r, &mut g, FACTORIES);
    }
    let need = line(&r, &g, "refinery", "upkeep", "regolith").value;
    let makes = line(&r, &g, "refinery", "produces", "he3").value;
    assert_eq!(need, f("6.5"));
    set(&mut g, "regolith", "3.25");
    set(&mut g, "he3", "0");
    day(&r, &mut g);
    let short = &g.run.today.shorts["building:refinery"];
    assert_eq!((short.resource.as_str(), short.need, short.ran), ("regolith", need, f("0.5")));
    assert_eq!(flow(&g, "refinery", "he3").0, makes * f("0.5"));
    assert_eq!(g.amount("regolith"), Fx::ZERO);
}

/// Done-when: with the talent three runs reach +30%. A run keeps the worth it was made with, and
/// both cards say 10% while the talent is held.
#[test]
fn the_talent_makes_each_run_worth_ten_percent() {
    let r = rules();
    let mut g = ready(&r);
    let says =
        |g: &GameState, id: &str| r.view(g).commands.iter().find(|c| c.id == id).unwrap().description.to_string();
    let limit = "Repeat uses multiply together, up to +30% (+50% with Overclock Boost).";
    assert_eq!(says(&g, MINING), format!("Your extractors put out 5% more for 10 days. {limit}"));
    let factories =
        |p: &str| format!("Your processing buildings make {p} more and use {p} more materials for 10 days. {limit}");
    assert_eq!(says(&g, FACTORIES), factories("5%"));
    execute(&r, &mut g, FACTORIES);
    hold(&mut g, "logistics-overclock", None);
    assert_eq!(says(&g, FACTORIES), factories("10%"));
    assert_eq!(programs::overclock_factor(&r, &g, "processing"), f("1.05"), "made before the talent");
    for want in ["1.1", "1.21", "1.3"] {
        execute(&r, &mut g, MINING);
        assert_eq!(programs::overclock_factor(&r, &g, "extraction"), f(want));
    }
    g.career.cortex.ranks.clear();
    assert_eq!(programs::overclock_factor(&r, &g, "extraction"), f("1.3"), "kept once the talent is dropped");
}

/// The breakdown's overclock notes on `res`: each one's name, multiplier and whether on its use.
fn notes(r: &Rules, g: &GameState, res: &str) -> Vec<(String, Fx, bool)> {
    let v = r.view(g);
    let b = v.breakdown.iter().find(|b| b.resource == res).unwrap();
    b.overclocks.iter().map(|o| (o.label.clone(), o.value, o.used)).collect()
}

/// Overclock Boost bought while paused raises the next day's limit, not what the breakdown says of
/// the day already played (585).
#[test]
fn a_limit_raised_while_paused_leaves_the_last_days_breakdown() {
    let r = rules();
    let mut g = ready(&r);
    own(&mut g, "refinery", 1);
    for _ in 0..8 {
        execute(&r, &mut g, FACTORIES);
    }
    day(&r, &mut g);
    let said = |g: &GameState| notes(&r, g, "regolith")[0].1;
    assert_eq!(said(&g), f("1.3"));
    g.run.research.insert("overclock_boost".into());
    assert_eq!(said(&g), f("1.3"), "the day played had the old limit");
    day(&r, &mut g);
    let now = said(&g);
    assert!(now > f("1.3"), "{now:?}");
    assert_eq!(flow(&g, "refinery", "regolith").1, f("5") * now);
}

/// The breakdown names the overclock behind the last day's flows, that run's last day too.
#[test]
fn the_breakdown_names_the_overclock_until_its_last_day() {
    let r = rules();
    let mut g = ready(&r);
    own(&mut g, "refinery", 1);
    let notes = |g: &GameState, res: &str| notes(&r, g, res);
    execute(&r, &mut g, FACTORIES);
    let name = || "Overclock Factories".to_string();
    for k in 1..=11 {
        day(&r, &mut g);
        let on = k <= 10;
        let want = |used: bool| if on { vec![(name(), f("1.05"), used)] } else { vec![] };
        assert_eq!(notes(&g, "regolith"), want(true), "day {k}");
        assert_eq!(notes(&g, "he3"), want(false), "day {k}");
        assert_eq!(notes(&g, "energy"), [], "day {k}");
        let used = flow(&g, "refinery", "regolith").1;
        assert_eq!(used, if on { f("5.25") } else { f("5") }, "day {k}");
    }
}
