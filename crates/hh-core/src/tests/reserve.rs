//! (663) One reserve for each resource (docs/rules/reserves.md): what respects it and what doesn't, and the
//! `reserve` lines that set it. Its Load Pads cases were 561's, whose own ending went.

use super::complete::tab_at;
use super::program_hovers::said;
use super::support::{act, assign, at, build, buy, own, put, red, retire, var, write};
use super::{act_2_lines_open, all_lines_open, f, open_meta, outcomes, rules, set, with_tech};
use crate::content::content;
use crate::modules::{achievements, economy, programs, projects, reserves, shipments};
use crate::program_text::{instructions, op_text, parse, parse_op, to_text};
use crate::state::{Amount, Entry, GameState, LineOutcome as O, Op, Reserve, ResultKind as K, Verb};
use crate::{Action, Fx, Rules};

/// One pad each on `goods`, in order, with energy to load; one processor.
fn game(r: &Rules, goods: &[&str]) -> GameState {
    let mut g = all_lines_open(r);
    own(&mut g, "launch_pad", goods.len() as u32);
    for (p, good) in g.run.pads.iter_mut().zip(goods) {
        p.good = Some(good.to_string());
    }
    set(&mut g, "energy", "50");
    for good in ["he3", "titanium", "circuits", "propellant"] {
        set(&mut g, good, "0");
    }
    g
}

/// [`game`] with a reserve of 100 on each of `goods`.
fn kept(r: &Rules, goods: &[&str]) -> GameState {
    let mut g = game(r, goods);
    for good in goods {
        keep(&mut g, good, Reserve::N(100));
    }
    g
}

fn keep(g: &mut GameState, res: &str, reserve: Reserve) {
    reserves::set(g, res, reserve).unwrap();
}

fn cargo(g: &GameState) -> Vec<Fx> {
    g.run.pads.iter().map(|p| p.cargo).collect()
}

/// One day of `text`, by one processor.
fn day(r: &Rules, g: &mut GameState, text: &str) -> O {
    write(r, g, text);
    assign(r, g, 0, 1);
    r.advance(g, 1);
    outcomes(g)[0].expect("ran")
}

fn half(x: Fx) -> Fx {
    x.mul_div(f("50"), f("100"))
}

/// Matt's case: stock 102, a Load of 4, a reserve of 100: 2 aboard, 100 left, and the rest of the Load
/// goes on to the next pad's good, over its own reserve.
#[test]
fn a_load_stops_at_the_reserve_and_passes_the_rest_on() {
    let r = rules();
    for (titanium, want) in [("500", "2"), ("101", "1")] {
        let mut g = kept(&r, &["he3", "titanium"]);
        set(&mut g, "he3", "102");
        set(&mut g, "titanium", titanium);
        assert_eq!(day(&r, &mut g, "load pads"), O::Ran);
        assert_eq!(cargo(&g), [f("2"), f(want)]);
        assert_eq!((g.amount("he3"), g.amount("titanium")), (f("100"), f(titanium) - f(want)));
    }
    // With reserves off, the whole Load from the first good.
    let mut g = kept(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "500");
    reserves::switch(&mut g, false);
    assert_eq!(day(&r, &mut g, "load pads"), O::Ran);
    assert_eq!(cargo(&g), [f("4"), Fx::ZERO]);
}

/// Two pads of one good share what is over the reserve.
#[test]
fn a_second_pad_of_the_good_never_takes_the_reserve() {
    let r = rules();
    let mut g = kept(&r, &["he3", "he3"]);
    let cap = shipments::pad_capacity(&r, &g);
    g.run.pads[0].cargo = cap - Fx::ONE;
    set(&mut g, "he3", "102");
    assert_eq!(day(&r, &mut g, "load pads"), O::Ran);
    assert_eq!(cargo(&g), [cap, Fx::ONE]);
    assert_eq!(g.amount("he3"), f("100"));
}

/// A named good's line passes nothing to another good.
#[test]
fn a_named_good_passes_nothing_on() {
    let r = rules();
    let mut g = kept(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "500");
    assert_eq!(day(&r, &mut g, "load pads helium-3"), O::Ran);
    assert_eq!(cargo(&g), [f("2"), Fx::ZERO]);
    assert_eq!(g.amount("titanium"), f("500"));
    assert_eq!(day(&r, &mut g, "load pads helium-3"), O::Done);
    assert_eq!(cargo(&g), [f("2"), Fx::ZERO]);
}

