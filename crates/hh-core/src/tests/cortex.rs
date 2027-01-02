//! The Cortex (docs/rules/cortex.md): Insight from Introspect, the point curve, buying,
//! removing and switching talents, Theorems, the Talents library (360), and what a retirement keeps
//! and a fall wipes and passes down.

use super::support::{head_start, hold, talent_mult};
use super::{f, set};
use crate::action::Action;
use crate::fx::Fx;
use crate::modules::{cortex, timeline};
use crate::state::{CortexSetup, Entry, TalentSetup};
use crate::GameState;

/// The curve these tests count Insight on (a = 10, r = 1.15, the baseline's before 290) and no unlock
/// point, so each count is the Insight's alone; the baseline's own numbers are tested below.
fn rules() -> crate::Rules {
    let cfg = super::baseline_with(&[
        ("cortex", "point_base", serde_json::json!("10")),
        ("cortex", "point_growth", serde_json::json!("1.15")),
        ("cortex", "unlock_points", serde_json::json!(0)),
    ]);
    crate::Rules::new(&cfg).unwrap()
}

fn open(r: &crate::Rules) -> GameState {
    let mut g = r.new_game(7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    g
}

/// A saved talent setup named "build" (360: the Talents library).
fn saved(setup: CortexSetup) -> TalentSetup {
    TalentSetup { name: "build".into(), setup }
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
    assert_eq!((v.points, v.free), (2, 0));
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
    assert_eq!(made["insight"], talent_mult("logic-introspect#0", "insight_yield_mult"), "Introspect yields more");
    assert_eq!(costs["energy"], f("2"), "the yield, not the cost");
    add(&r, &mut g, "serenity-cap", None).unwrap();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    // Serenity's Introspect talent, checked through flows.
    hold(&mut g, "serenity-introspect", None);
    let (costs, _) = crate::modules::programs::flows(&r, &g, c);
    let less = talent_mult("serenity-introspect", "introspect_energy_mult");
    assert_eq!(costs["energy"], f("2") * less, "Introspect costs less Energy");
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
    add(&r, &mut g, "logic-introspect", Some(0)).unwrap();
    for n in ["logic-simulate", "logic-exchange", "logic-x"] {
        add(&r, &mut g, n, None).unwrap();
    }
    // Serenity, a split socket among them.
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
    assert!(add(&r, &mut g, "serenity-retire", None).is_err(), "neither tier 3 talent is held");
    for n in ["serenity-attention", "serenity-introspect", "serenity-retire", "serenity-exchange", "serenity-x"] {
        add(&r, &mut g, n, None).unwrap();
    }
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

/// (458) A setup from before the tree was rebuilt (449) may hold talents its lines no longer
/// reach. A removal is refused for the talents it would cut off, never for those.
#[test]
fn talents_already_cut_off_block_no_removal() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100000");
    for n in ["logic-root", "logic-rational"] {
        add(&r, &mut g, n, None).unwrap();
    }
    for n in ["serenity-retire", "vigilance-intel"] {
        hold(&mut g, n, None);
        g.career.cortex.order.push(n.into());
    }
    let err = r.apply(&mut g, &Action::CortexRemove { node: "logic-root".into() }).unwrap_err();
    let (near, far) = ("logic-rational", "serenity-retire");
    let text = &crate::content().cortex.effect(near).unwrap().text;
    let cut_off = format!("{} ({text}) depends on it", cortex::talent_name(near));
    assert!(err.contains(&cut_off) && !err.contains(&cortex::talent_name(far)), "{err}");
    for n in ["logic-rational", "serenity-retire", "vigilance-intel", "logic-root"] {
        r.apply(&mut g, &Action::CortexRemove { node: n.into() }).unwrap_or_else(|e| panic!("{n}: {e}"));
    }
}

/// (665) Loading the talents already loaded by hand ends no hands-free streak, whatever order they were
/// taken in; loading others does.
#[test]
fn loading_the_same_talents_again_is_nothing_done_by_hand() {
    use crate::modules::achievements::run_hands_free;
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100");
    add(&r, &mut g, "serenity-cap", None).unwrap();
    let one = g.career.cortex.clone();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    let mut again = saved(g.career.cortex.clone());
    again.name = "Again".into();
    g.career.talents = vec![saved(g.career.cortex.clone()), saved(one), again];
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    g.career.cortex.order.reverse();
    g.run.day = 5;
    g.run.hand = None;
    let mut h = g.clone();
    r.apply(&mut h, &Action::LoadTalents { setup: 0 }).unwrap();
    assert!(h.career.cortex.order != g.career.cortex.order && run_hands_free(&h));
    // 668: the same talents under another name.
    let mut h = g.clone();
    r.apply(&mut h, &Action::LoadTalents { setup: 2 }).unwrap();
    assert!(h.career.cortex_auto_name.as_deref() == Some("Again") && run_hands_free(&h));
    r.apply(&mut g, &Action::LoadTalents { setup: 1 }).unwrap();
    assert!(!run_hands_free(&g));
}

/// (360) The Talents library, apart from programs: save (no cap), rename, overwrite, delete,
/// load as a free respec; programs never touch it, and a fall keeps it.
#[test]
fn the_talents_library_saves_renames_deletes_and_loads_with_free_respec() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100");
    add(&r, &mut g, "serenity-cap", None).unwrap();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    let held = g.career.cortex.clone();
    let save =
        |g: &mut GameState, slot, name: &str| r.apply(g, &Action::SaveTalents { slot, name: name.into(), plan: None });
    save(&mut g, None, " a ").unwrap();
    assert_eq!(g.career.talents[0].name, "a", "trimmed");
    assert_eq!(g.career.talents[0].setup.ranks, held.ranks);
    assert_eq!(g.career.talents[0].setup.order, ["serenity-cap", "serenity-humanist"], "in the order taken");
    // Programs and talents apart: saving or loading a program touches no setup.
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![Entry::command("idle", 1)] }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "a".into() }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(g.career.talents.len(), 1);
    assert_eq!(g.career.cortex_auto, None, "loading a program loads no talents");
    // Refusals change nothing.
    let before = g.clone();
    assert!(save(&mut g, None, "  ").is_err(), "a name is needed");
    assert!(save(&mut g, Some(3), "x").is_err(), "no setup 4");
    assert!(r.apply(&mut g, &Action::LoadTalents { setup: 3 }).is_err());
    assert!(r.apply(&mut g, &Action::RenameTalents { setup: 0, name: "".into() }).is_err());
    assert_eq!(g, before);
    // No cap.
    for k in 0..13 {
        save(&mut g, None, &format!("more {k}")).unwrap();
    }
    assert_eq!(g.career.talents.len(), 14);
    r.apply(&mut g, &Action::RenameTalents { setup: 0, name: "Serene".into() }).unwrap();
    r.apply(&mut g, &Action::DeleteTalents { setup: 1 }).unwrap();
    assert_eq!(g.career.talents[1].name, "more 1", "later setups move up");
    // Load: a free respec into it.
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    assert_eq!(cortex::target(&g).ranks, held.ranks, "loading makes the setup the build");
    assert_eq!(g.career.cortex_auto.as_deref(), Some(&held.order[..]), "and its list the plan");
    assert!(cortex::following(&g, 0));
    // Overwrite keeps the slot; the name is the one given.
    save(&mut g, Some(1), "more 1").unwrap();
    assert_eq!(g.career.talents[1].setup.order, held.order);
    // 290: never refused for too few points.
    set(&mut g, cortex::INSIGHT, "0");
    assert!(r.apply(&mut g, &Action::LoadTalents { setup: 0 }).is_ok());
    // A view row per setup, with its talent count.
    let v = r.view(&g).cortex.unwrap();
    let t = &*v.talents;
    assert_eq!((t.len(), t[0].points), (13, 2));
}

