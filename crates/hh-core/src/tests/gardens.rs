//! The Meditation Gardens' shared effectiveness (587, Matt; docs/rules/buildings.md, *The Gardens'
//! effectiveness*): what they were paid, not which are on as a Dream runs.

use super::support::{assign, lines, own, retire};
use super::{act_2_lines_open, f, rules, set};
use crate::modules::dream;
use crate::{Action, Fx, GameState, Rules};

const GARDEN: &str = "meditation_garden";

/// `n` Gardens in an Act 2 run with no other building that takes energy.
fn with_gardens(r: &Rules, n: u32) -> GameState {
    let mut g = act_2_lines_open(r);
    for b in g.run.buildings.values_mut() {
        b.active = 0;
    }
    own(&mut g, GARDEN, n);
    g
}

/// A day with energy to spare and boredom far from its cap.
fn day(r: &Rules, g: &mut GameState) {
    set(g, "energy", "500");
    set(g, "boredom", "100");
    r.advance(g, 1);
}

fn switch(r: &Rules, g: &mut GameState, on: u32) {
    r.apply(g, &Action::SetActive { building: GARDEN.into(), active: on }).unwrap();
}

/// The card's note, and Dream's relief hover's line for the Gardens.
fn said(r: &Rules, g: &GameState) -> (Option<String>, Option<String>) {
    let v = r.view(g);
    let math = v.commands.iter().find(|c| c.id == "dream").unwrap().boredom_math.as_ref().unwrap().clone();
    assert_eq!(math.value, -dream::relief(r, g));
    let line = math.factors.into_iter().find(|x| x.label.contains("Garden")).map(|x| x.label);
    ((*v.building(GARDEN).unwrap().effectiveness_note).clone(), line)
}

fn card(r: &Rules, g: &GameState) -> String {
    said(r, g).0.unwrap()
}

/// Done-when (652, Matt): Gardens, the rank and the talent multiply to 3.48, where they made 6.84;
/// with none of them a Dream relieves 1. The card shows the same, each part by name.
#[test]
fn one_dream_with_four_gardens_the_talent_and_rank_9_relieves_3_48() {
    let r = rules();
    let mut g = with_gardens(&r, 0);
    super::set_rank(&r, &mut g, "humanist", 0);
    assert_eq!(dream::relief(&r, &g), Fx::ONE);
    own(&mut g, GARDEN, 4);
    assert_eq!(dream::relief(&r, &g), f("2"));
    super::set_rank(&r, &mut g, "humanist", 9);
    super::support::hold(&mut g, "serenity-sleep", Some(0));
    assert_eq!(dream::effectiveness(&g), Fx::ONE);
    assert_eq!(dream::relief(&r, &g), f("3.48"));
    let v = r.view(&g);
    let math = v.commands.iter().find(|c| c.id == "dream").unwrap().boredom_math.as_ref().unwrap();
    assert_eq!((math.base, math.value), (f("-1"), f("-3.48")));
    let factors: Vec<(bool, Fx)> = math.factors.iter().map(|x| (x.add, x.value)).collect();
    assert_eq!(factors, [(true, f("-1")), (false, f("1.45")), (false, f("1.2"))]);
}

#[test]
fn powered_gardens_stay_at_full_and_say_nothing() {
    let r = rules();
    let mut g = with_gardens(&r, 4);
    let plain = (None, Some("4 Meditation Gardens".to_string()));
    assert_eq!(said(&r, &g), plain);
    for _ in 0..5 {
        day(&r, &mut g);
    }
    assert_eq!((dream::effectiveness(&g), dream::gardens(&g)), (Fx::ONE, f("1")));
    assert_eq!(said(&r, &g), plain);
    // One more, before and after its first day: no warm-up.
    own(&mut g, GARDEN, 5);
    assert_eq!(dream::gardens(&g), f("1.25"));
    assert_eq!(said(&r, &g), (None, Some("5 Meditation Gardens".into())));
    day(&r, &mut g);
    assert_eq!((dream::effectiveness(&g), said(&r, &g).0), (Fx::ONE, None));
}

/// 577's finding: A turns every Garden on, B dreams, C turns them all off, in tab order.
#[test]
fn on_dream_off_loses_a_tenth_of_the_effect_a_day() {
    let r = rules();
    let mut g = with_gardens(&r, 4);
    own(&mut g, "data_center", 3);
    g.run.research.insert("dream_protocols".into());
    for (i, text) in ["run meditation garden all", "dream", "run meditation garden 0"].iter().enumerate() {
        let entries = lines(&r, &g, text);
        r.apply(&mut g, &Action::SetProgram { program: i as u32, entries }).unwrap();
        assign(&r, &mut g, i as u32, 1);
    }
    switch(&r, &mut g, 0);
    let mut left = f("1");
    for d in 0..30 {
        set(&mut g, "he3", "50");
        assert_eq!(dream::gardens(&g), left, "day {d}");
        let was = g.run.stats.dream_relief;
        let relief = dream::relief(&r, &g);
        day(&r, &mut g);
        assert_eq!(g.run.stats.dream_relief - was, relief, "day {d}: the Dream ran at the day before's share");
        assert!(!g.run.today.flows["energy"].contains_key("building:meditation_garden"));
        let now = dream::gardens(&g);
        assert!(super::support::near(now, left * f("0.9"), f("0.00001")), "day {d}: {left} to {now}");
        left = now;
    }
    assert!(left < f("0.05"), "{left}");
}