/// A percent is of the resource's own storage, as it is when read.
#[test]
fn a_percent_follows_the_storage() {
    let r = rules();
    let mut g = game(&r, &["he3", "circuits"]);
    keep(&mut g, "he3", Reserve::Percent(50));
    keep(&mut g, "circuits", Reserve::Percent(50));
    let cap = |g: &GameState, good: &str| economy::cap(&r, g, good).unwrap();
    let (he3, circuits) = (cap(&g, "he3"), cap(&g, "circuits"));
    assert_ne!(he3, circuits);
    g.run.resources.insert("he3".into(), half(he3) + Fx::ONE);
    g.run.resources.insert("circuits".into(), half(circuits) + Fx::ONE);
    assert_eq!(day(&r, &mut g, "load pads"), O::Ran);
    assert_eq!(cargo(&g), [Fx::ONE, Fx::ONE]);
    // More storage, the same stock: the reserve is higher now, so nothing is over it.
    g.run.resources.insert("he3".into(), half(he3) + Fx::ONE);
    own(&mut g, "storage_depot", 3);
    assert!(cap(&g, "he3") > he3);
    assert_eq!(day(&r, &mut g, "load pads helium-3"), O::Done);
    let grown = half(cap(&g, "he3"));
    g.run.resources.insert("he3".into(), grown + Fx::ONE);
    assert_eq!(day(&r, &mut g, "load pads helium-3"), O::Ran);
    assert_eq!(g.amount("he3"), grown);
}

/// The goods go in the loading priority's order, a `prioritize` line's too (560).
#[test]
fn the_order_is_the_loading_prioritys() {
    let r = rules();
    let mut g = kept(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "500");
    set(&mut g, "titanium", "103");
    day(&r, &mut g, "prioritize titanium\nload pads");
    r.advance(&mut g, 1);
    assert_eq!(cargo(&g), [Fx::ONE, f("3")]);
}

/// 561: at the reserve a `load pads` is done as `build ... up to N` at N is: its day, no costs or boredom,
/// counted in full, and `until done:` ends on it. With no pad ready it is the wait it was.
#[test]
fn nothing_over_the_reserve_is_done() {
    let r = rules();
    let mut g = kept(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "100");
    set(&mut g, "titanium", "30");
    let mut bare = g.clone();
    put(&r, &mut bare, vec![]).unwrap();
    r.advance(&mut bare, 1);
    let mut h = g.clone();
    assert_eq!(day(&r, &mut h, "load pads\nidle"), O::Done);
    assert_eq!(h.run.resources, bare.run.resources, "no costs, no boredom");
    assert_eq!(at(&h), 1, "its day");
    let v = r.view(&h);
    let light = v.programs[0].status.clone().unwrap();
    assert!(light.steps == light.full && !light.words().contains("no pad ready"), "{}", light.words());
    assert_eq!(h.run.programs[0].results.get(0).unwrap().kind, K::Success);
    let pass: Vec<_> = v.programs[0].says[0].as_ref().unwrap().pass.iter().map(|s| s.plain()).collect();
    assert!(pass.iter().any(|s| s.contains("nothing over your reserve to load")), "{pass:?}");
    assert!(v.pads.iter().all(|p| p.at_reserve));

    let mut u = g.clone();
    day(&r, &mut u, "until done:\n  load pads\nidle");
    r.advance(&mut u, 2);
    assert_eq!(outcomes(&u)[2], Some(O::Ran), "past the loop");

    // A repeated line counts only the days that loaded.
    let mut u = g.clone();
    set(&mut u, "he3", "102");
    day(&r, &mut u, "2x load pads\nidle");
    r.advance(&mut u, 1);
    let x = r.view(&u).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.ran, x.done), (K::Success, Some(1), Some(2)));

    for p in &mut g.run.pads {
        p.cooldown = 5;
    }
    assert_eq!(day(&r, &mut g, "load pads"), O::Done);
    let v = r.view(&g);
    let light = v.programs[0].status.clone().unwrap();
    assert!(light.words().contains("no pad ready"), "{}", light.words());
    assert_eq!(g.run.programs[0].results.get(0).unwrap().kind, K::Skipped);
    assert!(v.pads.iter().all(|p| !p.at_reserve));
}

/// Amendment #20569: a reserve is a limit, not a goal, and no pad line holds an `until done:`.
#[test]
fn no_pad_line_holds_an_until_done() {
    let r = rules();
    let mut g = kept(&r, &["he3", "titanium"]);
    own(&mut g, "solar_panel", 0);
    g.career.completed_quests.insert("qfull_load".into());
    set(&mut g, "he3", "500");
    let rounds = |g: &GameState, lines: &str| {
        let mut u = g.clone();
        day(&r, &mut u, &format!("until done:\n{lines}\nidle"));
        let last = u.run.programs[0].entries.len() as u32 - 1;
        own(&mut u, "data_center", 1); // its upkeep unpaid yesterday
        r.advance(&mut u, 1);
        (at(&u) == last, u)
    };
    // One Load ran, stock still over the reserve and room aboard.
    let (ended, u) = rounds(&g, "  load pads");
    assert!(ended && u.amount("he3") > f("100") && u.run.pads[1].cargo == Fx::ZERO);
    // An `if` that skips it: no goal unmet.
    let mut u = g.clone();
    day(&r, &mut u, "until done:\n  if he3 < 0:\n    load pads\nidle");
    r.advance(&mut u, 1);
    assert_eq!(at(&u), 3);
    // Short of energy, in every form; another command short of it goes round.
    set(&mut g, "energy", "0");
    for line in ["load pads", "load pads he3", "launch pads"] {
        assert!(rounds(&g, &format!("  {line}")).0, "{line}");
    }
    assert!(!rounds(&g, "  buy titanium").0);
    // An `Nx` line takes its days, then the block ends.
    let mut u = g.clone();
    day(&r, &mut u, "until done:\n  2x load pads\nidle");
    for _ in 0..2 {
        set(&mut u, "energy", "0");
        own(&mut u, "data_center", 1); // its upkeep unpaid yesterday
        r.advance(&mut u, 1);
    }
    assert_eq!(at(&u), 2);
}

