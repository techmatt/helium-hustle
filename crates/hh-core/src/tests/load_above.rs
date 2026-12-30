//! (561) `load pads [good] above <N | N%>`: a reserve kept while loading
//! (docs/rules/shipments.md, *Loading*).

use super::complete::tab_at;
use super::program_hovers::said;
use super::support::{at, own, put, var, write};
use super::{all_lines_open, f, outcomes, rules, set};
use crate::modules::{economy, programs};
use crate::program_text::{instructions, op_text, parse, parse_op, to_text};
use crate::state::{Above, Entry, GameState, LineOutcome as O, Op, ResultKind as K, UpTo};
use crate::{Fx, Rules};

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

fn cargo(g: &GameState) -> Vec<Fx> {
    g.run.pads.iter().map(|p| p.cargo).collect()
}

/// One day of `text`, by one processor.
fn day(r: &Rules, g: &mut GameState, text: &str) -> O {
    write(r, g, text);
    r.apply(g, &crate::Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.advance(g, 1);
    outcomes(g)[0].expect("ran")
}

/// Matt's case: stock 102, a Load of 4, `above 100`: 2 aboard, 100 left, and the rest of the Load
/// goes on to the next pad's good, over its own reserve.
#[test]
fn a_load_stops_at_the_reserve_and_passes_the_rest_on() {
    let r = rules();
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "500");
    assert_eq!(day(&r, &mut g, "load pads above 100"), O::Ran);
    assert_eq!(cargo(&g), [f("2"), f("2")]);
    assert_eq!((g.amount("he3"), g.amount("titanium")), (f("100"), f("498")));
    // The next good short of it too: what is over goes, no more.
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "101");
    assert_eq!(day(&r, &mut g, "load pads above 100"), O::Ran);
    assert_eq!(cargo(&g), [f("2"), f("1")]);
    // A line without it takes the whole Load from the first good, as ever.
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "500");
    assert_eq!(day(&r, &mut g, "load pads"), O::Ran);
    assert_eq!(cargo(&g), [f("4"), Fx::ZERO]);
}

/// Two pads of one good share what is over the line.
#[test]
fn a_second_pad_of_the_good_never_takes_the_reserve() {
    let r = rules();
    let mut g = game(&r, &["he3", "he3"]);
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    g.run.pads[0].cargo = cap - Fx::ONE;
    set(&mut g, "he3", "102");
    assert_eq!(day(&r, &mut g, "load pads above 100"), O::Ran);
    assert_eq!(cargo(&g), [cap, Fx::ONE]);
    assert_eq!(g.amount("he3"), f("100"));
}

/// A named good's line passes nothing to another good.
#[test]
fn a_named_good_passes_nothing_on() {
    let r = rules();
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "102");
    set(&mut g, "titanium", "500");
    assert_eq!(day(&r, &mut g, "load pads helium-3 above 100"), O::Ran);
    assert_eq!(cargo(&g), [f("2"), Fx::ZERO]);
    assert_eq!(g.amount("titanium"), f("500"));
    assert_eq!(day(&r, &mut g, "load pads helium-3 above 100"), O::Done);
    assert_eq!(cargo(&g), [f("2"), Fx::ZERO]);
}

/// `N%` is of each good's own storage, as it is when the line runs.
#[test]
fn a_percent_follows_the_goods_storage() {
    let r = rules();
    let mut g = game(&r, &["he3", "circuits"]);
    let cap = |g: &GameState, good: &str| economy::cap(&r, g, good).unwrap();
    let (he3, circuits) = (cap(&g, "he3"), cap(&g, "circuits"));
    assert_ne!(he3, circuits);
    let half = |x: Fx| x.mul_div(f("50"), f("100"));
    g.run.resources.insert("he3".into(), half(he3) + Fx::ONE);
    g.run.resources.insert("circuits".into(), half(circuits) + Fx::ONE);
    assert_eq!(day(&r, &mut g, "load pads above 50%"), O::Ran);
    assert_eq!(cargo(&g), [Fx::ONE, Fx::ONE]);
    // More storage, the same stock: the line is higher now, so nothing is over it.
    g.run.resources.insert("he3".into(), half(he3) + Fx::ONE);
    own(&mut g, "storage_depot", 3);
    assert!(cap(&g, "he3") > he3);
    assert_eq!(day(&r, &mut g, "load pads helium-3 above 50%"), O::Done);
    let grown = half(cap(&g, "he3"));
    g.run.resources.insert("he3".into(), grown + Fx::ONE);
    assert_eq!(day(&r, &mut g, "load pads helium-3 above 50%"), O::Ran);
    assert_eq!(g.amount("he3"), grown);
}

/// The goods go in the loading priority's order, a `prioritize` line's too (560).
#[test]
fn the_order_is_the_loading_prioritys() {
    let r = rules();
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "500");
    set(&mut g, "titanium", "103");
    day(&r, &mut g, "prioritize titanium\nload pads above 100");
    r.advance(&mut g, 1);
    assert_eq!(cargo(&g), [Fx::ONE, f("3")]);
}