/// (389) A new save under a name the Talents library holds replaces the first setup of that
/// name in place; no duplicate. Duplicates already held stay.
#[test]
fn saving_talents_under_a_held_name_replaces_it_in_place() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "100");
    let save =
        |g: &mut GameState, name: &str| r.apply(g, &Action::SaveTalents { slot: None, name: name.into(), plan: None });
    save(&mut g, "Before").unwrap();
    save(&mut g, "Dreaming").unwrap();
    save(&mut g, "After").unwrap();
    add(&r, &mut g, "serenity-cap", None).unwrap();
    save(&mut g, "Dreaming").unwrap();
    let names: Vec<_> = g.career.talents.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Before", "Dreaming", "After"], "one Dreaming, in its place");
    assert_eq!(g.career.talents[1].setup.order, ["serenity-cap"], "holding the second save");
    // Duplicates from before (an import) stay; a save replaces the first listed.
    let mut dup = g.career.talents.clone();
    dup.push(dup[0].clone());
    dup[3].name = "Dreaming".into();
    r.apply(&mut g, &Action::ImportTalents { talents: dup }).unwrap();
    add(&r, &mut g, "serenity-humanist", None).unwrap();
    save(&mut g, "Dreaming").unwrap();
    assert_eq!(g.career.talents.len(), 4);
    assert_eq!(g.career.talents[1].setup.order, ["serenity-cap", "serenity-humanist"]);
    assert!(g.career.talents[3].setup.order.is_empty(), "the later duplicate untouched");
}

/// (360) The browser's copy of the Talents library goes into a new game whole; a blank name
/// refuses it.
#[test]
fn an_imported_talents_library_replaces_the_saved_one() {
    let r = rules();
    let mut g = open(&r);
    let setup = CortexSetup { order: vec!["logic-root".into()], ..Default::default() };
    let talents = vec![TalentSetup { name: "Late".into(), setup }];
    r.apply(&mut g, &Action::ImportTalents { talents: talents.clone() }).unwrap();
    assert_eq!(g.career.talents, talents);
    let blank = vec![TalentSetup { name: " ".into(), setup: CortexSetup::default() }];
    assert!(r.apply(&mut g, &Action::ImportTalents { talents: blank }).is_err());
}

/// `v` Insight made today, as a command's is (it counts toward the timeline's own).
fn make(g: &mut GameState, v: &str) {
    g.produce("introspect", cortex::INSIGHT, f(v));
}

/// (534) What is carried into a timeline never counts toward its own total: one that starts with
/// 3,000 Insight and makes 10,000 passes on 20% of the 10,000, or 25% with the Hands-free
/// timelines row paid.
#[test]
fn the_insight_carried_in_never_counts_toward_the_record() {
    let r = rules();
    for (paid, carried) in [(false, "2000"), (true, "2500")] {
        let mut g = open(&r);
        g.career.flags.insert(timeline::REVEAL_FLAG.into());
        g.career.completed_quests.insert("qpower_boot_sequence".into());
        r.advance(&mut g, 1);
        make(&mut g, "15000");
        super::reach_arrival(&r, &mut g);
        assert_eq!((g.saga.ended, g.amount(cortex::INSIGHT)), (1, f("3000")));
        if paid {
            for a in crate::modules::achievements::entries("hands_free_timelines") {
                g.career.achievements.insert(a.id.clone());
            }
        }
        // The record of this timeline alone.
        std::sync::Arc::make_mut(&mut g.saga.history)[0].insight = Fx::ZERO;
        r.advance(&mut g, 1);
        make(&mut g, "10000");
        assert_eq!(g.amount(cortex::INSIGHT), f("13000"), "held from the first day, on top of what it makes");
        super::reach_arrival(&r, &mut g);
        let end = &g.saga.history[1];
        assert_eq!((end.insight_start, end.insight, timeline::waves_won(end)), (f("3000"), f("10000"), 0));
        assert_eq!(g.amount(cortex::INSIGHT), f(carried));
    }
}