/// #20569: a Load short of energy is done, its day only, a skip that names what was short.
#[test]
fn a_pad_line_short_of_energy_is_a_skip_that_says_so() {
    let r = rules();
    let mut g = game(&r, &["he3"]);
    own(&mut g, "solar_panel", 0);
    g.career.completed_quests.insert("qfull_load".into());
    set(&mut g, "he3", "500");
    let light = |g: &GameState| r.view(g).programs[0].status.clone().unwrap();
    let full = |g: &GameState| {
        let mut h = g.clone();
        h.run.pads[0].cargo = shipments::pad_capacity(&r, g);
        h
    };
    let mut h = g.clone();
    set(&mut h, "energy", "0");
    let mut bare = h.clone();
    put(&r, &mut bare, vec![]).unwrap();
    r.advance(&mut bare, 1);
    assert_eq!(day(&r, &mut h, "load pads\nidle"), O::Done);
    assert_eq!((&h.run.resources, at(&h)), (&bare.run.resources, 1), "its day, nothing else");
    let s = light(&h);
    assert!(
        s.light == crate::view::Light::Yellow
            && s.words().contains("Load Pads: needed ")
            && s.words().ends_with(" Energy, had 0"),
        "{}",
        s.words()
    );
    let x = r.view(&h).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.short.unwrap().resource.as_str()), (K::Skipped, "energy"));

    // Two processors, energy for one Load: one ran, one skipped, and the shortage named.
    let mut h = g.clone();
    let cost = content().command("load_pads").unwrap().costs["energy"];
    set(&mut h, "energy", &cost.to_string());
    own(&mut h, "data_center", 2);
    write(&r, &mut h, "load pads\nidle");
    assign(&r, &mut h, 0, 2);
    r.advance(&mut h, 1);
    let x = r.view(&h).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.ran, x.count), (K::Partial, Some(1), Some(2)));
    assert!(
        light(&h).words().contains("Load Pads: ran 1 of 2, needed ") && light(&h).words().contains(" Energy, had "),
        "{}",
        light(&h).words()
    );

    // Two days on the line, the first short: the pass keeps saying of what.
    let mut h = g.clone();
    set(&mut h, "energy", "0");
    day(&r, &mut h, "2x load pads\nidle");
    set(&mut h, "energy", "50");
    // Their upkeep unpaid yesterday.
    own(&mut h, "data_center", 1);
    own(&mut h, "launch_pad", 1);
    r.advance(&mut h, 1);
    let x = r.view(&h).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.ran, x.short.unwrap().resource.as_str()), (K::Partial, Some(1), "energy"));

    // A full pad short of propellant, or of a launch's energy: named, not "no pad ready".
    let mut h = full(&g);
    assert_eq!(day(&r, &mut h, "launch pads"), O::Done);
    assert!(
        light(&h).words().contains("Launch Pads: needed ") && light(&h).words().contains(" Propellant, had "),
        "{}",
        light(&h).words()
    );
    let mut h = full(&g);
    set(&mut h, "propellant", "500");
    set(&mut h, "energy", "0");
    assert_eq!(day(&r, &mut h, "launch pads"), O::Done);
    assert!(
        light(&h).words().contains("Launch Pads: needed ") && light(&h).words().ends_with(" Energy, had 0"),
        "{}",
        light(&h).words()
    );
    // A paused one waits on neither.
    let mut h = full(&g);
    h.run.pads[0].paused = true;
    assert_eq!(day(&r, &mut h, "launch pads"), O::Done);
    assert!(light(&h).words().ends_with("Launch Pads: no pad ready"), "{}", light(&h).words());
}

/// The projects the played run funds: credits, titanium and more between them.
const FUNDED: [&str; 3] = ["lunar_cartography", "foundation_grant", "blueprint_archive"];
/// What it keeps.
const KEPT: [(&str, u32); 4] = [("credits", 1_000), ("titanium", 40), ("he3", 30), ("circuits", 25)];

/// Bar 1's run: three projects funded at Max, pads and the Mass Driver loading, a program selling.
fn played(r: &Rules, on: bool) -> GameState {
    let mut g = game(r, &["he3", "titanium", "circuits"]);
    for (b, n) in [("solar_panel", 20), ("storage_depot", 4), ("mass_driver", 2), ("data_center", 2)] {
        own(&mut g, b, n);
    }
    g.run.driver.good = Some("titanium".into());
    g.run.enabled_projects.extend(FUNDED.map(String::from));
    for (res, n) in [("credits", "3000"), ("titanium", "120"), ("he3", "90"), ("circuits", "60"), ("science", "200")] {
        set(&mut g, res, n);
    }
    for id in FUNDED {
        let p = content().project(id).unwrap();
        // Not the energy, which the Loads need.
        for res in p.costs.keys().filter(|x| *x != "energy") {
            let rate = projects::max_rate(r, &g, p, res);
            r.apply(&mut g, &Action::SetProjectRate { project: id.into(), resource: res.clone(), rate }).unwrap();
        }
    }
    for (res, n) in KEPT {
        r.apply(&mut g, &Action::SetReserve { resource: res.into(), reserve: Reserve::N(n) }).unwrap();
    }
    r.apply(&mut g, &Action::SetReservesOn { on }).unwrap();
    write(r, &mut g, "load pads\nsell cloud compute");
    assign(r, &mut g, 0, 2);
    g
}

