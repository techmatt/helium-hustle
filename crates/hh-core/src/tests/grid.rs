//! Matt's Earth Tech grid (Dec 5; 271): the rows' buildings, projects, research and effects
//! do what their rows say (docs/rules/earth_tech_rows.md).

use super::support::{buy, own, retire};
use super::{f, rules, set, with_tech};
use crate::action::Action;
use crate::content::content;
use crate::modules::{career, dream, earth_tech, economy, projects, shipments};
use crate::{Fx, GameState, Rules};

fn m(r: &Rules, g: &GameState, key: &str) -> Fx {
    crate::modifiers::modifier(r, g, key)
}

/// Every resource of `b`'s price on hand, the caps lifted to hold it, and land to spare.
fn afford(g: &mut GameState, b: &str) {
    own(g, "storage_depot", 30);
    own(g, "battery", 15);
    set(g, "land", "200");
    for (res, amt) in &content().building(b).unwrap().cost {
        g.run.resources.insert(res.clone(), *amt);
    }
}

/// The done-when's bar: a Mass Driver, a Fusion Plant and a Regolith Electrolysis plant are
/// each locked until their row, then built.
#[test]
fn the_grids_three_buildings_open_with_their_rows_and_can_be_built() {
    let r = rules();
    for (node, b) in [
        ("mass_driver_tech", "mass_driver"),
        ("fusion_plant_tech", "fusion_plant"),
        ("regolith_electrolysis_tech", "regolith_electrolysis"),
    ] {
        let mut g0 = with_tech(&r, &[]);
        afford(&mut g0, b);
        assert!(r.apply(&mut g0, &buy(b)).is_err(), "{b}: locked before its row");
        let mut g = with_tech(&r, &[node]);
        afford(&mut g, b);
        r.apply(&mut g, &buy(b)).unwrap_or_else(|e| panic!("{b}: {e}"));
        assert_eq!(g.owned(b), 1, "{b}");
    }
}

/// The Fusion Plant: its price holds a lump of energy, the ignition, paid from the stock;
/// built, it burns Helium-3 for a lot of energy. Its numbers are its content row's (286:
/// the test no longer pins placeholder content numbers).
#[test]
fn a_fusion_plant_pays_energy_to_ignite_and_burns_helium_3_for_energy() {
    let r = rules();
    let b = content().building("fusion_plant").unwrap();
    let ignite = b.cost["energy"];
    let (output, burn) = (b.produces["energy"], b.upkeep["he3"]);
    assert!(ignite > output, "a lump of energy, more than a day's output: {ignite} against {output}");
    let mut g = with_tech(&r, &["fusion_plant_tech"]);
    afford(&mut g, "fusion_plant");
    let before = g.amount("energy");
    r.apply(&mut g, &buy("fusion_plant")).unwrap();
    assert_eq!(before - g.amount("energy"), ignite, "the ignition is paid in energy");
    // Twins, one with a plant: a day apart by its output and its Helium-3.
    let mut a = with_tech(&r, &["fusion_plant_tech"]);
    own(&mut a, "battery", 10);
    own(&mut a, "storage_depot", 5);
    set(&mut a, "energy", "0");
    set(&mut a, "he3", "10");
    let mut b2 = a.clone();
    own(&mut b2, "fusion_plant", 1);
    r.advance(&mut a, 1);
    r.advance(&mut b2, 1);
    assert_eq!(a.amount("he3") - b2.amount("he3"), burn, "its Helium-3 a day");
    assert_eq!(b2.amount("energy") - a.amount("energy"), output, "its energy a day");
}

/// Regolith Electrolysis: regolith and a lot of energy in, titanium and propellant out, a
/// day's worth as its content row says.
#[test]
fn a_regolith_electrolysis_plant_makes_titanium_and_propellant() {
    let r = rules();
    let row = content().building("regolith_electrolysis").unwrap();
    for res in ["titanium", "propellant"] {
        assert!(row.produces[res] > Fx::ZERO, "it makes {res}");
    }
    let mut a = with_tech(&r, &["regolith_electrolysis_tech"]);
    own(&mut a, "battery", 10);
    own(&mut a, "storage_depot", 5);
    for (res, v) in [("energy", "300"), ("regolith", "50"), ("titanium", "0"), ("propellant", "0")] {
        set(&mut a, res, v);
    }
    let mut b = a.clone();
    own(&mut b, "regolith_electrolysis", 1);
    r.advance(&mut a, 1);
    r.advance(&mut b, 1);
    let d = |res: &str| b.amount(res) - a.amount(res);
    assert_eq!((d("titanium"), d("propellant")), (row.produces["titanium"], row.produces["propellant"]));
    assert_eq!((d("regolith"), d("energy")), (-row.upkeep["regolith"], -row.upkeep["energy"]));
}