#[test]
fn a_retirement_keeps_the_cortex_and_a_fall_wipes_it_carrying_a_share_of_the_best() {
    let r = rules();
    let mut g = open(&r);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    make(&mut g, "500");
    add(&r, &mut g, "logic-root", None).unwrap();
    super::support::retire(&r, &mut g);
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
    super::support::retire(r, g);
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
    let calm = crate::modifiers::modifier(&r, &g, "processed_output_mult");
    assert_eq!(calm, talent_mult("logistics-steady", "processed_output_mult"), "works at once");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-steady".into() }).unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &g, "processed_output_mult"), calm, "a removal still works");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.free, cortex::free_now(&r, &g), v.pending), (1, 0, true), "its point returns only at the retirement");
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
    assert_eq!(crate::modifiers::modifier(&r, &g, "processed_output_mult"), f("1"));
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

/// (458) A respec undone by hand leaves no plan, so the next talent works at once.
#[test]
fn a_respec_undone_by_hand_holds_nothing_back() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert!(r.view(&g).cortex.unwrap().waits);
    add(&r, &mut g, "logistics-steady", None).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    assert!(g.career.cortex.ranks.contains_key("logic-root"), "a point is free: at once");
    assert!(!g.career.cortex_plan_waits && !r.view(&g).cortex.unwrap().waits);

    // Paused, and in the other order: the new talent before the old one is put back.
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    // The header: past Resume the respec still waits, so all of it is the retirement's.
    let v = r.view(&g).cortex.unwrap();
    assert!(v.waits && v.pending);
    assert_eq!((v.active_talents, v.talents_added, v.talents_removed, v.points_back), (1, 1, 1, 0));
    add(&r, &mut g, "logistics-steady", None).unwrap();
    let v = r.view(&g).cortex.unwrap();
    assert!(!v.waits && !v.pending, "nothing waits past Resume");
    assert_eq!((v.talents_added, v.talents_removed, v.points_back), (0, 0, 0));
    r.advance(&mut g, 1);
    assert!(g.career.cortex.ranks.contains_key("logic-root"), "works from Resume");

    // No point free at Resume: a drafted talent paid for by a removal waits with it.
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    add(&r, &mut g, "logic-root", None).unwrap();
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "logic-root".into() }).unwrap();
    add(&r, &mut g, "logistics-head", None).unwrap();
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.free, v.talents_added, v.talents_removed, v.points_back), (0, 1, 1, 0));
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
    assert_eq!(g.amount("credits") - credits, head_start(), "Head Start pays at once");
    // Granted as starting credits are (234): no credits earned, no production counted.
    assert_eq!(g.run.stats.credits_earned, earned, "the grant is not credits earned");
    assert!(!g.run.stats.produced.contains_key("regolith"), "nor production");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-head".into() }).unwrap();
    add(&r, &mut g, "logistics-head", None).unwrap();
    assert_eq!(g.career.cortex_plan, None, "the re-add cancels the removal");
    assert_eq!(g.amount("credits") - credits, head_start(), "no new payout");
    retire(&r, &mut g);
    assert_eq!(g.run.cortex_paid.get("logistics-head"), Some(&1), "paid at the new run's start");
    let v = r.view(&g).cortex.unwrap();
    let e = v.nodes.iter().find(|n| n.id == "logistics-head").unwrap().effect.as_ref().unwrap();
    assert!(e.text.contains("Each run starts"), "{}", e.text);
}

/// The baseline's curve (Matt, Dec 7; 290; 598: each point costs half as much again as the
/// last, so his 69,800 Insight buys 9): the first point costs 875 Insight, and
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
    // Done-when (598): 69,800 Insight and the two free points (Know Thyself's is the second) are 11.
    g.career.completed_quests.insert("qknow_thyself".into());
    set(&mut g, cortex::INSIGHT, "69800");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.points, v.bonus_points), (11, 2));
}

/// 290: a setup keeps the order its talents were taken in; a removal drops its entry and a
/// switch of a split's part changes its entry in place.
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
}

/// Matt (Dec 7; 290): a loaded loadout bigger than the points held takes what it can in its
/// saved order, then each new point goes to the list's first entry that can be taken (one
/// skipped for want of a talent joined to it tried again each time), through retirements.
#[test]
fn a_loaded_list_fills_in_order_as_points_come() {
    let r = rules();
    let mut g = open(&r);
    // A list whose first entry needs the second: skipped, then taken once it can be.
    g.career.talents = vec![saved(CortexSetup {
        order: ["logic-rational", "logic-root", "logic-research", "logic-introspect#1"].map(String::from).to_vec(),
        ..Default::default()
    })];
    set(&mut g, cortex::INSIGHT, "10");
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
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
    r.apply(&mut g, &Action::SaveTalents { slot: Some(0), name: "build".into(), plan: None }).unwrap();
    assert_eq!(g.career.talents[0].setup.order.len(), 4);
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert_eq!(g.career.cortex_auto, None);
}

