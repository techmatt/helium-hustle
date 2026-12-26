//! 501: what a pad holds, and the side quests whose rewards last through retirements and
//! falls (1.a Big Launch, 2.e Known on Earth, 2.f Early Warning, 2.g Charged Start), with the
//! debug grant a checkpoint uses.

use super::support::{cheat, own, retire};
use super::{complete_chain_before, f, later, revealed, rules, set};
use crate::action::Cheat;
use crate::modules::{economy, research, shipments};
use crate::{Fx, GameState, Rules};

fn done(g: &GameState, id: &str) -> bool {
    g.career.completed_quests.contains(id)
}

fn started(r: &Rules, g: &GameState, id: &str) -> bool {
    r.view(g).side_quests.iter().any(|q| q.id == id)
}

/// Checks `holds` now, after a retirement and after a fall, each on the new run's day 0.
fn through_resets(r: &Rules, g: &mut GameState, holds: impl Fn(&GameState, &str)) {
    retire(r, g);
    assert_eq!(g.run.day, 0);
    holds(g, "after a retirement");
    super::fall(r, g);
    assert_eq!(g.run.day, 0);
    holds(g, "after a fall");
    r.advance(g, 1);
    holds(g, "a day later");
}

#[test]
fn a_pad_holds_80_then_100_then_125_and_returns_in_20_days() {
    let r = rules();
    let mut g = later(&r, 1);
    own(&mut g, "launch_pad", 1);
    let card = |g: &GameState| r.view(g).pads.remove(0);
    let v = card(&g);
    assert_eq!((v.capacity, v.capacity_math.base, v.capacity_math.factors.len()), (f("80"), f("80"), 0));
    // A full pad of Helium-3 at demand 1 pays Big Launch's goal exactly.
    let goal = &crate::content::content().event("qbig_launch").unwrap().condition;
    let crate::content::Condition::LaunchCredits { amount } = goal else { panic!("{goal:?}") };
    assert_eq!(*amount, r.p.shipments.base_values["he3"] * v.capacity);
    g.career.completed_quests.insert("qbig_launch".into());
    assert_eq!(card(&g).capacity, f("100"));
    // The talent multiplies what the quest adds to.
    g.career.cortex.ranks.insert("logistics-pads".into(), 1);
    let v = card(&g);
    assert_eq!((v.capacity, shipments::pad_capacity(&r, &g)), (f("125"), f("125")));
    let m = &v.capacity_math;
    assert_eq!((m.base, m.value, m.factors.len()), (f("80"), f("125"), 2));
    assert!(m.factors[0].add && m.factors[0].value == f("20"), "{:?}", m.factors[0]);
    assert_eq!(m.factors[1].value, f("1.25"));
    set(&mut g, "propellant", "25");
    set(&mut g, "energy", "100");
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = f("125");
    r.apply(&mut g, &crate::Action::Launch { pad: 0 }).unwrap();
    assert_eq!(card(&g).cooldown, 20);
    through_resets(&r, &mut g, |g, when| assert!(shipments::pad_capacity(&r, g) >= f("100"), "{when}"));
}

/// 2.e: from timeline 2, rank 5 on all three axes on one day. The career's bests (2.b's
/// measure) don't count.
#[test]
fn known_on_earth_asks_for_todays_ranks_and_keeps_geopolitical_intelligence() {
    let r = rules();
    let (quest, item) = ("qknown_on_earth", "geopolitical_intelligence");
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    r.advance(&mut g, 1);
    assert!(!started(&r, &g, quest), "not in timeline 1");
    super::fall(&r, &mut g);
    for a in crate::content::AXES {
        g.career.max_ideology_ranks.insert(a.to_string(), 5);
    }
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest), "best ranks don't count");
    assert!(done(&g, "qthree_voices"), "they do for 2.b");
    super::set_rank(&r, &mut g, crate::content::AXES[0], 6);
    super::set_rank(&r, &mut g, crate::content::AXES[1], 6);
    r.advance(&mut g, 1);
    assert!(!done(&g, quest), "two of three");
    for a in crate::content::AXES {
        super::set_rank(&r, &mut g, a, 6);
    }
    assert!(!g.run.research.contains(item));
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    kept(&r, &mut g, item);
}