/// Done-when bar 1: no drain, Load or Mass Driver load takes a resource below its reserve; with the switch
/// off the same run drains below each.
#[test]
fn nothing_that_respects_a_reserve_takes_a_stock_below_it() {
    let r = rules();
    let low = |on: bool| {
        let mut g = played(&r, on);
        let mut low = KEPT.map(|(res, _)| g.amount(res));
        for _ in 0..40 {
            r.advance(&mut g, 1);
            for (x, (res, _)) in low.iter_mut().zip(KEPT) {
                *x = (*x).min(g.amount(res));
            }
        }
        // Titanium went to a project and the Mass Driver before its pad's turn came.
        assert!([0, 2].iter().all(|i| g.run.pads[*i].cargo > Fx::ZERO) && g.run.driver.cargo > Fx::ZERO);
        (low, g)
    };
    let (held, mut g) = low(true);
    for (x, (res, n)) in held.iter().zip(KEPT) {
        assert!(*x >= Fx::from_int(n.into()), "{res}: {x}");
        assert!(*x < Fx::from_int(i64::from(n) + 1) || res == "credits", "{res} came down to it: {x}");
    }
    assert!(held[0] < f("1100"), "credits too: {}", held[0]);
    for (x, (res, n)) in low(false).0.iter().zip(KEPT) {
        assert!(*x < Fx::from_int(n.into()), "off, {res}: {x}");
    }

    // The page says why: each project short of credits is at the reserve, as are the pads and the Driver.
    let v = r.view(&g);
    for id in FUNDED {
        let p = v.projects.iter().find(|p| p.id == id).unwrap();
        assert!(p.held.iter().any(|x| x == "credits") && p.short_percents.contains_key("credits"), "{id}");
    }
    assert!(v.pads.iter().all(|p| p.at_reserve) && v.mass_driver.as_ref().unwrap().at_reserve);
    // What the stock could cover is no unmet demand.
    assert_eq!(g.run.today.unmet.get("credits").copied().unwrap_or(Fx::ZERO), Fx::ZERO);

    // A build and a research bought that day do take it below; then nothing else touches it.
    r.apply(&mut g, &buy("excavator")).unwrap();
    let left = g.amount("credits");
    assert!(left < f("1000"), "{left}");
    set(&mut g, "science", "1005");
    keep(&mut g, "science", Reserve::N(1_000));
    let item = content()
        .research
        .iter()
        .find(|x| r.apply(&mut g.clone(), &Action::Research { research: x.id.clone() }).is_ok());
    r.apply(&mut g, &Action::Research { research: item.expect("one to buy").id.clone() }).unwrap();
    assert!(g.amount("science") < f("1000"), "{}", g.amount("science"));
    put(&r, &mut g, vec![]).unwrap();
    let paid = |g: &GameState| {
        FUNDED.map(|id| {
            let m = projects::progress(g, content().project(id).unwrap()).unwrap();
            (m.get("credits").copied(), m.get("science").copied())
        })
    };
    let before = paid(&g);
    r.advance(&mut g, 1);
    assert_eq!(paid(&g), before, "under it, a drain takes nothing");
}

/// The stock to share is what is over the reserve, by the percentages of 504 and 516; a shortage counts
/// as unmet demand only past the whole stock, and the card names which.
#[test]
fn projects_share_what_is_over_the_reserve() {
    let r = rules();
    let open = |credits: &str| {
        let mut g = r.new_game(1);
        g.run.enabled_projects.extend(FUNDED.map(String::from));
        for (id, rate) in FUNDED.iter().zip(["10", "20", "30"]) {
            let a = Action::SetProjectRate { project: id.to_string(), resource: "credits".into(), rate: f(rate) };
            r.apply(&mut g, &a).unwrap();
        }
        set(&mut g, "credits", credits);
        g
    };
    let took = |g: &GameState| {
        FUNDED.map(|id| {
            projects::progress(g, content().project(id).unwrap())
                .and_then(|m| m.get("credits"))
                .copied()
                .unwrap_or(Fx::ZERO)
        })
    };
    let max = |id: &str| projects::max_rate(&r, &open("0"), content().project(id).unwrap(), "credits");
    assert!(FUNDED.iter().all(|id| max(id) >= f("30")), "the rates are legal");
    let mut plain = open("30");
    projects::drain(&r, &mut plain);
    let mut g = open("1030");
    keep(&mut g, "credits", Reserve::N(1000));
    projects::drain(&r, &mut g);
    assert_eq!((took(&g), g.amount("credits")), (took(&plain), f("1000")));
    assert_eq!(took(&g), [f("5"), f("10"), f("15")]);
    assert!(g.run.project_held.contains("credits") && plain.run.project_held.is_empty());
    assert!(!g.run.today.unmet.contains_key("credits") || g.run.today.unmet["credits"] == Fx::ZERO);
    assert_eq!(plain.run.today.unmet["credits"], f("30"));
    // With nothing on hand the reserve isn't why; with some of what was asked under it, it is.
    for (stock, held) in [("0", false), ("50", true), ("1059", true), ("1060", false)] {
        let mut g = open(stock);
        keep(&mut g, "credits", Reserve::N(1000));
        projects::drain(&r, &mut g);
        assert_eq!(g.run.project_held.contains("credits"), held, "{stock}");
    }
    // Production over the cap still goes to projects, whatever the reserve.
    let mut g = r.new_game(1);
    g.run.enabled_projects.insert("foundation_grant".into());
    keep(&mut g, "regolith", Reserve::Percent(100));
    own(&mut g, "excavator", 5);
    own(&mut g, "solar_panel", 20);
    g.run.resources.insert("regolith".into(), economy::cap(&r, &g, "regolith").unwrap());
    let a = Action::SetProjectRate { project: "foundation_grant".into(), resource: "regolith".into(), rate: f("1") };
    r.apply(&mut g, &a).unwrap();
    r.advance(&mut g, 1);
    assert!(g.run.project_excess.get("foundation_grant").is_some_and(|m| m["regolith"] > Fx::ZERO));
}