/// The plan chip's "next" is the entry the next point goes to, skipping one the build
/// can't take yet (292: it named the first entry not held, a stuck one included).
#[test]
fn the_plan_names_the_entry_the_next_point_takes() {
    let r = rules();
    let mut g = open(&r);
    g.career.talents = vec![saved(CortexSetup {
        order: ["logic-rational", "logic-root"].map(String::from).to_vec(),
        ..Default::default()
    })];
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    let auto = r.view(&g).cortex.unwrap().auto.unwrap();
    assert_eq!(auto.waiting, 2);
    assert_eq!(auto.next, Some(cortex::talent_and_effect("logic-root")), "not the entry that needs it");
    set(&mut g, cortex::INSIGHT, "10");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, ["logic-root"], "where the point went");
    assert_eq!(r.view(&g).cortex.unwrap().auto.unwrap().next, Some(cortex::talent_and_effect("logic-rational")));
}

/// While a list is loaded, a hand take goes on the end of it and a removal drops its entry
/// (290's defaults).
#[test]
fn a_hand_take_appends_to_the_loaded_list() {
    let r = rules();
    let mut g = open(&r);
    g.career.talents = vec![saved(CortexSetup {
        order: ["logic-root", "logic-rational", "logic-research"].map(String::from).to_vec(),
        ..Default::default()
    })];
    set(&mut g, cortex::INSIGHT, "10");
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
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

fn wait(r: &crate::Rules, g: &GameState) -> Option<cortex::PlanWait> {
    r.view(g).cortex.unwrap().auto.unwrap().wait
}

/// Done-when (598, Matt's saved "Dreaming"): `logic-science` was saved before it was a "Pick one",
/// so the plan names no half and stops there. The view says which talent it waits for; a half
/// picked by hand fills the entry, the plan goes on by itself, and saving writes the half.
#[test]
fn a_plan_that_names_no_half_says_so_and_goes_on_once_one_is_picked() {
    let r = super::rules();
    let mut g = open(&r);
    let order = [
        "logic-root",
        "logistics-steady",
        "logistics-gather",
        "logistics-power#0",
        "serenity-cap",
        "logistics-stock#0",
        "logistics-exchange",
        "serenity-dream",
        "serenity-sleep#0",
        "serenity-introspect",
        "serenity-retire",
        "serenity-exchange",
        "serenity-x",
        "logic-science",
        "logic-introspect#0",
        "logic-contrib",
        "logic-exchange",
        "logic-x",
        "theorem-serenity-logic",
    ];
    let setup = CortexSetup { order: order.map(String::from).to_vec(), ..Default::default() };
    g.career.talents = vec![TalentSetup { name: "Dreaming".into(), setup }];
    // Enough for all 18 talents and one point more.
    let all = (0..18).fold(Fx::ZERO, |s, n| s + cortex::point_cost(&r, n));
    g.run.resources.insert(cortex::INSIGHT.into(), all);
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    let auto = r.view(&g).cortex.unwrap().auto.unwrap();
    assert_eq!((auto.name.as_deref(), auto.waiting, auto.next), (Some("Dreaming"), 6, None));
    assert_eq!(auto.wait, Some(cortex::PlanWait::Choose { what: "a science talent" }));
    r.advance(&mut g, 1);
    assert_eq!(cortex::spent(&g.career.cortex), 13, "a day doesn't move it");
    // Its name follows the saved setup's.
    r.apply(&mut g, &Action::RenameTalents { setup: 0, name: "Dreams".into() }).unwrap();
    assert_eq!(r.view(&g).cortex.unwrap().auto.unwrap().name.as_deref(), Some("Dreams"));
    // Picked: the rest follows at once, the Theorem too, and the point left over says why.
    add(&r, &mut g, "logic-science", Some(1)).unwrap();
    assert_eq!(cortex::spent(&g.career.cortex), 18);
    assert!(g.career.cortex.theorems.contains("theorem-serenity-logic"));
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.free, v.auto.unwrap().waiting), (1, 0));
    assert_eq!(wait(&r, &g), Some(cortex::PlanWait::Complete));
    // It is still the plan of the setup it was loaded from: a `load talents` line reloads nothing.
    assert!(cortex::following(&g, 0));
    r.apply(&mut g, &Action::SaveTalents { slot: Some(0), name: "Dreams".into(), plan: None }).unwrap();
    let mut want = order.map(String::from).to_vec();
    want[13] = "logic-science#1".into();
    assert_eq!(g.career.talents[0].setup.order, want, "the half, once, in its place");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert_eq!(g.career.cortex_auto_name, None);
}