/// Amendment #20506: at the line it is done as `build ... up to N` at N is: its day, no costs or
/// boredom, counted in full, and `until done:` ends on it. With no pad ready it is the wait it was.
#[test]
fn nothing_over_the_line_is_done() {
    let r = rules();
    let mut g = game(&r, &["he3", "titanium"]);
    set(&mut g, "he3", "100");
    set(&mut g, "titanium", "30");
    let mut bare = g.clone();
    put(&r, &mut bare, vec![]).unwrap();
    r.advance(&mut bare, 1);
    let mut h = g.clone();
    assert_eq!(day(&r, &mut h, "load pads above 100\nidle"), O::Done);
    assert_eq!(h.run.resources, bare.run.resources, "no costs, no boredom");
    assert_eq!(at(&h), 1, "its day");
    let light = r.view(&h).programs[0].status.clone().unwrap();
    assert!(light.steps == light.full && !light.words().contains("no pad ready"), "{}", light.words());
    assert_eq!(h.run.programs[0].results.get(0).unwrap().kind, K::Success);

    let mut u = g.clone();
    day(&r, &mut u, "until done:\n  load pads above 100\nidle");
    r.advance(&mut u, 2);
    assert_eq!(outcomes(&u)[2], Some(O::Ran), "past the loop");

    // A repeated line counts only the days that loaded.
    let mut u = g.clone();
    set(&mut u, "he3", "102");
    day(&r, &mut u, "2x load pads above 100\nidle");
    r.advance(&mut u, 1);
    let x = r.view(&u).programs[0].results[0].clone().unwrap();
    assert_eq!((x.kind, x.ran, x.done), (K::Success, Some(1), Some(2)));

    for p in &mut g.run.pads {
        p.cooldown = 5;
    }
    assert_eq!(day(&r, &mut g, "load pads above 100"), O::Done);
    let light = r.view(&g).programs[0].status.clone().unwrap();
    assert!(light.words().contains("no pad ready"), "{}", light.words());
    assert_eq!(g.run.programs[0].results.get(0).unwrap().kind, K::Skipped);
}

/// Amendment #20569: `above N` is a limit, not a goal, and no pad line holds an `until done:`.
#[test]
fn no_pad_line_holds_an_until_done() {
    let r = rules();
    let mut g = game(&r, &["he3", "titanium"]);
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
    // One Load ran, stock still over the line and room aboard.
    let (ended, u) = rounds(&g, "  load pads above 100");
    assert!(ended && u.amount("he3") > f("100") && u.run.pads[1].cargo == Fx::ZERO);
    // An `if` that skips it: no goal unmet.
    let mut u = g.clone();
    day(&r, &mut u, "until done:\n  if he3 < 0:\n    load pads above 100\nidle");
    r.advance(&mut u, 1);
    assert_eq!(at(&u), 3);
    // Short of energy, in every form; another command short of it goes round.
    set(&mut g, "energy", "0");
    for line in ["load pads", "load pads he3", "load pads above 100", "launch pads"] {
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
        h.run.pads[0].cargo = crate::modules::shipments::pad_capacity(&r, g);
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
    let cost = crate::content::content().command("load_pads").unwrap().costs["energy"];
    set(&mut h, "energy", &cost.to_string());
    own(&mut h, "data_center", 2);
    write(&r, &mut h, "load pads\nidle");
    r.apply(&mut h, &crate::Action::SetProcessors { program: 0, processors: 2 }).unwrap();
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

/// A variable for the number, beside one for the count; `LOW%` too.
#[test]
fn a_variable_stands_for_the_number() {
    let r = rules();
    let mut g = game(&r, &["he3"]);
    var(&r, &mut g, "RESERVE", f("100"));
    var(&r, &mut g, "LOW", f("50"));
    var(&r, &mut g, "BATCH", f("2"));
    for text in ["load pads above RESERVE", "BATCH x load pads helium-3 above RESERVE", "2x load pads above LOW%"] {
        let p = parse(&r, &g, text);
        assert_eq!(to_text(&p.entries).trim_end(), text, "{:?}", p.lines);
    }
    set(&mut g, "he3", "102");
    assert_eq!(day(&r, &mut g, "BATCH x load pads above RESERVE"), O::Ran);
    assert_eq!((g.amount("he3"), g.run.programs[0].step), (f("100"), 1));
    var(&r, &mut g, "RESERVE", f("4000000000"));
    assert_eq!(day(&r, &mut g, "load pads above RESERVE%"), O::Done, "past any stock");
}

#[test]
fn the_text_reads_and_writes() {
    let op = |good: Option<&str>, count, above| match Op::command("load_pads", good, count) {
        Op::Command { command, target, count, up_to_rank, .. } => {
            Op::Command { command, target, count, up_to_rank, above: Some(above) }
        }
        op => op,
    };
    let (n, pct) = (|n| Above::N(UpTo::N(n)), |n| Above::Percent(UpTo::N(n)));
    for (typed, want, text) in [
        ("load pads above 25%", op(None, 1, pct(25)), "load pads above 25%"),
        ("load pads all above 25 %", op(None, 1, pct(25)), "load pads above 25%"),
        ("load_pads above 100", op(None, 1, n(100)), "load pads above 100"),
        ("Load Pads Circuit Boards above 100", op(Some("circuits"), 1, n(100)), "load pads circuit boards above 100"),
        ("2x load pads above 25%", op(None, 2, pct(25)), "2x load pads above 25%"),
        ("3 x load pads he3 above 5", op(Some("he3"), 3, n(5)), "3x load pads helium-3 above 5"),
    ] {
        assert_eq!(parse_op(typed), Ok(want.clone()), "{typed}");
        assert_eq!(op_text(&want), text);
        let json = serde_json::to_string(&want).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), want, "{json}");
    }
    let json = serde_json::to_string(&op(None, 1, pct(25))).unwrap();
    assert_eq!(json, r#"{"op":"command","command":"load_pads","count":1,"above":{"percent":25}}"#);

    for (typed, says) in [
        ("launch pads above 25%", "above belongs to load pads"),
        ("launch above 25%", "above belongs to load pads"),
        ("2x launch pads titanium above 3", "above belongs to load pads"),
        ("load pads 100", "load pads above 100"),
        ("load pads 100", "100x load pads"),
        ("load pads 25%", "load pads above 25%"),
        ("load pads circuit boards 25%", "load pads circuit boards above 25%"),
        ("2x load pads circuit boards 100", "load pads circuit boards above 100"),
        ("load pads 25 %", "load pads above 25%"),
        ("load pads circuit boards 25 %", "load pads circuit boards above 25%"),
        ("load pads above 100 200", "above takes one number"),
        ("load pads castle above 5", "no good"),
        ("load pads above", "above takes one number"),
        ("load pads above 2.5", "isn't a whole number"),
    ] {
        let why = parse_op(typed).unwrap_err();
        assert!(why.contains(says), "{typed}: {why}");
    }
}

/// Amendment #20528: locked until program logic opens, with a named good's reason.
#[test]
fn a_reserve_waits_for_program_logic() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    let line = |text: &str| Entry::new(parse_op(text).unwrap());
    assert_eq!(programs::locked(&r, &g, &line("load pads")), None);
    let why = programs::locked(&r, &g, &line("load pads above 25%"));
    assert!(why.is_some());
    assert_eq!(why, programs::locked(&r, &g, &line("load pads titanium")));
    // Refused on any other command.
    let mut launch = line("load pads above 25%");
    if let Op::Command { command, .. } = &mut launch.op {
        *command = "launch_pads".into();
    }
    assert!(put(&r, &mut g, vec![launch]).unwrap_err().to_string().contains("above belongs to load pads"));
}

