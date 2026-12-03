//! The Cortex (docs/rules/cortex.md): Insight from Introspect, the point curve, buying,
//! removing and switching talents, Theorems, loadout setups, and what a retirement keeps
//! and a fall wipes and passes down.

use super::{f, rules, set};
use crate::action::Action;
use crate::modules::{cortex, timeline};
use crate::state::Entry;
use crate::GameState;

fn open(r: &crate::Rules) -> GameState {
    let mut g = r.new_game(7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    g
}

fn add(r: &crate::Rules, g: &mut GameState, node: &str, part: Option<u32>) -> Result<(), String> {
    r.apply(g, &Action::CortexAdd { node: node.into(), part })
}

#[test]
fn points_follow_the_curve_and_spending_keeps_insight() {
    let r = rules();
    assert_eq!(cortex::point_cost(&r, 0), f("10"));
    assert_eq!(cortex::point_cost(&r, 2), f("13.225"), "a × r^n, an exact whole power");
    assert_eq!(cortex::points_for(&r, f("21.49")).earned, 1);
    let p = cortex::points_for(&r, f("21.5"));
    assert_eq!((p.earned, p.reached, p.next_cost), (2, f("21.5"), f("13.225")));
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logic-l1", None).unwrap();
    add(&r, &mut g, "logic-l1", None).unwrap();
    assert_eq!(g.amount(cortex::INSIGHT), f("21.5"), "a point costs no Insight");
    assert!(add(&r, &mut g, "logic-l1", None).is_err(), "no free point");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.points, v.spent, v.free), (2, 2, 0));
    assert_eq!(v.to_next, f("13.225"));
}

#[test]
fn nothing_before_the_unlock() {
    let r = rules();
    let mut g = r.new_game(7);
    set(&mut g, cortex::INSIGHT, "100");
    assert!(r.view(&g).cortex.is_none());
    assert!(add(&r, &mut g, "logic-l1", None).is_err());
    assert!(!crate::view::build(&r, &g).commands.iter().any(|c| c.id == "introspect" && c.unlocked));
}

#[test]
fn introspect_yields_insight_scaled_by_talents_not_its_cost() {
    let r = rules();
    let mut g = open(&r);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("introspect", 1)] }).unwrap();
    let procs = g.run.programs[0].processors;
    assert!(procs >= 1);
    r.advance(&mut g, 1);
    let one = g.amount(cortex::INSIGHT);
    assert_eq!(one, f("1").mul_int(i64::from(procs)), "one Insight a step");
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "logic-l1", None).unwrap();
    let c = crate::content().command("introspect").unwrap();
    let (costs, made) = crate::modules::programs::flows(&r, &g, c);
    assert_eq!(made["insight"], f("1.05"), "Focused Introspection's placeholder +5%");
    assert_eq!(costs["energy"], f("2"), "the yield, not the cost");
}

#[test]
fn prerequisites_parts_removal_and_theorems() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100000");
    assert!(add(&r, &mut g, "logic-a", None).is_err(), "locked: Focused Introspection isn't at full rank");
    for _ in 0..3 {
        add(&r, &mut g, "logic-l1", None).unwrap();
    }
    add(&r, &mut g, "logic-a", None).unwrap();
    assert!(r.apply(&mut g, &Action::CortexRemove { node: "logic-l1".into() }).is_err(), "Spare Cycles depends on it");
    for n in ["logic-ab", "logic-j", "logic-x"] {
        add(&r, &mut g, n, None).unwrap();
    }
    // Serenity to its end, through the split socket.
    for n in ["serenity-e", "serenity-r0", "serenity-r1", "serenity-r2"] {
        add(&r, &mut g, n, None).unwrap();
    }
    assert!(add(&r, &mut g, "serenity-t", None).is_err(), "a split needs a part");
    add(&r, &mut g, "serenity-t", Some(1)).unwrap();
    let spent = cortex::spent(&g.career.cortex);
    add(&r, &mut g, "serenity-t", Some(0)).unwrap();
    assert_eq!((cortex::spent(&g.career.cortex), g.career.cortex.picks["serenity-t"]), (spent, 0), "switching is free");
    add(&r, &mut g, "serenity-x", None).unwrap();
    assert!(add(&r, &mut g, "serenity-gate", None).is_err(), "story gates stay locked");
    assert_eq!(cortex::axioms_earned(&g.career.cortex), 2);
    r.apply(&mut g, &Action::CortexLearn { theorem: "theorem-serenity-logic".into() }).unwrap();
    assert!(r.apply(&mut g, &Action::CortexLearn { theorem: "theorem-logic-vigilance".into() }).is_err(), "no Axioms left");
    let err = r.apply(&mut g, &Action::CortexRemove { node: "logic-x".into() }).unwrap_err();
    assert!(err.contains("Theorem"), "{err}");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert!(g.career.cortex.is_empty());
}

#[test]
fn a_loadout_holds_a_setup_with_free_respec() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "a".into() }).unwrap();
    add(&r, &mut g, "serenity-e", None).unwrap();
    add(&r, &mut g, "serenity-r0", None).unwrap();
    let saved = g.career.cortex.clone();
    r.apply(&mut g, &Action::SaveCortex { loadout: 0 }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: Some(0), name: "b".into() }).unwrap();
    assert_eq!(g.career.library[0].cortex.as_ref(), Some(&saved), "saving the program over it keeps the setup");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-l1", None).unwrap();
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    assert_eq!(g.career.cortex, saved);
    set(&mut g, cortex::INSIGHT, "10");
    assert!(r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).is_err() || cortex::spent(&saved) <= 1, "a setup past the points held is refused");
}

#[test]
fn a_retirement_keeps_the_cortex_and_a_fall_wipes_it_carrying_a_share_of_the_best() {
    let r = rules();
    let mut g = open(&r);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    set(&mut g, cortex::INSIGHT, "500");
    add(&r, &mut g, "logic-l1", None).unwrap();
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    assert_eq!(g.amount(cortex::INSIGHT), f("500"), "all Insight kept");
    assert_eq!(g.career.cortex.ranks["logic-l1"], 1, "a retirement never touches the Cortex");
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(g.saga.history[0].insight, f("500"));
    assert!(g.career.cortex.is_empty(), "a fall resets the Cortex");
    assert_eq!(g.amount(cortex::INSIGHT), f("25"), "5% of the best timeline's Insight");
    assert_eq!(r.p.cortex.timeline_carry, f("0.05"));
    assert!(cortex::unlocked(&g), "Introspect stays open for good");
}
