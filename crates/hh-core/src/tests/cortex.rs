//! The Cortex (docs/rules/cortex.md): Insight from Introspect, the point curve, buying,
//! removing and switching talents, Theorems, loadout setups, and what a retirement keeps
//! and a fall wipes and passes down.

use super::{f, set};
use crate::action::Action;
use crate::modules::{cortex, timeline};
use crate::state::{CortexSetup, Entry};
use crate::GameState;

/// The curve these tests count Insight on (a = 10, the baseline's before 290) and no unlock
/// point, so each count is the Insight's alone; the baseline's own numbers are tested below.
fn rules() -> crate::Rules {
    let cfg = super::baseline_with(&[
        ("cortex", "point_base", serde_json::json!("10")),
        ("cortex", "unlock_points", serde_json::json!(0)),
    ]);
    crate::Rules::new(&cfg).unwrap()
}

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
    add(&r, &mut g, "logic-root", None).unwrap();
    add(&r, &mut g, "logic-rational", None).unwrap();
    assert_eq!(g.amount(cortex::INSIGHT), f("21.5"), "a point costs no Insight");
    assert!(add(&r, &mut g, "logic-research", None).is_err(), "no free point");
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
    assert!(add(&r, &mut g, "logic-root", None).is_err());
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
    set(&mut g, cortex::INSIGHT, "100");
    for n in ["logic-root", "logic-rational"] {
        add(&r, &mut g, n, None).unwrap();
    }
    add(&r, &mut g, "logic-introspect", Some(0)).unwrap();
    let c = crate::content().command("introspect").unwrap();
    let (costs, made) = crate::modules::programs::flows(&r, &g, c);
    assert_eq!(made["insight"], f("1.25"), "Introspect yields +25% Insight");
    assert_eq!(costs["energy"], f("2"), "the yield, not the cost");
    add(&r, &mut g, "serenity-cap", None).unwrap();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    // Serenity's Introspect talent sits past the loop; its key is checked through flows.
    g.career.cortex.ranks.insert("serenity-introspect".into(), 1);
    let (costs, _) = crate::modules::programs::flows(&r, &g, c);
    assert_eq!(costs["energy"], f("1.5"), "Introspect costs 25% less Energy");
}

#[test]
fn prerequisites_parts_removal_and_theorems() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100000");
    assert!(add(&r, &mut g, "logic-rational", None).is_err(), "locked: its root isn't owned");
    add(&r, &mut g, "logic-root", None).unwrap();
    add(&r, &mut g, "logic-rational", None).unwrap();
    assert!(
        r.apply(&mut g, &Action::CortexRemove { node: "logic-root".into() }).is_err(),
        "Rationalist gain depends on it"
    );
    for n in ["logic-science", "logic-simulate", "logic-x"] {
        add(&r, &mut g, n, None).unwrap();
    }
    // Serenity's loop, through a split socket.
    for n in ["serenity-cap", "serenity-humanist", "serenity-dream"] {
        add(&r, &mut g, n, None).unwrap();
    }
    assert!(add(&r, &mut g, "serenity-calm", None).is_err(), "a split needs a part");
    add(&r, &mut g, "serenity-calm", Some(1)).unwrap();
    let spent = cortex::spent(&g.career.cortex);
    add(&r, &mut g, "serenity-calm", Some(0)).unwrap();
    let plan = cortex::target(&g);
    assert_eq!((cortex::spent(plan), plan.picks["serenity-calm"]), (spent, 0), "switching is free");
    assert_eq!(g.career.cortex.picks["serenity-calm"], 1, "the switch waits for the retirement (224)");
    for n in ["serenity-retire", "serenity-attention", "serenity-introspect"] {
        add(&r, &mut g, n, None).unwrap();
    }
    assert!(add(&r, &mut g, "bridge-serenity-logistics", None).is_err(), "a bridge needs both neighbors");
    add(&r, &mut g, "serenity-x", None).unwrap();
    assert!(add(&r, &mut g, "serenity-gate", None).is_err(), "story gates stay locked");
    assert_eq!(cortex::axioms_earned(&g, &g.career.cortex), 2);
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
    add(&r, &mut g, "serenity-cap", None).unwrap();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    let saved = g.career.cortex.clone();
    r.apply(&mut g, &Action::SaveCortex { loadout: 0 }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: Some(0), name: "b".into() }).unwrap();
    assert_eq!(g.career.library[0].cortex.as_ref(), Some(&saved), "saving the program over it keeps the setup");
    assert_eq!(saved.order, ["serenity-cap", "serenity-humanist"], "in the order taken");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    assert_eq!(cortex::target(&g).ranks, saved.ranks, "loading makes the setup the build");
    assert_eq!(g.career.cortex_auto.as_deref(), Some(&saved.order[..]), "and its list the plan");
    // 290: never refused for too few points.
    set(&mut g, cortex::INSIGHT, "0");
    assert!(r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).is_ok());
}