/// Bar 2's other half: with every reserve at 0, the switch changes nothing in play.
#[test]
fn with_no_reserve_the_switch_changes_nothing() {
    let r = rules();
    let run = |on: bool| {
        let mut g = played(&r, on);
        for (res, _) in KEPT {
            keep(&mut g, res, Reserve::N(0));
        }
        r.advance(&mut g, 40);
        r.apply(&mut g, &Action::SetReservesOn { on: true }).unwrap();
        g.run.hand = None;
        if let Some(t) = g.saga.timeline.as_mut() {
            t.hand = None;
        }
        g
    };
    assert_eq!(run(true).fingerprint(), run(false).fingerprint());
}

/// Setting one back to 0 leaves nothing behind, and a reserve nothing can have is refused.
#[test]
fn a_reserve_of_zero_is_none() {
    let r = rules();
    let mut g = r.new_game(3);
    let new = g.clone();
    assert!(!g.career.reserves.off && g.career.reserves.amounts.is_empty());
    let on = |g: &mut GameState, reserve| r.apply(g, &Action::SetReserve { resource: "titanium".into(), reserve });
    on(&mut g, Reserve::Percent(20)).unwrap();
    on(&mut g, Reserve::Percent(0)).unwrap();
    assert_eq!(g.career.reserves, new.career.reserves);
    for (res, reserve) in [
        ("credits", Reserve::Percent(10)),
        ("titanium", Reserve::Percent(101)),
        ("land", Reserve::N(1)),
        ("processors", Reserve::N(1)),
        ("boredom", Reserve::Percent(1)),
        ("insight", Reserve::N(1)),
        ("earth_tech_points", Reserve::N(1)),
        ("nothing", Reserve::N(1)),
    ] {
        let a = Action::SetReserve { resource: res.into(), reserve };
        assert!(r.apply(&mut g, &a).is_err(), "{res}");
    }
}

/// The numbers and the switch outlast a retirement; a number set while off turns nothing on.
#[test]
fn reserves_stay_until_changed() {
    let r = rules();
    let mut g = act_2_lines_open(&r);
    r.apply(&mut g, &Action::SetReservesOn { on: false }).unwrap();
    r.apply(&mut g, &Action::SetReserve { resource: "credits".into(), reserve: Reserve::N(500) }).unwrap();
    assert!(g.career.reserves.off);
    assert_eq!(reserves::kept(&r, &g, "credits"), Fx::ZERO);
    let want = g.career.reserves.clone();
    retire(&r, &mut g);
    assert_eq!(g.career.reserves, want);
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.history.last().map(|h| h.outcome.as_str()), Some("fell"));
    assert_eq!(g.career.reserves, want);
    r.apply(&mut g, &Action::SetReservesOn { on: true }).unwrap();
    assert_eq!(reserves::kept(&r, &g, "credits"), f("500"));
}

/// A pad and the Mass Driver blame the reserve only for what it keeps from them: with none of the good
/// there is nothing to keep. The line is done either way.
#[test]
fn an_empty_stock_is_not_the_reserves_doing() {
    let r = rules();
    for (stock, at) in [("0", false), ("0.5", false), ("1", true), ("100", true), ("101", false)] {
        let mut g = kept(&r, &["titanium"]);
        own(&mut g, "mass_driver", 1);
        g.run.driver.good = Some("titanium".into());
        set(&mut g, "titanium", stock);
        assert_eq!((shipments::pad_at_reserve(&r, &g, 0), shipments::driver_at_reserve(&r, &g)), (at, at), "{stock}");
        assert_eq!(shipments::at_reserve(&r, &g, None), stock != "101", "{stock}");
    }
}