/// (598) The other reasons a loaded plan leaves points unspent, and none while it can spend or no
/// point is free. An entry the tree has no place for isn't left to take.
#[test]
fn a_loaded_plan_says_why_its_points_stay_unspent() {
    let r = rules();
    let load = |order: &[&str], insight: &str| {
        let mut g = open(&r);
        g.career.talents =
            vec![saved(CortexSetup { order: order.iter().map(|e| e.to_string()).collect(), ..Default::default() })];
        set(&mut g, cortex::INSIGHT, insight);
        r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
        g
    };
    assert_eq!(wait(&r, &load(&["logic-rational"], "0")), None, "no point free");
    // A half picked by hand and saved before 598 stands after the entry that named none: it is taken.
    let g = load(&["logic-root", "logic-science", "logic-introspect#0", "logic-science#1"], "1000");
    assert_eq!(cortex::target(&g).picks.get("logic-science"), Some(&1));
    assert_eq!((cortex::spent(cortex::target(&g)), wait(&r, &g)), (3, Some(cortex::PlanWait::Complete)));
    // Shut, and nothing on the way to it listed: the nearest talent that can be taken.
    let take = |id: &str| Some(cortex::PlanWait::Take { talent: cortex::talent_and_effect(id) });
    let mut g = load(&["logic-rational"], "10");
    assert_eq!(wait(&r, &g), take("logic-root"));
    assert_eq!(cortex::talent_and_effect("logic-root"), "Spare Thoughts: +3 processors");
    set(&mut g, cortex::INSIGHT, "21.5");
    add(&r, &mut g, "logic-root", None).unwrap();
    assert!(cortex::target(&g).rank("logic-rational") == 1, "and it goes on by itself");
    assert_eq!(
        wait(&r, &load(&["serenity-attention", "serenity-cap"], "50")),
        Some(cortex::PlanWait::Choose { what: "a boredom talent" })
    );
    // Only a Theorem left.
    let theorem = cortex::talent_name("theorem-unified");
    assert_eq!(wait(&r, &load(&["theorem-unified"], "10")), Some(cortex::PlanWait::Axioms { theorem }));
    // Dead entries: no such talent, and a rank past the talent's.
    let g = load(&["no-such-talent", "logic-root", "logic-root"], "50");
    assert_eq!((r.view(&g).cortex.unwrap().auto.unwrap().waiting, wait(&r, &g)), (0, Some(cortex::PlanWait::Complete)));
}

/// Loading a different build mid-run fills open slots now and swaps the rest at the
/// retirement (removals still wait, 224).
#[test]
fn loading_a_different_build_swaps_at_the_retirement() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "logistics-head", None).unwrap();
    g.career.talents =
        vec![saved(CortexSetup { order: vec!["logic-root".into(), "logic-rational".into()], ..Default::default() })];
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    assert_eq!(g.career.cortex.order, ["logistics-head"], "no point free now: the swap waits");
    assert_eq!(cortex::target(&g).order, ["logic-root"]);
    retire(&r, &mut g);
    assert_eq!(g.career.cortex.order, ["logic-root"]);
}

/// Matt (Dec 15; 376): Cortex changes made while paused are a draft. Buying Head Start,
/// removing it and buying it again while paused grants nothing and spends no once-a-run
/// limit; Resume (the next day played) commits the draft and pays once.
#[test]
fn a_paused_draft_grants_nothing_until_resume_which_pays_once() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    let credits = g.amount("credits");
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    add(&r, &mut g, "logistics-head", None).unwrap();
    assert_eq!(g.amount("credits"), credits, "nothing granted in a draft");
    assert!(g.career.cortex.is_empty(), "nothing works in a draft");
    assert!(g.run.cortex_paid.is_empty(), "the once-a-run limit isn't spent");
    let v = r.view(&g).cortex.unwrap();
    assert!(v.draft);
    assert_eq!(v.draft_changes, 1);
    let head = v.nodes.iter().find(|n| n.id == "logistics-head").unwrap();
    assert!(head.draft && head.on_resume, "516: its point is there, so it waits for Resume only");
    assert!(!v.pending, "381: a drafted addition starts at Resume, not queued for the retirement");
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-head".into() }).unwrap();
    assert_eq!(cortex::free_points(&r, &g), 1, "a pick undone in the same pause refunds at once");
    assert_eq!(g.career.cortex_plan, None, "nothing pending");
    assert_eq!(r.view(&g).cortex.unwrap().draft_changes, 0);
    add(&r, &mut g, "logistics-head", None).unwrap();
    assert_eq!(g.amount("credits"), credits, "still nothing");
    // Resume: the draft commits before the day plays, and Head Start pays once.
    let mut c = g.clone();
    cortex::commit_draft(&r, &mut c);
    assert_eq!(c.amount("credits") - credits, head_start(), "pays once at Resume");
    assert_eq!(c.run.cortex_paid.get("logistics-head"), Some(&1));
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex_draft, None);
    assert_eq!(g.career.cortex.rank("logistics-head"), 1, "works from Resume");
    assert_eq!(g.run.cortex_paid.get("logistics-head"), Some(&1));
    // Unpaused play is as before: a point spent works and pays at once.
    let mut u = open(&r);
    set(&mut u, cortex::INSIGHT, "10");
    let before = u.amount("credits");
    add(&r, &mut u, "logistics-head", None).unwrap();
    assert_eq!(u.amount("credits") - before, head_start());
}