#[test]
fn a_retirement_keeps_the_cortex_and_a_fall_wipes_it_carrying_a_share_of_the_best() {
    let r = rules();
    let mut g = open(&r);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    set(&mut g, cortex::INSIGHT, "500");
    add(&r, &mut g, "logic-root", None).unwrap();
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    assert_eq!(g.amount(cortex::INSIGHT), f("500"), "all Insight kept");
    assert_eq!(g.career.cortex.ranks["logic-root"], 1, "a retirement never touches the Cortex");
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(g.saga.history[0].insight, f("500"));
    assert!(g.career.cortex.is_empty(), "a fall resets the Cortex");
    assert_eq!(g.amount(cortex::INSIGHT), f("100"), "20% of the best timeline's Insight (295)");
    assert_eq!(r.p.cortex.timeline_carry, f("0.2"));
    assert!(cortex::unlocked(&g), "Introspect stays open for good");
}

/// A chosen retirement, past Act 1 (288: none in it).
fn retire(r: &crate::Rules, g: &mut GameState) {
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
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
    add(&r, &mut g, "logistics-steady", None).unwrap();
    let calm = crate::modifiers::modifier(&r, &g, "gathering_mult");
    assert_eq!(calm, f("1.05"), "works at once");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-steady".into() }).unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &g, "gathering_mult"), calm, "a removal still works");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.free, v.free_now, v.pending), (1, 0, true), "its point returns only at the retirement");
    let n = v.nodes.iter().find(|n| n.id == "logistics-steady").unwrap();
    assert_eq!(n.pending, Some(crate::view::Pending::Removing));
    add(&r, &mut g, "logic-root", None).unwrap();
    assert!(!g.career.cortex.ranks.contains_key("logic-root"), "funded by the freed point: waits");
    assert_eq!(
        r.view(&g).cortex.unwrap().nodes.iter().find(|n| n.id == "logic-root").unwrap().pending,
        Some(crate::view::Pending::Adding)
    );
    retire(&r, &mut g);
    assert_eq!(g.career.cortex_plan, None);
    assert_eq!(
        g.career.cortex.ranks.keys().collect::<Vec<_>>(),
        ["logic-root"],
        "the queued build applies at the retirement"
    );
    assert_eq!(crate::modifiers::modifier(&r, &g, "gathering_mult"), f("1"));
}

/// A queued addition starts the first day a point is free for it, not only at the
/// retirement (review of 224: a newly spent point works at once).
#[test]
fn a_queued_addition_starts_once_a_point_frees() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-steady".into() }).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    assert!(!g.career.cortex.ranks.contains_key("logic-root"), "no point free now: queued");
    set(&mut g, cortex::INSIGHT, "21.5");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.ranks.get("logic-root"), Some(&1), "a second point: it starts");
    assert_eq!(g.career.cortex.ranks.get("logistics-steady"), Some(&1), "the removal still waits");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!(v.nodes.iter().find(|n| n.id == "logic-root").unwrap().pending, None);
}