/// The Mass Driver: no pad, no propellant. Each segment loads cargo a day from its good's
/// stockpile; once full it launches when the energy on hand covers its pulse, paying as a
/// pad launch does and counting a full launch for the timeline.
#[test]
fn the_mass_driver_loads_by_segment_and_launches_on_an_energy_pulse() {
    let r = rules();
    let mut g = with_tech(&r, &["mass_driver_tech"]);
    assert!(r.apply(&mut g, &Action::SetMassDriverGood { good: Some("he3".into()) }).is_err(), "none built");
    own(&mut g, "mass_driver", 5);
    own(&mut g, "storage_depot", 10);
    own(&mut g, "battery", 6);
    // Set directly: this game's quest holds launches to its goods (the action checks it).
    g.run.driver.good = Some("he3".into());
    set(&mut g, "he3", "100");
    set(&mut g, "propellant", "50");
    r.advance(&mut g, 1);
    let per = r.p.shipments.load_per_execution.mul_int(5);
    assert_eq!(g.run.driver.cargo, per, "a free Load for each of five segments");
    assert!(g.amount("he3") <= f("100") - per + f("1"), "taken from the stockpile");
    // Full, short of the pulse: it waits.
    g.run.driver.cargo = r.p.shipments.driver_capacity;
    assert_eq!((r.p.shipments.driver_capacity, r.p.shipments.driver_energy), (f("200"), f("200")));
    let mut short = g.clone();
    set(&mut short, "energy", "0");
    // From 0, the day's own energy can't reach the pulse.
    r.advance(&mut short, 1);
    assert_eq!(short.run.driver.cargo, r.p.shipments.driver_capacity, "no pulse, no launch");
    // Energy past the cap doesn't count: with no Batteries the cap is under the pulse.
    let mut uncapped = g.clone();
    own(&mut uncapped, "battery", 0);
    set(&mut uncapped, "energy", "300");
    r.advance(&mut uncapped, 1);
    assert_eq!(uncapped.run.driver.cargo, r.p.shipments.driver_capacity, "the cap holds less than the pulse");
    // With the pulse on hand it launches: credits, a shipment, a full launch for the timeline.
    set(&mut g, "energy", "300");
    let (credits, shipped) = (g.amount("credits"), g.run.stats.shipments);
    let launches = g.saga.timeline.as_ref().unwrap().launches;
    let pay = shipments::pay(&r, &g, "he3", r.p.shipments.driver_capacity);
    r.advance(&mut g, 1);
    assert_eq!(g.run.stats.shipments, shipped + 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().launches, launches + Fx::ONE, "a full launch");
    // Paid at the day's demand (it moves a little before the launch reads it).
    let got = g.amount("credits") - credits;
    assert!(got > pay * f("0.9") && got < pay * f("1.1"), "paid as a pad launch: {pay:?} -> {got:?}");
    assert_eq!(g.amount("propellant"), f("50"), "no propellant");
    assert!(g.run.driver.cargo < r.p.shipments.driver_capacity);
    // 513: Shipping Efficiency and Heavy Lift reach a segment's Load as they do the command's.
    let mut h = with_tech(&r, &["mass_driver_tech", "heavy_lift"]);
    h.run.research.insert("shipping_efficiency".into());
    own(&mut h, "mass_driver", 2);
    h.run.driver.good = Some("he3".into());
    set(&mut h, "he3", "100");
    let lift = crate::modifiers::modifier(&r, &h, "cargo_capacity_mult");
    assert!(lift > Fx::ONE);
    let two = (f("5") * lift).mul_int(2);
    let d = r.view(&h).mass_driver.unwrap();
    assert_eq!((d.per_day, d.load_math.value, d.load_math.base), (two, two, r.p.shipments.load_per_execution));
    r.advance(&mut h, 1);
    assert_eq!(h.run.driver.cargo, two);
}

