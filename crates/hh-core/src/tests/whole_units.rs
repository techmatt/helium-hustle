//! 651 (Matt): pads and the Mass Driver take whole units only; `speculators countdown` has no value
//! before the career has met them; a pad line says when unpaid upkeep is why no pad was ready.

use super::support::{assign, hold, own, write};
use super::{all_lines_open, f, outcomes, rules, set, with_tech};
use crate::modules::shipments::{self, PadWork};
use crate::modules::speculators;
use crate::state::{GameState, LineOutcome as O, ResultKind as K};
use crate::view::Light;
use crate::{Fx, Rules};

const GOODS: [&str; 4] = ["he3", "titanium", "circuits", "propellant"];

/// A pad on each of `goods`, working, with energy for a day's Loads.
fn on_pads(g: &mut GameState, goods: &[&str]) {
    own(g, "launch_pad", goods.len() as u32);
    for (p, good) in g.run.pads.iter_mut().zip(goods) {
        p.good = Some(good.to_string());
    }
    set(g, "energy", "50");
}

fn cargo(g: &GameState) -> Vec<Fx> {
    g.run.pads.iter().map(|p| p.cargo).collect()
}

fn stocks(g: &GameState) -> Vec<Fx> {
    GOODS.iter().map(|x| g.amount(x)).collect()
}

/// The light's hover, and what the first line says of its pass.
fn words(r: &Rules, g: &GameState) -> (String, String) {
    let p = &r.view(g).programs[0];
    let pass = p.says[0].as_ref().unwrap().pass.iter().map(|s| s.plain()).collect::<Vec<_>>().join(". ");
    (p.status.as_ref().unwrap().words(), pass)
}

/// One day of `text`, by one processor.
fn day(r: &Rules, g: &mut GameState, text: &str) -> O {
    write(r, g, text);
    assign(r, g, 0, 1);
    r.advance(g, 1);
    outcomes(g)[0].expect("ran")
}

/// Every good's fraction stays behind, and the rest of a Load goes on to the next pad.
#[test]
fn a_load_takes_whole_units_and_leaves_the_fractions() {
    let r = rules();
    let mut g = all_lines_open(&r);
    on_pads(&mut g, &GOODS);
    for (good, n) in GOODS.iter().zip(["1.9", "2.5", "0.999999", "7.25"]) {
        set(&mut g, good, n);
    }
    // A Load of 4: 1 Helium-3, 2 Titanium, no Circuit Boards, and the last 1 is Propellant.
    shipments::load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [f("1"), f("2"), Fx::ZERO, f("1")]);
    assert_eq!(stocks(&g), [f("0.9"), f("0.5"), f("0.999999"), f("6.25")]);
    shipments::load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [f("1"), f("2"), Fx::ZERO, f("5")]);
    // Under one unit of it is run out of it, by name too.
    assert!(!shipments::would_load(&r, &g, PadWork { good: Some("circuits"), above: None }));
    assert_eq!(day(&r, &mut g, "load pads circuit boards"), O::Done);
    assert!(words(&r, &g).0.ends_with("no pad ready"), "{:?}", words(&r, &g));
}

/// Over a reserve, whole units too; under one over it, the line is at its reserve.
#[test]
fn a_reserve_is_loaded_over_in_whole_units() {
    let r = rules();
    let mut g = all_lines_open(&r);
    on_pads(&mut g, &["he3"]);
    set(&mut g, "he3", "102.7");
    assert_eq!(day(&r, &mut g, "load pads above 100"), O::Ran);
    assert_eq!((cargo(&g)[0], g.amount("he3")), (f("2"), f("100.7")));
    assert_eq!(day(&r, &mut g, "load pads above 100\nidle"), O::Done);
    let light = r.view(&g).programs[0].status.clone().unwrap();
    assert!(light.steps == light.full && light.light == Light::Green, "{}", light.words());
    assert!(words(&r, &g).1.contains("nothing over the reserve to load"), "{}", words(&r, &g).1);
}

/// Loads from a fractional stock fill a pad to exactly its capacity, with and without the Cortex's
/// bigger pads; so does one a save from before 651 holds a fraction on, and the next pad stays whole.
#[test]
fn a_pad_still_fills_to_exactly_its_capacity() {
    let r = rules();
    for (bigger, want) in [(false, "100"), (true, "125")] {
        let mut g = all_lines_open(&r);
        if bigger {
            hold(&mut g, "logistics-pads", None);
        }
        let cap = shipments::pad_capacity(&r, &g);
        assert_eq!(cap, f(want));
        on_pads(&mut g, &["he3", "he3"]);
        set(&mut g, "he3", "400.6");
        for _ in 0..50 {
            shipments::load(&r, &mut g, PadWork::default());
            assert!(cargo(&g).iter().all(|c| c.is_whole()), "{:?}", cargo(&g));
            if cargo(&g)[0] == cap {
                break;
            }
        }
        let all = cargo(&g)[0] + cargo(&g)[1];
        assert_eq!((cargo(&g)[0], g.amount("he3") + all), (cap, f("400.6")));

        g.run.pads[0].cargo = cap - f("0.7");
        g.run.pads[1].cargo = Fx::ZERO;
        shipments::load(&r, &mut g, PadWork::default());
        assert_eq!(cargo(&g), [cap, f("3")]);
    }
}