/// A respec's build waits whole for the retirement, free points or not.
#[test]
fn a_respec_build_waits_whole_for_the_retirement() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    r.advance(&mut g, 1);
    assert!(!g.career.cortex.ranks.contains_key("logic-root"), "a point is free, but the respec's build waits");
    retire(&r, &mut g);
    assert_eq!(g.career.cortex.ranks.keys().collect::<Vec<_>>(), ["logic-root"]);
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
    add(&r, &mut g, "logistics-head", None).unwrap();
    assert_eq!(g.amount("credits") - credits, f("100"), "Head start pays at once");
    // Granted as starting credits are (234): no credits earned, no production counted.
    assert_eq!(g.run.stats.credits_earned, earned, "the grant is not credits earned");
    assert!(!g.run.stats.produced.contains_key("regolith"), "nor production");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-head".into() }).unwrap();
    add(&r, &mut g, "logistics-head", None).unwrap();
    assert_eq!(g.career.cortex_plan, None, "the re-add cancels the removal");
    assert_eq!(g.amount("credits") - credits, f("100"), "no new payout");
    retire(&r, &mut g);
    assert_eq!(g.run.cortex_paid.get("logistics-head"), Some(&1), "paid at the new run's start");
    let v = r.view(&g).cortex.unwrap();
    let e = v.nodes.iter().find(|n| n.id == "logistics-head").unwrap().effect.as_ref().unwrap();
    assert!(e.text.contains("Each run starts"), "{}", e.text);
}

/// The baseline's curve (Matt, Dec 7; 290; re-based Dec 8, 295, so a steady Introspect's
/// played days buy about 10 points): the first point costs 875 Insight, and
/// Artificial Cognition's first completion (the Cortex's unlock flag) gives one point for
/// good, so the Cortex opens with something to spend (the nav tile's green dot).
#[test]
fn the_unlock_gives_a_point_and_points_come_slowly() {
    let r = super::rules();
    assert_eq!(cortex::point_cost(&r, 0), f("875"));
    let mut g = r.new_game(7);
    assert_eq!(cortex::points(&r, &g).earned, 0);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    assert_eq!(cortex::points(&r, &g).earned, 1, "the unlock's point, no Insight yet");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.points, v.bonus_points, v.free), (1, 1, 1));
    assert!(v.spendable, "an open talent could take it: the green dot");
    add(&r, &mut g, "logic-root", None).unwrap();
    assert!(!r.view(&g).cortex.unwrap().spendable, "spent: no dot");
    set(&mut g, cortex::INSIGHT, "875");
    assert_eq!(cortex::points(&r, &g).earned, 2);
    assert!(r.view(&g).cortex.unwrap().spendable);
}

/// 290: a setup keeps the order its talents were taken in; a removal drops its entry and a
/// switch of a split's part changes its entry in place. One saved before 290 (no order) gets
/// one from the tree, core outward.
#[test]
fn a_setup_keeps_its_order() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100");
    for n in ["logic-root", "logic-research", "logic-rational"] {
        add(&r, &mut g, n, None).unwrap();
    }
    add(&r, &mut g, "logic-introspect", Some(1)).unwrap();
    assert_eq!(g.career.cortex.order, ["logic-root", "logic-research", "logic-rational", "logic-introspect#1"]);
    // A switch of part waits for the retirement; its entry changes in place in the build.
    add(&r, &mut g, "logic-introspect", Some(0)).unwrap();
    assert_eq!(cortex::target(&g).order[3], "logic-introspect#0");
    r.apply(&mut g, &Action::CortexRemove { node: "logic-research".into() }).unwrap();
    assert_eq!(cortex::target(&g).order, ["logic-root", "logic-rational", "logic-introspect#0"]);
    let old = CortexSetup {
        ranks: [("logic-rational".to_string(), 1), ("logic-root".to_string(), 1)].into(),
        ..Default::default()
    };
    assert_eq!(cortex::order_of(&old), ["logic-root", "logic-rational"], "from the tree, core outward");
}