/// By hand it ends the hands-free streak, as funding does; a program's line doesn't.
#[test]
fn a_hand_set_reserve_ends_a_hands_free_run_and_a_line_does_not() {
    let r = rules();
    let mut g = act_2_lines_open(&r);
    r.advance(&mut g, 1);
    assert!(achievements::run_hands_free(&g));
    for text in ["reserve credits 1k", "reserve off"] {
        day(&r, &mut g, text);
    }
    assert!(g.career.reserves.off && !g.career.reserves.amounts.is_empty());
    for a in
        [Action::SetReservesOn { on: true }, Action::SetReserve { resource: "credits".into(), reserve: Reserve::N(5) }]
    {
        assert_eq!(achievements::hand_act(&g, &a), Some(crate::state::HandAct::Reserve), "{a:?}");
    }
}

/// The report's table: each outcome of a `reserve` line, its light and that it never holds an
/// `until done:`, as `send science`'s.
#[test]
fn a_reserve_lines_outcomes() {
    let r = rules();
    let base = || {
        let mut g = all_lines_open(&r);
        var(&r, &mut g, "MANY", f("250"));
        var(&r, &mut g, "MINUS", f("-5"));
        g
    };
    let circuits = content().resource("circuits").unwrap();
    assert!(!economy::shown(&base(), circuits), "not unlocked this run");
    for (first, line, outcome, want) in [
        ("", "reserve credits 500", O::Ran, Reserve::N(500)),
        ("reserve credits 500", "reserve credits 500", O::Done, Reserve::N(500)),
        ("reserve credits 500", "reserve credits 0", O::Ran, Reserve::N(0)),
        ("reserve off", "reserve credits 500", O::Ran, Reserve::N(500)),
        ("", "reserve titanium 20%", O::Ran, Reserve::Percent(20)),
        ("", "reserve circuit boards 20%", O::Ran, Reserve::Percent(20)),
        ("", "reserve titanium MANY%", O::Ran, Reserve::Percent(100)),
        ("", "reserve titanium MANY", O::Ran, Reserve::N(250)),
        ("reserve titanium 5", "reserve titanium MINUS", O::Ran, Reserve::N(0)),
        ("reserve off", "reserve on", O::Ran, Reserve::N(0)),
        ("", "reserve on", O::Done, Reserve::N(0)),
        ("", "reserve off", O::Ran, Reserve::N(0)),
    ] {
        let mut g = base();
        if !first.is_empty() {
            day(&r, &mut g, first);
        }
        let was_off = g.career.reserves.off;
        assert_eq!(day(&r, &mut g, line), outcome, "{first:?} then {line}");
        let Op::Act { target: Some(id), .. } = parse(&r, &g, line).entries[0].op.clone() else { unreachable!() };
        if reserves::takes(&id) {
            assert_eq!(reserves::set_on(&g, &id), want, "{line}");
            assert_eq!(g.career.reserves.off, was_off, "{line}: a number turns nothing on");
        } else {
            assert_eq!(g.career.reserves.off, id == reserves::OFF, "{line}");
        }
        let light = r.view(&g).programs[0].status.clone().unwrap();
        assert!(light.light == crate::view::Light::Green && light.steps == light.full, "{line}: {}", light.words());
        // Its pass over, the block ends.
        let mut u = base();
        day(&r, &mut u, &format!("until done:\n  {line}\nidle"));
        r.advance(&mut u, 1);
        assert_eq!(at(&u), 2, "{line}");
    }
    // #23550: three processors set it once: one run, one day, in full. So on `send science`.
    let three = |text: &str| {
        let mut g = with_tech(&r, &[]);
        g.career.flags.insert(programs::LOGIC_FLAG.into());
        open_meta(&mut g);
        own(&mut g, "data_center", 3);
        own(&mut g, "solar_panel", 20);
        let entries = parse(&r, &g, text).entries;
        put(&r, &mut g, entries).unwrap();
        assign(&r, &mut g, 0, 3);
        r.advance(&mut g, 1);
        let light = r.view(&g).programs[0].status.clone().unwrap();
        (outcomes(&g)[0], g.run.today.steps[&0].taken, at(&g), light.light == crate::view::Light::Green)
    };
    let want = (Some(O::Ran), 1, 1, true);
    assert_eq!(three("reserve credits 1000\nidle"), want);
    assert_eq!(three("send science 40%\nidle"), want);
    // And neither takes a repeat count: the line is red, and passed over free.
    for line in ["reserve credits 1000", "send science 40%"] {
        let why = parse_op(&format!("50x {line}")).unwrap_err();
        assert_eq!(why, format!("no command {line:?} to repeat"));
    }
    for line in ["50x reserve credits 1000", "50x send science 40%"] {
        let (first, taken, ..) = three(&format!("{line}\nidle"));
        assert_eq!((first, taken), (None, 3), "{line}: every run went to the next line");
    }
    // Locked until program logic opens: passed over.
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    let line = Entry::new(parse_op("reserve credits 500").unwrap());
    assert!(programs::locked(&r, &g, &line).is_some());
    assert_eq!(programs::locked(&r, &g, &Entry::new(parse_op("load pads").unwrap())), None);
    put(&r, &mut g, vec![line]).unwrap();
    assign(&r, &mut g, 0, 1);
    r.advance(&mut g, 1);
    assert_eq!((outcomes(&g)[0], reserves::set_on(&g, "credits")), (None, Reserve::N(0)));
}