/// 513 (Matt): with no program a Mass Driver loads by itself; `set mass driver no cargo` stops
/// it and keeps what is aboard; given its good again it goes on from there, and another good
/// returns the cargo.
#[test]
fn no_cargo_stops_the_mass_driver_and_keeps_what_is_aboard() {
    use crate::state::{Entry, LineOutcome as O, Verb};
    let r = rules();
    let mut g = with_tech(&r, &["mass_driver_tech"]);
    // Past the quests that hold launches to one good.
    crate::tests::complete_chain_before(&mut g, "qartificial_cognition");
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    g.career.flags.insert(crate::modules::programs::IF_FLAG.into());
    own(&mut g, "mass_driver", 2);
    own(&mut g, "storage_depot", 5);
    let two = r.p.shipments.load_per_execution.mul_int(2);
    let day = |g: &mut GameState| {
        set(g, "he3", "100");
        r.advance(g, 1);
    };
    let good = |g: &mut GameState, x: &str| {
        r.apply(g, &Action::SetMassDriverGood { good: Some(x.into()) }).unwrap();
    };
    good(&mut g, "he3");
    day(&mut g);
    assert_eq!(g.run.driver.cargo, two, "two segments' Loads, no program");
    // The line stops it, once: then it is done.
    let line = Entry::new(crate::program_text::parse_op("set mass driver no cargo").unwrap());
    assert!(matches!(&line.op, crate::state::Op::Act { verb: Verb::SetMassDriver, target: Some(t), .. }
        if t == crate::modules::programs::NO_CARGO));
    assert_eq!(crate::program_text::inline_text(std::slice::from_ref(&line)), "set mass driver no cargo");
    crate::tests::support::put_ok(&r, &mut g, vec![line]);
    // (Programs run before the driver's day.)
    day(&mut g);
    assert_eq!(crate::tests::outcomes(&g)[0], Some(O::Ran));
    day(&mut g);
    assert_eq!(crate::tests::outcomes(&g)[0], Some(O::Done));
    assert_eq!(g.run.driver.cargo, two, "stopped, its cargo kept");
    let v = r.view(&g).mass_driver.unwrap();
    assert_eq!((v.good, v.aboard.as_deref()), (None, Some("he3")));
    // 516: why it doesn't launch: no storage for the pulse, or no segment working.
    assert_eq!((v.storage_short, v.idle), (true, false));
    let mut stored = g.clone();
    own(&mut stored, "battery", 6);
    stored.run.buildings.get_mut("mass_driver").unwrap().active = 0;
    let v = r.view(&stored).mass_driver.unwrap();
    assert_eq!((v.storage_short, v.idle), (false, true));
    // Full and powered, it still doesn't launch.
    let mut full = g.clone();
    own(&mut full, "battery", 6);
    full.run.driver.cargo = r.p.shipments.driver_capacity;
    set(&mut full, "energy", "300");
    let shipped = full.run.stats.shipments;
    day(&mut full);
    assert_eq!(full.run.stats.shipments, shipped);
    // Its good again: on from there.
    crate::tests::support::put_ok(&r, &mut g, Vec::new());
    good(&mut g, "he3");
    day(&mut g);
    assert_eq!(g.run.driver.cargo, two.mul_int(2));
    // Stopped, then another good: the cargo returns.
    r.apply(&mut g, &Action::SetMassDriverGood { good: None }).unwrap();
    let held = g.amount("he3");
    good(&mut g, "titanium");
    assert_eq!((g.amount("he3") - held, g.run.driver.cargo), (two.mul_int(2), Fx::ZERO));
    // A save made before 513 holds no `stopped`.
    let old = serde_json::from_str::<crate::state::Driver>(r#"{"good":"he3","cargo":"4"}"#).unwrap();
    assert!(!old.stopped);
}

/// 513 (Matt): Aerospace row 2 opens Buy Energy with no building at 30 credits for 20 energy; the
/// Microwave Receiver project makes it 40 for 40, and each figure says so.
#[test]
fn buy_energy_opens_at_aerospace_row_2_and_the_receiver_replaces_it() {
    let r = rules();
    let c = content().command("buy_energy").unwrap();
    let mut g = with_tech(&r, &[]);
    assert!(!crate::modules::programs::unlocked(&g, c));
    let p = content().project("microwave_receiver").unwrap();
    assert!(!projects::unlocked(&r, &g, p));
    g = with_tech(&r, &["earth_grid_expansion_tech"]);
    assert!(crate::modules::programs::unlocked(&g, c) && projects::unlocked(&r, &g, p));
    let flows = |g: &GameState| {
        let (cost, made) = crate::modules::programs::flows(&r, g, c);
        (cost["credits"], made["energy"])
    };
    assert_eq!(flows(&g), (f("30"), f("20")));
    // 521 (Matt): whatever an earlier run's peak energy, it costs and gives its content row's.
    g.career.peak_power = f("1234");
    assert_eq!(flows(&g), (f("30"), f("20")));
    // Its Cortex talent still applies, and the Receiver's card (516), then Stats' line once it is
    // done, name what it will pay.
    let mut peak = g.clone();
    super::support::hold(&mut peak, "logistics-buy", None);
    assert_eq!(flows(&peak), (f("30"), f("25")));
    let sentence = |g: &GameState| {
        let card = r.view(g).projects.into_iter().find(|x| x.id == p.id).unwrap();
        card.effects.iter().find_map(|x| x.sentence.clone()).unwrap()
    };
    assert_eq!(sentence(&g), "Replaces Buy Energy: 40 credits for 40 energy.");
    assert_eq!(sentence(&peak), "Replaces Buy Energy: 40 credits for 50 energy.");
    peak.career.projects.completions.insert(p.id.clone(), 1);
    assert_eq!(flows(&peak), (f("40"), f("50")));
    let live = super::support::rewards_told(&r.view(&peak));
    assert!(live.iter().any(|t| t.ends_with(": Replaces Buy Energy: 40 credits for 50 energy.")), "{live:?}");
    g.career.projects.completions.insert(p.id.clone(), 1);
    assert_eq!(flows(&g), (f("40"), f("40")));
    let v = r.view(&g);
    let math = &v.commands.iter().find(|x| x.id == "buy_energy").unwrap().flow_math;
    assert_eq!((math["energy"].base, math["energy"].value), (f("20"), f("40")));
    assert_eq!(
        (math["energy"].factors[0].label.as_str(), math["energy"].factors[0].value),
        ("Microwave Receiver", f("20"))
    );
    assert_eq!((math["credits"].base, math["credits"].factors[0].value), (f("30"), f("10")));
}

/// 513 (Matt): each Axiom node held gives one more talent point, named in the Cortex's view, and
/// it goes with the row.
#[test]
fn each_axiom_node_held_gives_a_talent_point() {
    let r = rules();
    let axioms: Vec<&str> = content()
        .earth_tech
        .iter()
        .filter(|t| t.effects.iter().any(|e| matches!(e, crate::content::TechEffect::Axiom { .. })))
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(axioms.len(), 5);
    let points = |g: &GameState| crate::modules::cortex::points(&r, g).earned;
    let none = points(&with_tech(&r, &[]));
    for n in 1..=axioms.len() {
        assert_eq!(points(&with_tech(&r, &axioms[..n])), none + n as u32, "{:?}", &axioms[..n]);
    }
    let mut g = with_tech(&r, &axioms);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    let cx = r.view(&g).cortex.unwrap();
    let names: Vec<&str> = cx.earth_tech_points.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, axioms.iter().map(|id| content().earth_tech_name(id)).collect::<Vec<_>>());
    assert!(cx.earth_tech_points.iter().all(|x| x.points == 1));
}