/// (461) A Theorem learned while paused is taken back in the same pause, its Axioms free again
/// and the draft with no change left; one that works takes a respec.
#[test]
fn a_theorem_learned_in_a_draft_can_be_taken_back() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "900000000");
    let ends = |g: &GameState| cortex::axioms_earned(g, cortex::target(g));
    // Both of the Theorem's capstones.
    while ends(&g) < 2 {
        let before = cortex::spent(cortex::target(&g));
        for n in &crate::content::content().cortex.nodes {
            if ["serenity", "logic"].iter().any(|s| n.id.starts_with(s)) {
                let part = (n.kind == crate::content::NodeKind::Split).then_some(0);
                let _ = add(&r, &mut g, &n.id, part);
            }
        }
        assert!(cortex::spent(cortex::target(&g)) > before, "the tree fills");
    }
    let id = "theorem-serenity-logic";
    let (learn, back) = (Action::CortexLearn { theorem: id.into() }, Action::CortexUnlearn { theorem: id.into() });
    let shown = |g: &GameState| r.view(g).cortex.unwrap().theorems.into_iter().find(|t| t.id == id).unwrap();
    assert!(r.apply(&mut g, &back).is_err(), "not learned");
    let was = cortex::target(&g).clone();
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &learn).unwrap();
    assert!(shown(&g).can_unlearn && !shown(&g).can_learn);
    let why = r.apply(&mut g, &Action::CortexRemove { node: "logic-x".into() }).unwrap_err();
    assert!(why.contains("Take the Theorem back"), "{why}");
    r.apply(&mut g, &back).unwrap();
    assert_eq!(cortex::target(&g), &was, "the build as it was");
    let v = r.view(&g).cortex.unwrap();
    assert_eq!(v.draft_changes, 0);
    assert!(shown(&g).can_learn, "its Axioms are free");
    // Learned and played on, it works: a respec's to free, from the draft too.
    r.apply(&mut g, &learn).unwrap();
    r.advance(&mut g, 1);
    assert!(g.career.cortex.theorems.contains(id));
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    assert!(!shown(&g).can_unlearn && r.apply(&mut g, &back).is_err());
}

/// Matt (Dec 19; 408): Save writes the plan as shown, an uncommitted draft applied (and a
/// loaded list's entries not yet taken), and commits nothing; loading it gives that tree.
#[test]
fn saving_writes_the_drafted_plan_and_loading_it_gives_that_tree() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "40");
    add(&r, &mut g, "logic-root", None).unwrap();
    add(&r, &mut g, "logistics-head", None).unwrap();
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-head".into() }).unwrap();
    add(&r, &mut g, "logic-rational", None).unwrap();
    add(&r, &mut g, "logistics-steady", None).unwrap();
    let drafted = cortex::target(&g).clone();
    assert_eq!(drafted.order, ["logic-root", "logic-rational", "logistics-steady"]);
    // The header's retirement line: with one point free, one drafted addition starts at Resume
    // and isn't counted; the other waits for the removal's point (458).
    assert_eq!(cortex::free_now(&r, &g), 1);
    let v = r.view(&g).cortex.unwrap();
    assert_eq!((v.active_talents, v.talents_added, v.talents_removed, v.points_back), (2, 1, 1, 0));
    let save =
        |g: &mut GameState, name: &str| r.apply(g, &Action::SaveTalents { slot: None, name: name.into(), plan: None });
    save(&mut g, "plan").unwrap();
    assert!(g.career.cortex_draft.is_some(), "saving commits nothing");
    assert_eq!(g.career.cortex.order, ["logic-root", "logistics-head"], "nothing drafted works yet");
    assert_eq!(g.career.talents[0].setup.order, drafted.order, "the drafted tree, in order");
    // Another build, then Load: the drafted tree.
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    retire(&r, &mut g);
    set(&mut g, cortex::INSIGHT, "40");
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    let t = cortex::target(&g);
    assert_eq!((&t.ranks, &t.picks, &t.order), (&drafted.ranks, &drafted.picks, &drafted.order));

    // A loaded list with entries not yet taken: the plan as shown is the build, the draft
    // applied, then those entries, in order.
    let mut g = open(&r);
    g.career.talents = vec![saved(CortexSetup {
        order: ["logic-root", "logic-rational", "logic-research"].map(String::from).to_vec(),
        ..Default::default()
    })];
    set(&mut g, cortex::INSIGHT, "10");
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    set(&mut g, cortex::INSIGHT, "21.5");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, ["logic-root", "logic-rational"]);
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "logic-rational".into() }).unwrap();
    // A third point: a hand take in the draft goes on the list's end.
    set(&mut g, cortex::INSIGHT, "40");
    add(&r, &mut g, "logistics-head", None).unwrap();
    let shown = g.career.cortex_auto.clone().unwrap();
    assert_eq!(shown.first().map(String::as_str), Some("logic-root"));
    assert_eq!(shown.last().map(String::as_str), Some("logistics-head"));
    assert!(!shown.iter().any(|e| e == "logic-rational"), "the drafted removal is out of the plan");
    save(&mut g, "plan").unwrap();
    assert_eq!(g.career.talents[1].setup.order, shown);
    assert!(g.career.cortex_draft.is_some(), "saving commits nothing");
}

/// Removing a talent committed before the pause follows *Switching* in a draft too: it
/// stays active until the retirement, its point returned then. The view's one-day peek
/// leaves a draft open (its rates count nothing of it).
#[test]
fn a_draft_removal_of_a_committed_talent_waits_for_the_retirement() {
    let r = rules();
    let mut g = open(&r);
    set(&mut g, cortex::INSIGHT, "10");
    add(&r, &mut g, "logistics-steady", None).unwrap();
    r.apply(&mut g, &Action::CortexDraft).unwrap();
    r.apply(&mut g, &Action::CortexRemove { node: "logistics-steady".into() }).unwrap();
    assert_eq!(cortex::free_now(&r, &g), 0, "its point returns only at the retirement");
    let v = r.view(&g).cortex.unwrap();
    let n = v.nodes.iter().find(|n| n.id == "logistics-steady").unwrap();
    assert!(n.draft && n.pending == Some(crate::view::Pending::Removing));
    assert!(v.pending, "381: a drafted removal of a working talent is queued for the retirement");
    // 408's header line: "Active now: 1 talent · At next retirement: −1 talent, 1 point back".
    assert_eq!((v.active_talents, v.talents_added, v.talents_removed, v.switches, v.points_back), (1, 0, 1, 0, 1));
    assert!(g.career.cortex_draft.is_some(), "the view's peek left the draft open");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.rank("logistics-steady"), 1, "still active after Resume");
    retire(&r, &mut g);
    assert!(g.career.cortex.is_empty());
}