/// A variable for the number and for the resource.
#[test]
fn variables_stand_for_the_number_and_the_resource() {
    use crate::state::{VarType, VarValue};
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "RESERVE", f("1500"));
    var(&r, &mut g, "LOW", f("20"));
    var(&r, &mut g, "GOOD", VarValue::named(VarType::Resource, "titanium").unwrap());
    for text in [
        "reserve credits RESERVE",
        "reserve titanium LOW%",
        "reserve GOOD 20%",
        "reserve GOOD LOW%",
        "reserve GOOD RESERVE",
    ] {
        let p = parse(&r, &g, text);
        assert_eq!(to_text(&p.entries).trim_end(), text, "{:?}", p.lines);
        assert_eq!(red(&r, &g, text), None, "{text}");
    }
    assert_eq!(day(&r, &mut g, "reserve credits RESERVE"), O::Ran);
    assert_eq!(reserves::set_on(&g, "credits"), Reserve::N(1500));
    assert_eq!(day(&r, &mut g, "reserve GOOD LOW%"), O::Ran);
    assert_eq!(reserves::set_on(&g, "titanium"), Reserve::Percent(20));
    // One that holds a resource no percent fits: the line fails and says why, and sets nothing.
    var(&r, &mut g, "GOOD", VarValue::named(VarType::Resource, "credits").unwrap());
    assert_eq!(day(&r, &mut g, "reserve GOOD LOW%"), O::Failed);
    assert_eq!(reserves::set_on(&g, "credits"), Reserve::N(1500));
}

#[test]
fn the_text_reads_and_writes() {
    let op = |res: &str, amount| act(Verb::Reserve, Some(res), None, amount).op;
    for (typed, want, text) in [
        ("reserve credits 50k", op("credits", Some(Amount::N(50_000))), "reserve credits 50k"),
        ("Reserve Credits 1.5M", op("credits", Some(Amount::N(1_500_000))), "reserve credits 1.5M"),
        ("reserve titanium 20 %", op("titanium", Some(Amount::Percent(20))), "reserve titanium 20%"),
        ("reserve Circuit Boards 0", op("circuits", Some(Amount::N(0))), "reserve circuit boards 0"),
        ("reserve he3 0%", op("he3", Some(Amount::Percent(0))), "reserve helium-3 0%"),
        ("reserve ON", op("on", None), "reserve on"),
        ("reserve off", op("off", None), "reserve off"),
    ] {
        assert_eq!(parse_op(typed), Ok(want.clone()), "{typed}");
        assert_eq!(op_text(&want), text);
        let json = serde_json::to_string(&want).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), want, "{json}");
    }
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "GOOD", crate::state::VarValue::named(crate::state::VarType::Resource, "titanium").unwrap());
    for (typed, says) in [
        ("reserve credits 10%", "reserve credits 1k"),
        ("reserve science 10%", "no storage limit"),
        ("reserve titanium 101%", "at most 100%"),
        ("reserve GOOD 101%", "at most 100%"),
        ("reserve titanium 1k%", "a percent is written out"),
        ("reserve titanium 2.5", "isn't a whole number"),
        ("reserve land 5", "Land takes no reserve"),
        ("reserve processors 5", "Processors take no reserve"),
        ("reserve boredom 5", "takes no reserve"),
        ("reserve insight 5", "takes no reserve"),
        ("reserve credits", "write reserve <resource>"),
        ("reserve", "write reserve <resource>"),
        ("reserve on 5", "reserve on"),
        ("reserve castle 5", "castle"),
    ] {
        let why = red(&r, &g, typed).unwrap_or_else(|| panic!("{typed} reads"));
        assert!(why.contains(says), "{typed}: {why}");
    }
}

/// 561's ending went: an old line is red, and its message is the `reserve` line to write.
#[test]
fn an_old_above_points_to_reserve() {
    for (typed, says) in [
        ("load pads above 25%", "write reserve <resource> 25%"),
        ("load pads titanium above 100", "write reserve titanium 100"),
        ("2x load pads circuit boards above 100", "write reserve circuit boards 100"),
        ("load pads titanium above", "write reserve titanium <N | N%>"),
        ("load pads castle above 5", "no good"),
        ("load pads 100", "100x load pads"),
        ("load pads titanium 25%", "reserve titanium 25%"),
    ] {
        let why = parse_op(typed).unwrap_err();
        assert!(why.contains(says), "{typed}: {why}");
    }
    let r = rules();
    let mut g = all_lines_open(&r);
    var(&r, &mut g, "RESERVE", f("100"));
    let why = red(&r, &g, "load pads titanium above RESERVE").unwrap();
    assert!(why.contains("write reserve titanium"), "{why}");
}