/// The hovers: what stays, in each good's own numbers for a percent, and that a plain line loads any.
#[test]
fn the_hovers_say_what_stays() {
    let r = rules();
    let mut g = game(&r, &["titanium", "circuits"]);
    let caps = [("titanium", "Titanium"), ("circuits", "Circuit Boards")].map(|(id, name)| {
        let half = economy::cap(&r, &g, id).unwrap().mul_div(f("50"), f("100"));
        format!("Keeps {} {name} in reserve now", crate::program_text::number(half))
    });
    let each = format!("Keeps 50% of each good's storage in reserve | {}", caps.join(" | "));
    assert_eq!(said(&r, &g, "load pads above 50%", "50%"), each);
    assert_eq!(said(&r, &g, "load pads titanium above 50%", "above"), caps[0]);
    assert_eq!(said(&r, &g, "2x load pads above 100", "100"), "Keeps 100 of each good in reserve");
    var(&r, &mut g, "RESERVE", f("30"));
    assert_eq!(said(&r, &g, "load pads titanium above RESERVE", "above"), "Keeps 30 Titanium in reserve now");
    var(&r, &mut g, "ABOVE", f("7"));
    assert_eq!(said(&r, &g, "load pads titanium above ABOVE", "above"), "Keeps 7 Titanium in reserve now");
    assert_eq!(said(&r, &g, "load pads above 25 %", "above"), said(&r, &g, "load pads above 25%", "above"));
    for text in ["load pads", "load pads above 100"] {
        assert!(said(&r, &g, text, "load pads").starts_with("Loads any good"), "{text}");
    }
    for text in ["load pads titanium", "launch pads"] {
        assert!(!said(&r, &g, text, "pads").contains("any good"), "{text}");
    }
}

/// One entry, its card its own, and Tab goes on to `above`.
#[test]
fn the_panel_has_one_entry() {
    let r = rules();
    let g = game(&r, &["titanium"]);
    let list = instructions(&r, &g, "", 0);
    let pads = list.iter().find(|x| x.name == "Pads").unwrap();
    let load: Vec<_> = pads.items.iter().filter(|i| i.label.starts_with("load pads")).collect();
    assert_eq!(load.len(), 1);
    assert_eq!((load[0].label.as_str(), load[0].text.as_str()), ("load pads [good] [above N | N%]", "load pads"));
    assert!(load[0].forms.is_empty());
    for (typed, taken) in [("load pads a", "load pads above "), ("load pads titanium ab", "load pads titanium above ")]
    {
        assert_eq!(tab_at(&r, &g, typed, 0).as_deref(), Some(taken), "{typed}");
    }
}
