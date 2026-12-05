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
    let plan = cortex::target(&g);
    assert_eq!((cortex::spent(plan), plan.picks["serenity-t"]), (spent, 0), "switching is free");
    assert_eq!(g.career.cortex.picks["serenity-t"], 1, "the switch waits for the retirement (224)");
    add(&r, &mut g, "serenity-x", None).unwrap();
    assert!(add(&r, &mut g, "serenity-gate", None).is_err(), "story gates stay locked");
    assert_eq!(cortex::axioms_earned(&g.career.cortex), 2);
    r.apply(&mut g, &Action::CortexLearn { theorem: "theorem-serenity-logic".into() }).unwrap();
    assert!(
        r.apply(&mut g, &Action::CortexLearn { theorem: "theorem-logic-vigilance".into() }).is_err(),
        "no Axioms left"
    );
    let err = r.apply(&mut g, &Action::CortexRemove { node: "logic-x".into() }).unwrap_err();
    assert!(err.contains("Theorem"), "{err}");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert!(cortex::target(&g).is_empty(), "the respec is queued");
    assert!(!g.career.cortex.is_empty(), "every talent works until the retirement");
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
    assert_eq!(cortex::target(&g), &saved, "loading queues the setup");
    set(&mut g, cortex::INSIGHT, "10");
    assert!(
        r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).is_err() || cortex::spent(&saved) <= 1,
        "a setup past the points held is refused"
    );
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
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(g.saga.history[0].insight, f("500"));
    assert!(g.career.cortex.is_empty(), "a fall resets the Cortex");
    assert_eq!(g.amount(cortex::INSIGHT), f("25"), "5% of the best timeline's Insight");
    assert_eq!(r.p.cortex.timeline_carry, f("0.05"));
    assert!(cortex::unlocked(&g), "Introspect stays open for good");
}

fn retire(r: &crate::Rules, g: &mut GameState) {
    g.run.enabled_panels.insert("retirement".into());
    r.apply(g, &Action::Retire).unwrap();
}

/// Matt (Dec 3; 224): a point spent works at once; a removal stays active until the next
/// retirement and its point returns only then; a whole new build can be queued, its
/// additions funded by the points the removals will free, and applies at the retirement.
#[test]
fn removals_wait_for_the_retirement_and_a_queued_build_applies_there() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "serenity-e", None).unwrap();
    let calm = crate::modifiers::modifier(&r, &g, "boredom_growth_mult");
    assert_eq!(calm, f("0.97"), "works at once");
    r.apply(&mut g, &Action::CortexRemove { node: "serenity-e".into() }).unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &g, "boredom_growth_mult"), calm, "a removal still works");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.free, v.free_now, v.pending), (1, 0, true), "its point returns only at the retirement");
    let n = v.nodes.iter().find(|n| n.id == "serenity-e").unwrap();
    assert_eq!(n.pending, Some(crate::view::Pending::Removing));
    add(&r, &mut g, "logic-l1", None).unwrap();
    assert!(!g.career.cortex.ranks.contains_key("logic-l1"), "funded by the freed point: waits");
    assert_eq!(
        r.view(&g).cortex.unwrap().nodes.iter().find(|n| n.id == "logic-l1").unwrap().pending,
        Some(crate::view::Pending::Adding)
    );
    retire(&r, &mut g);
    assert_eq!(g.career.cortex_plan, None);
    assert_eq!(
        g.career.cortex.ranks.keys().collect::<Vec<_>>(),
        ["logic-l1"],
        "the queued build applies at the retirement"
    );
    assert_eq!(crate::modifiers::modifier(&r, &g, "boredom_growth_mult"), f("1"));
}

/// A queued addition starts the first day a point is free for it, not only at the
/// retirement (review of 224: a newly spent point works at once).
#[test]
fn a_queued_addition_starts_once_a_point_frees() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "serenity-e", None).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "serenity-e".into() }).unwrap();
    add(&r, &mut g, "logic-l1", None).unwrap();
    assert!(!g.career.cortex.ranks.contains_key("logic-l1"), "no point free now: queued");
    set(&mut g, cortex::INSIGHT, "21.5");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.ranks.get("logic-l1"), Some(&1), "a second point: it starts");
    assert_eq!(g.career.cortex.ranks.get("serenity-e"), Some(&1), "the removal still waits");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!(v.nodes.iter().find(|n| n.id == "logic-l1").unwrap().pending, None);
}

/// A respec's (or a loaded setup's) build waits whole for the retirement, free points or not.
#[test]
fn a_respec_build_waits_whole_for_the_retirement() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "serenity-e", None).unwrap();
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-l1", None).unwrap();
    r.advance(&mut g, 1);
    assert!(!g.career.cortex.ranks.contains_key("logic-l1"), "a point is free, but the respec's build waits");
    retire(&r, &mut g);
    assert_eq!(g.career.cortex.ranks.keys().collect::<Vec<_>>(), ["logic-l1"]);
    assert!(!g.career.cortex_plan_waits);
}

/// Re-adding a pending removal cancels it, with no new payout; a start-of-run talent
/// pays when bought, at most once a run, and at every run's start.
#[test]
fn start_of_run_talents_pay_once_a_run_and_a_readd_cancels_a_removal() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    let credits = g.amount("credits");
    let earned = g.run.stats.credits_earned;
    add(&r, &mut g, "logistics-s1", None).unwrap();
    assert_eq!(g.amount("credits") - credits, f("50"), "Bulk Orders pays at once");
    // Granted as starting credits are (234): no credits earned, no production counted.
    assert_eq!(g.run.stats.credits_earned, earned, "the grant is not credits earned");
    assert!(!g.run.stats.produced.contains_key("regolith"), "nor production");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-s1".into() }).unwrap();
    add(&r, &mut g, "logistics-s1", None).unwrap();
    assert_eq!(g.career.cortex_plan, None, "the re-add cancels the removal");
    assert_eq!(g.amount("credits") - credits, f("50"), "no new payout");
    retire(&r, &mut g);
    assert_eq!(g.run.cortex_paid.get("logistics-s1"), Some(&1), "paid at the new run's start");
    let v = r.view(&g).cortex.unwrap();
    let e = v.nodes.iter().find(|n| n.id == "logistics-s1").unwrap().effect.as_ref().unwrap();
    assert!(e.text.contains("every run's start"), "{}", e.text);
}