/// 513 (Matt): Momentum Tether halves a pad launch's energy with its propellant, and Rapid
/// Cycling a pad's days away.
#[test]
fn the_launch_research_cuts_energy_and_the_return() {
    let r = rules();
    let mut g = with_tech(&r, &[]);
    let read = |g: &GameState| (shipments::fuel(&r, g), shipments::launch_energy(&r, g), shipments::return_days(&r, g));
    let (fuel, energy, days) = read(&g);
    assert_eq!((fuel, days), (f("16"), 20));
    g.run.research.insert("momentum_tether".into());
    assert_eq!(read(&g), (fuel * f("0.5"), energy * f("0.5"), 20));
    g.run.research.insert("rapid_cycling".into());
    assert_eq!(read(&g).2, 10);
    own(&mut g, "launch_pad", 1);
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = shipments::pad_capacity(&r, &g);
    set(&mut g, "propellant", "50");
    set(&mut g, "energy", "100");
    let held = g.amount("energy");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!((g.run.pads[0].cooldown, held - g.amount("energy")), (10, energy * f("0.5")));
    let v = r.view(&g);
    assert_eq!((v.pad_math.returns.base, v.pad_math.returns.value), (f("20"), f("10")));
    assert_eq!(v.pad_math.energy.value, energy * f("0.5"));
}