/// A planner edit, as the page sends it (432).
fn plan_step(plan: &CortexSetup, edit: cortex::PlanEdit) -> Result<CortexSetup, String> {
    cortex::plan_edit(plan, &edit)
}

fn plan_add(plan: &CortexSetup, node: &str, part: Option<u32>) -> Result<CortexSetup, String> {
    plan_step(plan, cortex::PlanEdit::Add { node: node.into(), part })
}

/// The done-when's twelve: Logic whole, then two of Logistics.
const TWELVE: [(&str, Option<u32>); 12] = [
    ("logic-root", None),
    ("logic-rational", None),
    ("logic-research", None),
    ("logic-introspect", Some(1)),
    ("logic-science", Some(0)),
    ("logic-contrib", None),
    ("logic-memory", None),
    ("logic-simulate", None),
    ("logic-exchange", None),
    ("logic-x", None),
    ("logistics-head", None),
    ("logistics-gather", None),
];

/// Serenity's capstone by one of its six-point routes, a split socket on it.
const SERENITY: [(&str, Option<u32>); 6] = [
    ("serenity-dream", None),
    ("serenity-sleep", Some(0)),
    ("serenity-introspect", None),
    ("serenity-retire", None),
    ("serenity-exchange", None),
    ("serenity-x", None),
];

fn twelve() -> CortexSetup {
    TWELVE.iter().fold(CortexSetup::default(), |p, (n, part)| plan_add(&p, n, *part).unwrap())
}

/// 432's done-when: with no free point a plan of twelve numbered talents is laid out and
/// saved, the real tree and build untouched; loaded on a fresh respec with eight points it
/// takes talents 1 to 8, and the rest as points come.
#[test]
fn a_plan_of_any_size_saves_and_loads_in_its_order() {
    let r = rules();
    let mut g = open(&r);
    assert_eq!(r.view(&g).cortex.unwrap().free, 0, "no point to spend");
    let plan = twelve();
    let v = crate::view::cortex_planned(&plan, None).unwrap();
    assert_eq!((v.view.points, v.view.talents), (12, 12));
    for (i, (id, part)) in TWELVE.iter().enumerate() {
        let n = v.view.nodes.iter().find(|n| n.id == *id).unwrap();
        assert_eq!(n.numbers, [i as u32 + 1], "{id}: numbered as placed");
        assert_eq!((n.rank, n.pick), (1, *part));
    }
    let before = g.career.clone();
    r.apply(&mut g, &Action::SaveTalents { slot: None, name: "big".into(), plan: Some(plan.clone()) }).unwrap();
    let mut after = g.career.clone();
    assert_eq!(after.talents.len(), 1);
    assert_eq!(r.view(&g).cortex.unwrap().talents[0].points, 12, "its size, as any setup's");
    after.talents.clear();
    assert_eq!(after, before, "saving a plan changes nothing but the library");
    // Eight points, a fresh respec: the load takes 1 to 8 and stops there for now.
    set(&mut g, cortex::INSIGHT, "138");
    r.apply(&mut g, &Action::CortexRespec).unwrap();
    assert_eq!(r.view(&g).cortex.unwrap().points, 8);
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    assert_eq!(g.career.cortex.order, plan.order[..8], "talents 1 to 8, in order");
    assert_eq!(r.view(&g).cortex.unwrap().auto.unwrap().waiting, 4);
    // A ninth point takes talent 9 by itself.
    set(&mut g, cortex::INSIGHT, "170");
    r.advance(&mut g, 1);
    assert_eq!(g.career.cortex.order, plan.order[..9]);
}

/// A plan follows the tree's rules with only the point limit lifted: its lines, a
/// socket's one part, a bridge from either end, what a removal would strand, a Theorem's Axioms
/// (the plan's own).
#[test]
fn a_plan_is_always_a_legal_tree() {
    let empty = CortexSetup::default();
    assert!(plan_add(&empty, "logic-rational", None).is_err(), "nothing joined to it is planned");
    assert!(plan_add(&empty, "logic-introspect", Some(0)).is_err());
    let p = twelve();
    assert!(plan_add(&p, "logic-root", None).is_err(), "at full rank");
    assert!(plan_add(&p, "logic-introspect", None).is_err(), "a socket needs a part");
    // A planned socket switches part in place: same number, one part.
    let q = plan_add(&p, "logic-introspect", Some(0)).unwrap();
    assert_eq!(q.order[3], "logic-introspect#0");
    assert_eq!((q.order.len(), q.picks.get("logic-introspect")), (12, Some(&0)));
    // A bridge opens from either end, and opens the talent at the other (449).
    assert!(plan_add(&p, "bridge-serenity-logistics", None).is_err(), "neither end is planned");
    let b = plan_add(&p, "bridge-logistics-logic", None).unwrap();
    let b = plan_add(&b, "logistics-power", Some(0)).unwrap();
    assert_eq!(b.order.len(), 14);
    // A removal that would strand a talent is refused, as on the real tree.
    assert!(plan_step(&p, cortex::PlanEdit::Remove { node: "logic-exchange".into() }).is_err());
    // An entrance may go while another holds what it opened, a line inward counting (455).
    let q = plan_step(&p, cortex::PlanEdit::Remove { node: "logic-root".into() }).unwrap();
    assert_eq!(q.order[..4], ["logic-research", "logic-science#0", "logic-introspect#1", "logic-rational"]);
    assert!(plan_step(&p, cortex::PlanEdit::Remove { node: "logic-memory".into() }).is_ok());
    // A Theorem takes one Axiom of each of its branches, from the plan's own capstones.
    let learn = |p: &CortexSetup, t: &str| plan_step(p, cortex::PlanEdit::Learn { theorem: t.into() });
    assert!(learn(&p, "theorem-serenity-logic").is_err(), "no Serenity Axiom in the plan");
    let s = SERENITY.iter().fold(p.clone(), |p, (n, part)| plan_add(&p, n, *part).unwrap());
    let t = learn(&s, "theorem-serenity-logic").unwrap();
    let v = crate::view::cortex_planned(&t, None).unwrap().view;
    let th = v.theorems.iter().find(|x| x.id == "theorem-serenity-logic").unwrap();
    assert_eq!((th.learned, th.number, v.talents, v.points, v.axioms_free), (true, Some(19), 19, 18, 0));
    assert!(plan_step(&t, cortex::PlanEdit::Remove { node: "logic-x".into() }).is_err(), "its Axiom pays for it");
    let u = plan_step(&t, cortex::PlanEdit::Unlearn { theorem: "theorem-serenity-logic".into() }).unwrap();
    assert_eq!(u, s, "unlearned, the plan is as before");
    assert_eq!(plan_step(&t, cortex::PlanEdit::Clear).unwrap(), CortexSetup::default());
}