/// 2.f: once ATLAS has been met, 250 land, the land under buildings counted.
#[test]
fn early_warning_counts_all_land_and_keeps_threat_forecasting() {
    let r = rules();
    let (quest, item) = ("qearly_warning", "threat_forecasting");
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    r.advance(&mut g, 1);
    assert!(!started(&r, &g, quest), "ATLAS is not met yet");
    g.career.flags.insert("atlas_met".into());
    own(&mut g, "solar_panel", 3);
    let built = economy::land_owned(&g) - g.amount("land");
    assert!(built > Fx::ZERO, "the panels stand on land");
    g.run.resources.insert("land".into(), f("249") - built);
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest));
    let p = r.view(&g).side_quests.into_iter().find(|q| q.id == quest).unwrap().progress.unwrap();
    assert_eq!((p.now, p.target), (f("249"), f("250")));
    g.add("land", Fx::ONE);
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    kept(&r, &mut g, item);
}

/// The research is owned now and on day 0 of every later run, and gone from the Research panel.
fn kept(r: &Rules, g: &mut GameState, item: &str) {
    let holds = |g: &GameState, when: &str| {
        assert!(research::owned(g, crate::content::content().research_item(item).unwrap()), "{when}");
        assert!(g.run.research.contains(item), "{when}: what reads the run's research sees it");
        assert!(r.view(g).research.iter().all(|x| x.id != item || !x.visible), "{when}: not for sale");
    };
    holds(g, "at once");
    // A program's line for it is done, never locked; the editor's list doesn't gray it.
    let v = r.view(g);
    let row = v.verbs.iter().find(|x| x.verb == crate::state::Verb::Research).unwrap();
    let choice = row.targets.as_ref().unwrap().iter().find(|c| c.value == item);
    assert!(choice.is_some_and(|c| !c.unavailable), "offered, not grayed");
    let mut played = g.clone();
    super::open_if(&mut played);
    super::support::put_ok(
        r,
        &mut played,
        vec![super::support::act(crate::state::Verb::Research, Some(item), None, None)],
    );
    assert!(r.view(&played).programs[0].locked.iter().all(Option::is_none));
    r.advance(&mut played, 1);
    assert_eq!(super::outcomes(&played)[0], Some(crate::state::LineOutcome::Done));
    assert!(research::holds_kept(g));
    through_resets(r, g, holds);
}

/// 2.g: 600 Energy held at once; then runs start with 100 Energy, not 20 more on top.
#[test]
fn charged_start_starts_every_run_with_100_energy() {
    let r = rules();
    let quest = "qcharged_start";
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    g.career.flags.insert("act2".into());
    own(&mut g, "battery", 20);
    set(&mut g, "energy", "300");
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest));
    let mut plain = g.clone();
    retire(&r, &mut plain);
    assert_eq!(plain.amount("energy"), r.p.economy.starting_resources["energy"], "without it");
    set(&mut g, "energy", "700");
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    assert!(g.amount("energy") <= f("700") + f("50"), "nothing is paid as it completes");
    retire(&r, &mut g);
    assert_eq!(g.amount("energy"), f("100"), "after a retirement");
    super::fall(&r, &mut g);
    assert_eq!(g.amount("energy"), f("100"), "after a fall");
}

/// The debug grant (a checkpoint's): the lasting reward from now, no ship, once.
#[test]
fn a_granted_side_quest_gives_its_lasting_reward_alone() {
    let r = rules();
    let mut g = later(&r, 3);
    let ships = g.saga.timeline.as_ref().unwrap().swarm.ships.len();
    let science = g.amount("science");
    let grant = |g: &mut GameState, q: &str| cheat(&r, g, Cheat::SideQuest { quest: q.into() });
    let points = |g: &GameState| crate::modules::cortex::points(&r, g).earned;
    let before = points(&g);
    for q in ["qbig_launch", "qfull_cluster", "qknow_thyself", "qship_of_your_own"] {
        grant(&mut g, q);
        grant(&mut g, q);
        assert!(done(&g, q));
    }
    assert_eq!(g.amount("science") - science, f("50"), "once");
    assert_eq!(shipments::pad_capacity(&r, &g), f("100"));
    assert_eq!(points(&g), before + 1);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.ships.len(), ships, "no ship");
    let main = Cheat::SideQuest { quest: "qsmelting".into() };
    assert!(r.apply(&mut g, &crate::Action::Cheat { cheat: main }).is_err(), "a main quest is refused");
}