/// 550 (Matt): Rapid Cycling halves a Mass Driver launch's energy too: what it draws, what its card
/// says and what it must have on hand. Momentum Tether, a pad launch's, leaves it.
#[test]
fn rapid_cycling_halves_the_mass_drivers_energy() {
    let r = rules();
    let mut g = with_tech(&r, &["mass_driver_tech"]);
    own(&mut g, "mass_driver", 1);
    own(&mut g, "battery", 6);
    g.run.driver.good = Some("he3".into());
    g.run.driver.cargo = r.p.shipments.driver_capacity;
    g.run.research.insert("momentum_tether".into());
    let full = r.p.shipments.driver_energy;
    assert_eq!(shipments::driver_energy(&r, &g), full);
    // Between half the pulse and all of it: it waits, and with Rapid Cycling it goes.
    set(&mut g, "energy", "120");
    let mut fast = g.clone();
    fast.run.research.insert("rapid_cycling".into());
    r.advance(&mut g, 1);
    assert_eq!(g.run.driver.cargo, r.p.shipments.driver_capacity, "short of 200");
    let d = r.view(&fast).mass_driver.unwrap();
    assert_eq!((d.energy, d.energy_math.base, d.energy_math.value, d.powered), (f("100"), full, f("100"), true));
    // 552: the building's card names what halved it, as the pads' panel does.
    let card = r.view(&fast).buildings.iter().find(|b| b.id == "mass_driver").unwrap().effects.clone();
    let line = card.iter().find(|x| x.target == "Each launch").unwrap().items.iter().find(|x| x.math.is_some());
    let math = line.unwrap().math.as_ref().unwrap();
    assert_eq!((math.base, math.value, math.factors[0].label.as_str()), (-full, f("-100"), "Rapid Cycling"));
    let shipped = fast.run.stats.shipments;
    r.advance(&mut fast, 1);
    assert_eq!(fast.run.stats.shipments, shipped + 1);
    // The day's own upkeep aside, 100.
    assert_eq!(fast.run.today.consumed["energy"] - g.run.today.consumed["energy"], f("100"));
}

/// 290: selling the last Mass Driver segment returns the cargo aboard to its good's
/// stockpile, past the cap if need be; selling one of two keeps it aboard.
#[test]
fn selling_the_last_mass_driver_segment_returns_its_cargo() {
    let r = rules();
    let mut g = with_tech(&r, &["mass_driver_tech"]);
    own(&mut g, "mass_driver", 2);
    g.run.driver.good = Some("he3".into());
    g.run.driver.cargo = f("40");
    let cap = crate::modules::economy::cap(&r, &g, "he3").unwrap();
    g.run.resources.insert("he3".into(), cap);
    let before = g.clone();
    let sell = |g: &mut GameState| r.apply(g, &Action::Sell { building: "mass_driver".into() }).unwrap();
    sell(&mut g);
    assert_eq!((g.run.driver.cargo, g.amount("he3")), (f("40"), cap), "one segment left: still aboard");
    sell(&mut g);
    assert_eq!(g.run.driver.cargo, Fx::ZERO);
    assert_eq!(g.amount("he3"), cap + f("40"), "returned past the cap");
    assert_eq!(g.run.today.flows["he3"]["mass_driver"].produced, f("40"), "in the day's breakdown (450)");
    // A change of good returns it the same way.
    let mut g = before;
    r.apply(&mut g, &Action::SetMassDriverGood { good: Some("titanium".into()) }).unwrap();
    assert_eq!(g.amount("he3"), cap + f("40"));
    assert_eq!(g.run.today.flows["he3"]["mass_driver"].produced, f("40"));
}

/// Society row 1 (row 2 until 289's swap with the Meditation Garden) opens Artificial
/// Cognition's project (its unlock moved from the quest), the node's name shows from the
/// start, and the quest points to it.
#[test]
fn artificial_cognition_opens_from_society_row_1() {
    let r = rules();
    let c = content();
    let p = c.project("artificial_cognition").unwrap();
    let g = with_tech(&r, &[]);
    assert!(!projects::unlocked(&r, &g, p), "not before the row");
    let g2 = with_tech(&r, &["artificial_cognition_tech"]);
    assert!(projects::unlocked(&r, &g2, p));
    let row = c.earth_tech("artificial_cognition_tech").unwrap();
    assert_eq!((row.track.as_str(), row.row, row.shown), ("society", 1, true));
    let et = r.view(&g).earth_tech.unwrap();
    let u = et.tracks.iter().flat_map(|t| &t.upgrades).find(|u| u.id == "artificial_cognition_tech").unwrap();
    assert!(u.known && !u.reached, "named from the start");
    assert!(c.event("qartificial_cognition").unwrap().goal.contains("Earth Tech"));
}