/// What a load does with a Theorem past the points (docs/rules/cortex-setups.md, *Planner*): the
/// nodes fill in order and stop when the points run out, but a Theorem costs no point, so
/// it is learned once its Axioms are free, ahead of the nodes still waiting.
#[test]
fn a_loaded_plans_theorem_does_not_wait_for_points() {
    let r = rules();
    let mut g = open(&r);
    let nodes: Vec<(&str, Option<u32>)> = TWELVE[..10].iter().chain(&SERENITY).chain(&TWELVE[10..]).copied().collect();
    let plan = nodes.iter().fold(CortexSetup::default(), |p, (n, part)| plan_add(&p, n, *part).unwrap());
    let plan = plan_step(&plan, cortex::PlanEdit::Learn { theorem: "theorem-serenity-logic".into() }).unwrap();
    assert_eq!(plan.order.len(), 19);
    r.apply(&mut g, &Action::SaveTalents { slot: None, name: "t".into(), plan: Some(plan.clone()) }).unwrap();
    set(&mut g, cortex::INSIGHT, "560");
    assert_eq!(r.view(&g).cortex.unwrap().points, 16);
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    let mut want = plan.order[..16].to_vec();
    want.push("theorem-serenity-logic".into());
    assert_eq!(g.career.cortex.order, want, "nodes 1 to 16, then Theorem 19; 17 and 18 wait for points");
}

/// Removing a talent renumbers the rest, and the order stays one a load can fill as
/// written: a talent that opened from the removed one moves behind what holds it up now.
#[test]
fn removing_from_a_plan_renumbers_it() {
    let p = twelve();
    let q = plan_step(&p, cortex::PlanEdit::Remove { node: "logic-memory".into() }).unwrap();
    let want: Vec<&str> = p.order.iter().map(String::as_str).filter(|e| *e != "logic-memory").collect();
    assert_eq!(q.order, want, "the rest close up");
    let y = ["logistics-head", "logistics-gather", "logistics-steady"]
        .iter()
        .fold(CortexSetup::default(), |p, n| plan_add(&p, n, None).unwrap());
    let y = plan_step(&y, cortex::PlanEdit::Remove { node: "logistics-head".into() }).unwrap();
    assert_eq!(y.order, ["logistics-steady", "logistics-gather"], "gather opens from steady now");
}

/// Load in planner mode reads a saved setup as a plan (what this tree can't take left out); a save's plan must be such a tree.
#[test]
fn a_saved_setup_loads_into_a_plan_and_only_a_legal_plan_saves() {
    let r = rules();
    let mut g = open(&r);
    let odd = ["logic-root", "logic-rational", "no-such-node", "logic-x"];
    let old = CortexSetup {
        ranks: odd.map(|k| (k.to_string(), 1)).into(),
        order: odd.map(String::from).to_vec(),
        ..Default::default()
    };
    let p = plan_step(&CortexSetup::default(), cortex::PlanEdit::Load { setup: old.clone() }).unwrap();
    assert_eq!(p.order, ["logic-root", "logic-rational"]);
    assert_eq!(cortex::plan_from(&p), p, "a plan reads as itself");
    let save = |g: &mut GameState, plan: &CortexSetup| {
        r.apply(g, &Action::SaveTalents { slot: None, name: "p".into(), plan: Some(plan.clone()) })
    };
    assert!(save(&mut g, &old).is_err(), "not a legal tree");
    let backward = CortexSetup { order: ["logic-rational", "logic-root"].map(String::from).to_vec(), ..p.clone() };
    assert!(save(&mut g, &backward).is_err(), "not in an order a load can fill as written");
    save(&mut g, &p).unwrap();
    save(&mut g, &CortexSetup::default()).unwrap();
    assert_eq!(g.career.talents.len(), 1, "389: the same name replaces in place");
    assert!(g.career.talents[0].setup.is_empty(), "an empty plan saves, as an empty build does");
    // The action's JSON without a plan is as before (a record's lines unchanged).
    let a = Action::SaveTalents { slot: None, name: "p".into(), plan: None };
    assert_eq!(serde_json::to_string(&a).unwrap(), r#"{"type":"save_talents","slot":null,"name":"p"}"#);
}