/// The same at a Load of 8.8 (Heavy Lift and the Aerospace Axiom): 8, for a pad, for each Mass Driver
/// segment, and in the math the page shows.
#[test]
fn a_load_of_eight_and_a_bit_is_eight() {
    let r = rules();
    let mut g = with_tech(&r, &["heavy_lift", "space_axiom", "mass_driver_tech"]);
    assert_eq!((shipments::load_exact(&r, &g), shipments::load_amount(&r, &g)), (f("8.8"), f("8")));
    on_pads(&mut g, &GOODS);
    for (good, n) in GOODS.iter().zip(["1.9", "2.5", "0.999999", "27.25"]) {
        set(&mut g, good, n);
    }
    shipments::load(&r, &mut g, PadWork::default());
    assert_eq!(cargo(&g), [f("1"), f("2"), Fx::ZERO, f("5")]);
    assert_eq!(stocks(&g), [f("0.9"), f("0.5"), f("0.999999"), f("22.25")]);

    own(&mut g, "mass_driver", 2);
    g.run.driver.good = Some("propellant".into());
    let v = r.view(&g);
    let d = v.mass_driver.as_ref().unwrap();
    for (m, want) in [(&v.pad_math.load, "8"), (&d.load_math, "16")] {
        let shown = m.factors.iter().fold(m.base, |x, y| if y.add { x + y.value } else { x * y.value });
        assert_eq!((shown, m.value), (f(want), f(want)), "{m:?}");
    }
    shipments::driver_day(&r, &mut g);
    assert_eq!((g.run.driver.cargo, g.amount("propellant")), (f("16"), f("6.25")));
    shipments::driver_day(&r, &mut g);
    assert_eq!((g.run.driver.cargo, g.amount("propellant")), (f("22"), f("0.25")));
    shipments::driver_day(&r, &mut g);
    assert_eq!((g.run.driver.cargo, g.amount("propellant")), (f("22"), f("0.25")));
    // To exactly its capacity, and no further.
    let cap = r.p.shipments.driver_capacity;
    g.run.driver.cargo = cap - f("3");
    set(&mut g, "propellant", "9.5");
    set(&mut g, "energy", "0");
    shipments::driver_day(&r, &mut g);
    assert_eq!((g.run.driver.cargo, g.amount("propellant")), (cap, f("6.5")));
}

/// Done-when: before they are met `if speculators countdown < 50` goes as `if atlas countdown < 50`
/// does before ATLAS notices, in the same words; after, it reads the number.
#[test]
fn the_speculators_countdown_reads_nothing_until_they_are_met() {
    let r = rules();
    let mut g = all_lines_open(&r);
    g.run.waves.left = 30;
    assert!(!speculators::met(&g) && crate::modules::atlas::countdown(&g).is_none());
    let says = |g: &GameState, adversary: &str, open: &str| {
        let mut h = g.clone();
        let text = format!("{open} {adversary} countdown < 50:\n  buy ice\nidle");
        let outcome = day(&r, &mut h, &text);
        let p = r.view(&h).programs[0].clone();
        let line = p.says[0].clone().unwrap();
        let said = line.pass.iter().chain(&line.read).map(|s| s.plain()).collect::<Vec<_>>();
        let hover = super::program_hovers::said(&r, &h, &format!("{open} {adversary} countdown < 50:"), adversary);
        let clause = p.conditions[0].as_ref().unwrap().clauses[0].clone();
        let words = format!("{said:?} {hover}").to_lowercase();
        (outcome, clause.value, clause.holds, words)
    };
    for open in ["if", "while"] {
        let (ours, his) = (says(&g, "speculators", open), says(&g, "atlas", open));
        assert_eq!((ours.0, ours.1, ours.2), (O::False, None, false), "{open}");
        assert_eq!((ours.0, ours.1, ours.2), (his.0, his.1, his.2), "{open}");
        assert!(ours.3.contains("speculators countdown had no value"), "{}", ours.3);
        assert_eq!(ours.3.replace("speculators", "atlas"), his.3, "{open}: the same words");
    }
    g.career.seen_events.insert("speculators_arrive".into());
    assert!(speculators::met(&g), "the career has met them");
    let (outcome, value, holds, words) = says(&g, "speculators", "if");
    assert!(outcome == O::True && holds && value.is_some_and(|v| v < f("50")), "{value:?}");
    assert!(words.contains("speculators countdown was 30"), "{words}");
}