/// The rows' smaller effects, each on its one rule.
#[test]
fn the_grids_rows_do_what_they_say() {
    let r = rules();
    let g0 = with_tech(&r, &[]);
    // Meditation Garden: each adds its row's amount to every Dream's relief.
    let each = content()
        .building("meditation_garden")
        .unwrap()
        .effects
        .iter()
        .find_map(|e| match e {
            crate::content::BuildingEffect::DreamRelief { amount } => Some(*amount),
            _ => None,
        })
        .unwrap();
    assert!(each > Fx::ZERO);
    let mut g = with_tech(&r, &["meditation_garden_build"]);
    let base = dream::relief(&r, &g);
    own(&mut g, "meditation_garden", 3);
    assert_eq!(
        dream::relief(&r, &g) - base,
        each.mul_int(3) * crate::modules::ideology::tool_factor(&r, &g, "humanist")
    );
    // Retirement gaps −40%: the gap's days × 0.6.
    let g = with_tech(&r, &["shorter_retirements"]);
    assert_eq!(career::gap_len(&r, &g), r.p.career.gap_days * 6 / 10);
    // Creative Frenzy (Fringe row 7, plain again since 295): all science made +25% only while
    // boredom is above 75% of its cap.
    let mut g = with_tech(&r, &["creative_frenzy"]);
    let cap = crate::modules::boredom::cap_value(&r, &g);
    g.run.resources.insert("boredom".into(), cap * f("0.7"));
    assert_eq!(m(&r, &g, "science_output_mult"), m(&r, &g0, "science_output_mult"));
    g.run.resources.insert("boredom".into(), cap * f("0.8"));
    assert_eq!(m(&r, &g, "science_output_mult"), m(&r, &g0, "science_output_mult") * f("1.25"));
    // Theorize also gives a little Insight (Fringe row 4, as soon as it is reached: 452).
    let theorize = content().command("theorize").unwrap();
    let g = with_tech(&r, &["theorize_insight"]);
    let (_, out) = crate::modules::programs::flows(&r, &g, theorize);
    assert_eq!(out.get("insight").copied(), Some(f("0.1")));
    // Unity: Fund's cross-penalty halved.
    assert_eq!(m(&r, &with_tech(&r, &["unity"]), "ideology_cross_mult"), f("0.5"));
    // Fringe Dividends: credits +10%.
    assert_eq!(m(&r, &with_tech(&r, &["fringe_dividends"]), "credit_income_mult"), f("1.1"));
    // The two building rows' other picks (Matt, Dec 7; 289; since 513): Electrochemistry's
    // building energy −20%, the Meditation Garden's ideology gain +15% on every axis; each
    // building only by its own pick.
    let cut = with_tech(&r, &["building_energy_cut"]);
    let draw = |g: &GameState, res: &str| crate::modules::economy::upkeep_factor(&r, g, res);
    assert_eq!(draw(&cut, "energy"), draw(&g0, "energy") * f("0.8"));
    assert_eq!(draw(&cut, "credits"), draw(&g0, "credits"), "energy only");
    for axis in crate::content::AXES {
        let axis: &str = axis;
        let gain = |g: &GameState| {
            let mut g = g.clone();
            g.run.ideology.clear();
            crate::modules::ideology::fund(&r, &mut g, axis);
            g.run.ideology[axis]
        };
        assert_eq!(gain(&with_tech(&r, &["ideology_gain"])), gain(&g0) * f("1.15"), "{axis}");
    }
    let opens = |id: &str, flag: &str| crate::modules::career::flag_set(&with_tech(&r, &[id]), flag);
    assert!(opens("fuel_cell_array_tech", "electrochemistry") && !opens("building_energy_cut", "electrochemistry"));
    assert!(opens("meditation_garden_build", "meditation_garden") && !opens("ideology_gain", "meditation_garden"));
    // Grid Recalibration (289): Industry row 5 opens its research; bought, power plants make
    // 15% more energy and each new one costs 2,000 credits more, flat.
    let row = content().earth_tech("grid_recalibration_tech").unwrap();
    assert_eq!((row.track.as_str(), row.row), ("industry", 5));
    let mut g = with_tech(&r, &["grid_recalibration_tech"]);
    let item = content().research_item("grid_recalibration").unwrap();
    assert!(crate::modules::research::visible(&g, item) && !crate::modules::research::visible(&g0, item));
    own(&mut g, "solar_panel", 3);
    let before: Vec<_> = ["solar_panel", "fuel_cell", "fusion_plant"]
        .iter()
        .map(|b| crate::modules::economy::price(&r, &g, content().building(b).unwrap()))
        .collect();
    g.run.research.insert("grid_recalibration".into());
    assert_eq!(m(&r, &g, "power_plant_output_mult"), f("1.15"));
    for (b, was) in ["solar_panel", "fuel_cell", "fusion_plant"].iter().zip(before) {
        let now = crate::modules::economy::price(&r, &g, content().building(b).unwrap());
        assert_eq!(now["credits"], was["credits"] + f("2000"), "{b}: flat +2,000 credits");
        assert_eq!(now.len(), was.len(), "{b}: no other resource");
    }
    let excavator = content().building("excavator").unwrap();
    assert_eq!(crate::modules::economy::price(&r, &g, excavator), crate::modules::economy::price(&r, &g0, excavator));
}