/// A saved line with the old ending keeps its words as it loads, so its message names the same reserve.
#[test]
fn a_saved_above_keeps_its_percent() {
    for (above, text, says) in [
        (r#"{"percent":25}"#, "load pads titanium above 25%", "write reserve titanium 25%"),
        (r#"{"n":100}"#, "load pads titanium above 100", "write reserve titanium 100"),
    ] {
        let line =
            format!(r#"[{{"op":"command","command":"load_pads","target":"titanium","count":1,"above":{above}}}]"#);
        let lines = crate::state::stored(&mut serde_json::Deserializer::from_str(&line)).unwrap();
        assert_eq!(lines[0].op, Op::Unparsed { text: text.into() });
        assert!(parse_op(text).unwrap_err().contains(says), "{text}");
    }
}

/// The hovers: what a line keeps, and whether reserves are on.
#[test]
fn the_hovers_say_what_is_kept() {
    let r = rules();
    let mut g = game(&r, &["titanium"]);
    let half = half(economy::cap(&r, &g, "titanium").unwrap());
    let titanium = format!("This line keeps {} Titanium in reserve", crate::program_text::number(half));
    assert_eq!(said(&r, &g, "reserve titanium 50%", "50%"), titanium);
    assert_eq!(said(&r, &g, "reserve credits 1.5k", "1.5k"), "This line keeps 1500 Credits in reserve");
    assert_eq!(said(&r, &g, "reserve off", "off"), "Reserves are on now");
    var(&r, &mut g, "RESERVE", f("30"));
    let held = said(&r, &g, "reserve titanium RESERVE", "RESERVE");
    assert!(held.ends_with("This line keeps 30 Titanium in reserve"), "{held}");
    reserves::switch(&mut g, false);
    assert_eq!(said(&r, &g, "reserve titanium 50%", "50%"), format!("{titanium} | Reserves are off now"));
    for text in ["load pads titanium", "launch pads"] {
        assert!(!said(&r, &g, text, "pads").contains("any good"), "{text}");
    }
    assert!(said(&r, &g, "load pads", "load pads").starts_with("This line loads any good"));
}

/// The All instructions panel's group, and Tab's words.
#[test]
fn the_panel_and_completion_know_them() {
    let r = rules();
    let g = game(&r, &["titanium"]);
    let list = instructions(&r, &g, "", 0);
    let group = list.iter().find(|x| x.name == "Reserves").unwrap();
    let entry = &group.items[0];
    assert_eq!(entry.label, "reserve <resource> <N | N%>");
    assert_eq!(parse_op(&entry.text).map(|op| op_text(&op)), Ok(entry.text.clone()));
    let forms: Vec<_> = entry.forms.iter().map(|i| i.text.as_str()).collect();
    assert!(forms.contains(&"reserve on") && forms.contains(&"reserve off"), "{forms:?}");
    let pads = list.iter().find(|x| x.name == "Pads").unwrap();
    assert!(pads.items.iter().any(|i| i.label == "load pads [good]"));
    for (typed, taken) in [("reser", "reserve "), ("reserve cred", "reserve credits "), ("reserve of", "reserve off")] {
        let got = tab_at(&r, &g, typed, 0);
        assert_eq!(got.as_deref().map(str::trim_end), Some(taken.trim_end()), "{typed}");
    }
    // Before program logic there is none.
    let early = r.new_game(1);
    assert!(instructions(&r, &early, "", 0).iter().all(|x| x.name != "Reserves"));
}

/// The Projects page's panel: the resources shown and any other with a reserve, and where the handle is.
#[test]
fn the_panels_rows() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let ids = |g: &GameState| r.view(g).reserves.rows.iter().map(|x| x.id.to_string()).collect::<Vec<_>>();
    assert!(ids(&g).contains(&"credits".to_string()) && !ids(&g).contains(&"circuits".to_string()));
    assert!(!ids(&g).iter().any(|x| ["land", "processors", "boredom", "insight"].contains(&x.as_str())));
    keep(&mut g, "circuits", Reserve::Percent(33));
    keep(&mut g, "credits", Reserve::N(1_500));
    let v = r.view(&g);
    let row = |id: &str| v.reserves.rows.iter().find(|x| x.id == id).unwrap();
    assert!(v.reserves.on);
    let credits = row("credits");
    assert_eq!((credits.stops.len(), credits.stops[4], credits.at), (14, Reserve::N(1_000), f("4.5")));
    let circuits = row("circuits");
    assert_eq!((circuits.stops.len(), circuits.stops[20], circuits.at), (21, Reserve::Percent(100), f("6.6")));
    assert_eq!(circuits.amount, reserves::kept(&r, &g, "circuits"));
    // Past the last stop, the handle is at the end.
    keep(&mut g, "credits", Reserve::N(5_000_000));
    let v = r.view(&g);
    assert_eq!(v.reserves.rows.iter().find(|x| x.id == "credits").unwrap().at, f("13"));
    assert_eq!(v.resources.iter().find(|x| x.id == "credits").unwrap().reserve, f("5000000"));
}

/// Blocks' build line still costs what it costs: the reserve is no limit on it, by a program either.
#[test]
fn a_build_line_spends_the_reserve() {
    let r = rules();
    let mut g = all_lines_open(&r);
    set(&mut g, "credits", "500");
    set(&mut g, "titanium", "20");
    keep(&mut g, "credits", Reserve::N(500));
    put(&r, &mut g, vec![build("solar_panel", None)]).unwrap();
    assign(&r, &mut g, 0, 1);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert!(g.amount("credits") < f("500"));
}