/// Matt (Dec 7; 290): a loaded loadout bigger than the points held takes what it can in its
/// saved order, then each new point goes to the list's first entry that can be taken (one
/// skipped for want of its prerequisite tried again each time), through retirements.
#[test]
fn a_loaded_list_fills_in_order_as_points_come() {
    let r = rules();
    let mut g = open(&r);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "build".into() }).unwrap();
    // A list whose first entry needs the second: skipped, then taken once it can be.
    g.career.library[0].cortex = Some(CortexSetup {
        order: ["logic-rational", "logic-root", "logic-research", "logic-introspect#1"].map(String::from).to_vec(),
        ..Default::default()
    });
    set(&mut g, cortex::INSIGHT, "10");
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    assert_eq!(g.career.cortex.order, ["logic-root"], "one point: the first entry it can take");
    set(&mut g, cortex::INSIGHT, "21.5");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, ["logic-root", "logic-rational"], "the skipped entry, tried again");
    let v = r.view(&g).cortex.unwrap();
    let auto = v.auto.unwrap();
    assert_eq!(auto.waiting, 2);
    assert!(!v.spendable);
    // The plan lasts through a retirement; the next points keep coming in order.
    retire(&r, &mut g);
    set(&mut g, cortex::INSIGHT, "50");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, ["logic-root", "logic-rational", "logic-research", "logic-introspect#1"]);
    assert_eq!(g.career.cortex.picks.get("logic-introspect"), Some(&1));
    // The list run out, a point stays unspent: the dot shows.
    set(&mut g, cortex::INSIGHT, "70");
    r.advance(&mut g, 1);
    assert!(r.view(&g).cortex.unwrap().spendable);
    // Saving writes the whole list; a respec ends the auto-spending.
    r.apply(&mut g, &Action::SaveCortex { loadout: 0 }).unwrap();
    assert_eq!(g.career.library[0].cortex.as_ref().unwrap().order.len(), 4);
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert_eq!(g.career.cortex_auto, None);
}

/// The plan chip's "next" is the entry the next point goes to, skipping one the build
/// can't take yet (292: it named the first entry not held, a stuck one included).
#[test]
fn the_plan_names_the_entry_the_next_point_takes() {
    let r = rules();
    let mut g = open(&r);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "build".into() }).unwrap();
    g.career.library[0].cortex =
        Some(CortexSetup { order: ["logic-rational", "logic-root"].map(String::from).to_vec(), ..Default::default() });
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    let auto = r.view(&g).cortex.unwrap().auto.unwrap();
    assert_eq!(auto.waiting, 2);
    assert_eq!(auto.next, Some(cortex::talent_name("logic-root")), "not the entry that needs it");
    set(&mut g, cortex::INSIGHT, "10");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, ["logic-root"], "where the point went");
    assert_eq!(r.view(&g).cortex.unwrap().auto.unwrap().next, Some(cortex::talent_name("logic-rational")));
}

/// While a list is loaded, a hand take goes on the end of it and a removal drops its entry
/// (290's defaults).
#[test]
fn a_hand_take_appends_to_the_loaded_list() {
    let r = rules();
    let mut g = open(&r);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "build".into() }).unwrap();
    g.career.library[0].cortex = Some(CortexSetup {
        order: ["logic-root", "logic-rational", "logic-research"].map(String::from).to_vec(),
        ..Default::default()
    });
    set(&mut g, cortex::INSIGHT, "10");
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logistics-head", None).unwrap();
    let list = |g: &GameState| g.career.cortex_auto.clone().unwrap();
    assert_eq!(list(&g), ["logic-root", "logic-rational", "logic-research", "logistics-head"]);
    assert_eq!(cortex::target(&g).order, ["logic-root", "logistics-head"]);
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-head".into() }).unwrap();
    assert_eq!(list(&g), ["logic-root", "logic-rational", "logic-research"]);
    // The freed point goes to the list's next entry.
    assert_eq!(cortex::target(&g).order, ["logic-root", "logic-rational"]);
}

/// Loading a different build mid-run fills open slots now and swaps the rest at the
/// retirement (removals still wait, 224).
#[test]
fn loading_a_different_build_swaps_at_the_retirement() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "logistics-head", None).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "b".into() }).unwrap();
    g.career.library[0].cortex =
        Some(CortexSetup { order: vec!["logic-root".into(), "logic-rational".into()], ..Default::default() });
    r.apply(&mut g, &Action::LoadCortex { loadout: 0 }).unwrap();
    assert_eq!(g.career.cortex.order, ["logistics-head"], "no point free now: the swap waits");
    assert_eq!(cortex::target(&g).order, ["logic-root"]);
    retire(&r, &mut g);
    assert_eq!(g.career.cortex.order, ["logic-root"]);
}