/// The rows' projects: each opens with its row and, completed, does what the row says.
#[test]
fn the_grids_projects_open_with_their_rows_and_do_what_they_say() {
    let r = rules();
    let c = content();
    for (node, p) in [
        ("earth_grid_expansion_tech", "microwave_receiver"),
        ("lunar_laser_uplink_tech", "lunar_laser_uplink"),
        ("broadcast_tower_tech", "broadcast_tower"),
        ("fusion_accord_tech", "fusion_accord"),
        ("lunar_land_grant_tech", "lunar_land_grant"),
        ("philanthropy_foundation_tech", "philanthropy_foundation"),
        ("starting_science_tech", "starting_science"),
    ] {
        let proj = c.project(p).unwrap();
        assert!(!projects::unlocked(&r, &with_tech(&r, &[]), proj), "{p}: not before its row");
        assert!(projects::unlocked(&r, &with_tech(&r, &[node]), proj), "{p}: open with {node}");
    }
    let base = with_tech(&r, &[]);
    let done = |id: &str| {
        let mut g = base.clone();
        projects::mark_completed(&mut g, id);
        g
    };
    let flows = |g: &GameState, cmd: &str| crate::modules::programs::flows(&r, g, c.command(cmd).unwrap());
    // The Microwave Receiver: Buy Energy replaced.
    let power = |g: &GameState| {
        let (costs, out) = flows(g, "buy_energy");
        (costs["credits"], out["energy"])
    };
    assert_eq!(power(&base), (f("30"), f("20")));
    assert_eq!(power(&done("microwave_receiver")), (f("40"), f("40")));
    // Laser Uplink: Cloud Compute and Run Simulations pay double.
    let uplink = done("lunar_laser_uplink");
    for cmd in ["cloud_compute", "run_simulations"] {
        assert_eq!(flows(&uplink, cmd).1["credits"], flows(&base, cmd).1["credits"] * f("2"), "{cmd}");
    }
    // Philanthropy Foundation: Fund costs half.
    let (fund0, _) = flows(&base, "fund_humanist");
    let (fund1, _) = flows(&done("philanthropy_foundation"), "fund_humanist");
    for (res, v) in &fund0 {
        assert_eq!(fund1[res], *v * f("0.5"), "{res}");
    }
    // Fusion Accord: Helium-3 launches pay ×1.5, other goods as before.
    let accord = done("fusion_accord");
    assert_eq!(shipments::pay(&r, &accord, "he3", f("100")), shipments::pay(&r, &base, "he3", f("100")) * f("1.5"));
    assert_eq!(shipments::pay(&r, &accord, "titanium", f("100")), shipments::pay(&r, &base, "titanium", f("100")));
    // The Broadcast Tower: every market's demand level rises a little each day.
    let mut a = base.clone();
    let mut b = done("broadcast_tower");
    r.advance(&mut a, 1);
    r.advance(&mut b, 1);
    for (good, mk) in &b.run.markets {
        assert_eq!(mk.level, a.run.markets[good].level + f("0.002"), "{good}");
    }
    // The Mining Charter: a purchase's land and a run's starting land, +25% (whole land).
    let mut grant = done("lunar_land_grant");
    assert_eq!(economy::land_per_purchase(&r, &grant), f("18"));
    retire(&r, &mut grant);
    assert_eq!(economy::land_owned(&grant), f("37"), "30, +25%, whole");
    // Fringe row 8's career project: every run starts with 100 more science (its Earth Tech:
    // `lasting_research_raises_earths_own_for_good`); once built, the row is a +10% science
    // passive instead.
    let mut g = with_tech(&r, &["starting_science_tech"]);
    let sci0 = m(&r, &g, "science_output_mult");
    projects::mark_completed(&mut g, "starting_science");
    assert!(!projects::unlocked(&r, &g, c.project("starting_science").unwrap()), "built for good");
    assert_eq!(m(&r, &g, "science_output_mult"), sci0 * f("1.1"));
    g.run.enabled_panels.insert("retirement".into());
    set(&mut g, "science", "0");
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(g.amount("science") >= f("100"), "100 starting science");
    let had = g.amount("science");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("science"), had, "no science a day from it (514)");
}

/// The research Earth Tech opens shows only while its row (or part) is held.
#[test]
fn earth_tech_research_shows_with_its_row() {
    let r = rules();
    for (node, item) in [
        ("momentum_tether_tech", "momentum_tether"),
        ("rapid_cycling_tech", "rapid_cycling"),
        ("dream_research", "dream_amplifier"),
    ] {
        let shown = |g: &GameState| r.view(g).research.iter().any(|x| x.id == item && x.visible);
        assert!(!shown(&with_tech(&r, &[])), "{item}: hidden before {node}");
        assert!(shown(&with_tech(&r, &[node])), "{item}: shown with {node}");
        assert!(earth_tech::held(&with_tech(&r, &[node]), node));
    }
    // Bought: the Dream research's two keys, Momentum Tether's fuel.
    let mut g = with_tech(&r, &["dream_research", "momentum_tether_tech"]);
    g.run.research.insert("dream_amplifier".into());
    g.run.research.insert("momentum_tether".into());
    assert_eq!((m(&r, &g, "dream_relief_mult"), m(&r, &g, "dream_he3_mult")), (f("1.5"), f("2")));
    assert_eq!(shipments::fuel(&r, &g), r.p.shipments.fuel_per_pad * f("0.5"));
    let dream = content().command("dream").unwrap();
    let (costs, _) = crate::modules::programs::flows(&r, &g, dream);
    assert_eq!(costs["he3"], dream.costs["he3"] * f("2"));
}