/// A `load pads` or `launch pads` line whose pad idles only for its upkeep says so, as the same skip "no
/// pad ready" is; a pad returning, paused, switched off or out of its good does not.
#[test]
fn a_pad_line_names_unpaid_upkeep() {
    let r = rules();
    let mut base = all_lines_open(&r);
    base.career.completed_quests.insert("qfull_load".into());
    on_pads(&mut base, &["he3", "titanium"]);
    for res in ["he3", "titanium", "propellant"] {
        set(&mut base, res, "90");
    }
    own(&mut base, "battery", 5);
    set(&mut base, "energy", "200");
    let unpaid = |g: &GameState, n: u32| {
        let mut h = g.clone();
        h.run.buildings.get_mut("launch_pad").unwrap().unpaid = n;
        h
    };
    const UPKEEP: &str = "a Launch Pad's upkeep was unpaid";
    const NONE: &str = "no pad ready";
    #[track_caller]
    fn expect(r: &Rules, mut g: GameState, line: &str, why: &str) {
        assert_eq!(day(r, &mut g, &format!("{line}\nidle")), O::Done, "{line}");
        let (light, pass) = words(r, &g);
        assert!(light.ends_with(why) && pass.ends_with(why), "{line}: {light} / {pass}");
        assert_eq!(r.view(&g).programs[0].status.as_ref().unwrap().light, Light::Yellow);
        assert_eq!(g.run.programs[0].results.get(0).unwrap().kind, K::Skipped);
    }
    let cap = shipments::pad_capacity(&r, &base);
    for line in ["load pads", "load pads titanium", "load pads above 50", "2x load pads"] {
        expect(&r, unpaid(&base, 2), line, UPKEEP);
    }
    let mut full = base.clone();
    full.run.pads[1].cargo = cap;
    expect(&r, unpaid(&full, 1), "launch pads", UPKEEP);
    expect(&r, unpaid(&full, 1), "launch pads titanium", UPKEEP);
    // Only the pads it asks for: Helium-3's is paid and not full, or full and not to be loaded.
    expect(&r, unpaid(&full, 1), "launch pads helium-3", NONE);
    expect(&r, unpaid(&full, 1), "load pads titanium", NONE);
    // Returning, paused, switched off, or out of its good.
    let each = |change: &dyn Fn(&mut GameState)| {
        let mut g = base.clone();
        change(&mut g);
        g
    };
    let back = each(&|g| g.run.pads.iter_mut().for_each(|p| p.cooldown = 9));
    expect(&r, back.clone(), "load pads", NONE);
    expect(&r, unpaid(&back, 2), "load pads", NONE);
    expect(&r, unpaid(&each(&|g| g.run.pads.iter_mut().for_each(|p| p.paused = true)), 2), "load pads", NONE);
    expect(&r, each(&|g| g.run.buildings.get_mut("launch_pad").unwrap().active = 0), "load pads", NONE);
    expect(&r, unpaid(&each(&|g| ["he3", "titanium"].iter().for_each(|x| set(g, x, "0.9"))), 2), "load pads", NONE);
    // It ends an `until done:`, as "no pad ready" does.
    let mut u = unpaid(&base, 2);
    day(&r, &mut u, "until done:\n  load pads\nidle");
    u.run.buildings.get_mut("launch_pad").unwrap().unpaid = 2;
    r.advance(&mut u, 1);
    assert_eq!(super::support::at(&u), 2);
}

/// The day after a day with no energy, in play; a repeated line keeps the reason for its pass, and a
/// second processor's run with nothing left to do doesn't bring it.
#[test]
fn unpaid_upkeep_in_play() {
    let r = rules();
    let mut g = all_lines_open(&r);
    on_pads(&mut g, &["he3"]);
    own(&mut g, "solar_panel", 0);
    set(&mut g, "he3", "90");
    set(&mut g, "energy", "0");
    r.advance(&mut g, 1);
    assert_eq!(g.run.buildings["launch_pad"].unpaid, 1);
    own(&mut g, "data_center", 1);
    set(&mut g, "energy", "50");
    assert_eq!(day(&r, &mut g, "2x load pads\nidle"), O::Done);
    assert!(words(&r, &g).0.ends_with("so far, a Launch Pad's upkeep was unpaid"), "{:?}", words(&r, &g));
    set(&mut g, "energy", "50");
    r.advance(&mut g, 1);
    let x = r.view(&g).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.ran), (K::Partial, Some(1)));
    assert!(words(&r, &g).1.ends_with("ran 1 of 2, a Launch Pad's upkeep was unpaid"), "{:?}", words(&r, &g));

    // Two processors: the first fills the one paid pad, the unpaid one is no trouble of a line that ran.
    let mut g = all_lines_open(&r);
    on_pads(&mut g, &["he3", "he3"]);
    g.run.pads[0].cargo = shipments::pad_capacity(&r, &g) - Fx::ONE;
    g.run.buildings.get_mut("launch_pad").unwrap().unpaid = 1;
    set(&mut g, "he3", "90");
    own(&mut g, "data_center", 2);
    write(&r, &mut g, "load pads\nidle");
    assign(&r, &mut g, 0, 2);
    r.advance(&mut g, 1);
    assert!(!words(&r, &g).1.contains("unpaid"), "{:?}", words(&r, &g));
    assert_eq!(r.view(&g).programs[0].results[0].clone().unwrap().kind, K::Success);
}