#[test]
fn every_other_day_settles_around_half() {
    let r = rules();
    let mut g = with_gardens(&r, 2);
    for d in 0..80 {
        switch(&r, &mut g, if d % 2 == 0 { 2 } else { 0 });
        day(&r, &mut g);
        if d >= 60 {
            let e = dream::effectiveness(&g);
            assert!(e > f("0.45") && e < f("0.55"), "day {d}: {e}");
        }
    }
}

#[test]
fn a_week_off_reads_48_percent_then_climbs_back_and_snaps_to_full() {
    let r = rules();
    let mut g = with_gardens(&r, 4);
    // Off by hand at 100%: nothing to say until a day goes unpaid.
    switch(&r, &mut g, 0);
    assert_eq!(said(&r, &g), (None, Some("4 Meditation Gardens".into())));
    for _ in 0..7 {
        day(&r, &mut g);
    }
    let off = "at 48%, falling to 0% while any are off or short of energy";
    assert_eq!(said(&r, &g), (Some(format!("Gardens {off}")), Some(format!("4 Meditation Gardens {off}"))));
    // The card's per-Garden line shrinks with it, the percentage in its math.
    let v = r.view(&g);
    let item = v.building(GARDEN).unwrap().effects[0].items[0].clone();
    let math = item.math.unwrap();
    assert_eq!(math.factors.last().unwrap().label, format!("Gardens {off}"));
    assert!(math.value > f("-0.25") * f("0.5") * crate::modules::ideology::tool_factor(&r, &g, "humanist"));
    // Switched on, the words turn before a day passes.
    set(&mut g, "energy", "500");
    switch(&r, &mut g, 4);
    assert_eq!(card(&r, &g), "Gardens at 48%, rising to 100% while powered");
    let mut days = 0;
    while dream::effectiveness(&g) < Fx::ONE {
        let was = dream::effectiveness(&g);
        day(&r, &mut g);
        days += 1;
        let e = dream::effectiveness(&g);
        assert!(e > was && days < 60);
        assert!(e == Fx::ONE || e < f("0.985"), "never sits at 99%: {e}");
    }
    assert_eq!(said(&r, &g), (None, Some("4 Meditation Gardens".into())));
}

/// Amendment #21240: a shortage counts the exact fraction of the energy all the Gardens need.
#[test]
fn a_shortage_counts_the_fraction_paid() {
    let r = rules();
    let mut g = with_gardens(&r, 3);
    own(&mut g, "solar_panel", 0);
    set(&mut g, "energy", "3");
    r.advance(&mut g, 1);
    assert_eq!(dream::paid_share(&g), Some(f("0.5")));
    assert_eq!(dream::effectiveness(&g), f("0.95"));
    // No energy at all pays nothing.
    set(&mut g, "energy", "0");
    r.advance(&mut g, 1);
    assert_eq!(dream::paid_share(&g), Some(Fx::ZERO));
    // Two of four on: toward half, from either side.
    let mut g = with_gardens(&r, 4);
    switch(&r, &mut g, 2);
    day(&r, &mut g);
    assert_eq!(dream::effectiveness(&g), f("0.95"));
    set(&mut g, "energy", "500");
    assert_eq!(card(&r, &g), "Gardens at 95%, falling to 50% while any are off or short of energy");
    for _ in 0..80 {
        day(&r, &mut g);
    }
    set(&mut g, "energy", "500");
    assert_eq!(card(&r, &g), "Gardens at 50%");
    // All but a hundredth of the energy paid counts as all: it never sits at 99%.
    let mut g = with_gardens(&r, 3);
    own(&mut g, "solar_panel", 0);
    for _ in 0..30 {
        set(&mut g, "energy", "5.94");
        r.advance(&mut g, 1);
        assert_eq!(dream::paid_share(&g), Some(f("0.99")));
        assert_eq!(dream::effectiveness(&g), Fx::ONE);
    }
    // Most of them paid is not all: no snap to 100% on the way down.
    let mut g = with_gardens(&r, 10);
    switch(&r, &mut g, 9);
    for _ in 0..80 {
        day(&r, &mut g);
    }
    assert!(dream::effectiveness(&g) < f("0.91"));
}

#[test]
fn selling_and_building_keep_the_share_and_a_new_run_starts_full() {
    let r = rules();
    let mut g = with_gardens(&r, 2);
    switch(&r, &mut g, 0);
    day(&r, &mut g);
    assert_eq!(dream::effectiveness(&g), f("0.9"));
    own(&mut g, GARDEN, 0);
    for _ in 0..5 {
        day(&r, &mut g);
    }
    assert_eq!((dream::effectiveness(&g), dream::gardens(&g)), (f("0.9"), Fx::ZERO));
    assert_eq!(said(&r, &g), (Some("Gardens at 90%".into()), None));
    own(&mut g, GARDEN, 3);
    assert_eq!((dream::effectiveness(&g), dream::gardens(&g)), (f("0.9"), f("0.675")));
    // A saved game reloads to it.
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    retire(&r, &mut g);
    assert_eq!(dream::effectiveness(&g), Fx::ONE);
}