/// The day's order (271's diff review): Scout Study's science lands in the run's day, so the
/// day's rate (`programs::note_day_net`, step 11 of docs/rules/day.md) counts
/// it, not in the timeline's step 17 after it.
#[test]
fn scout_study_science_lands_in_the_days_rate() {
    use crate::content::TechEffect;
    use crate::state::{Point, Scout};
    let r = rules();
    let kind = r.p.scouts.flights[0].scouts[0].clone();
    let scouts = 3;
    let game = |ids: &[&str]| {
        let mut g = with_tech(&r, ids);
        let t = g.saga.timeline.as_mut().unwrap();
        let (d, at) = (t.day, Point { x: Fx::ZERO, y: Fx::ZERO });
        for number in 1..=scouts {
            t.swarm.scouts.push(Scout {
                number,
                kind: kind.clone(),
                wave: 1,
                row: 0,
                place: number - 1,
                darts: 0,
                hull: Fx::ONE,
                max_hull: Fx::ONE,
                arrived: d,
                from: at,
                at,
                drawn: at,
                depart: d,
                land: d,
                leave: d + 100,
            });
        }
        g
    };
    let (mut without, mut with) = (game(&[]), game(&["scout_study"]));
    r.advance(&mut without, 1);
    r.advance(&mut with, 1);
    let per = content()
        .earth_tech("scout_study")
        .unwrap()
        .effects
        .iter()
        .find_map(|e| match e {
            TechEffect::SciencePerScout { value } => Some(*value),
            _ => None,
        })
        .unwrap();
    let science = |g: &GameState| g.run.day_net.get(economy::SCIENCE).copied().unwrap_or(Fx::ZERO);
    assert!(per > Fx::ZERO);
    assert_eq!(science(&with) - science(&without), per.mul_int(i64::from(scouts)));
}

/// `programs::flows` skips its talent, Earth Tech and passive command factors while none can
/// be live (no talent, no timeline, no passive on). Every content source of those keys must
/// need a timeline (a project or research an Earth Tech row opens), or the skip would drop
/// it in Act 1: widen the guard (`command_factors_may_be_live`) before adding one.
#[test]
fn every_guarded_command_factor_source_needs_the_guard() {
    use crate::content::{AchievementReward, Condition, ProjectReward, ResearchEffect, Unlock, Visibility};
    fn needs_tech(v: &Visibility) -> bool {
        match v {
            Visibility::EarthTech { .. } => true,
            Visibility::AllOf { all } => all.iter().any(needs_tech),
            Visibility::AnyOf { any } => any.iter().all(needs_tech),
            _ => false,
        }
    }
    let c = content();
    let mut sources = 0;
    for key in crate::modules::programs::guarded_factor_keys() {
        for row in &c.achievement_rows {
            assert!(
                !matches!(&row.reward, AchievementReward::Modifier { key: k, .. } if k == key),
                "{key}: achievements row {} pays it in Act 1",
                row.id
            );
        }
        for e in &c.events {
            assert!(
                !e.unlocks.iter().any(|u| matches!(u, Unlock::Modifier { key: k, .. } if k == key)),
                "{key}: quest {} gives it in Act 1",
                e.id
            );
        }
        for p in c
            .projects
            .iter()
            .filter(|p| p.rewards.iter().any(|x| matches!(x, ProjectReward::Modifier { key: k, .. } if k == key)))
        {
            sources += 1;
            assert!(
                matches!(p.unlock, Condition::EarthTech { .. }),
                "{key}: project {} opens outside a timeline",
                p.id
            );
        }
        for item in &c.research {
            let gives = match &item.effect {
                Some(ResearchEffect::Modifier { key: k, .. }) => k == key,
                Some(ResearchEffect::Modifiers { values }) => values.contains_key(key),
                _ => false,
            };
            if gives {
                sources += 1;
                assert!(needs_tech(&item.visible_when), "{key}: research {} shows outside a timeline", item.id);
            }
        }
    }
    assert!(sources > 0, "no guarded key has a source");
}
