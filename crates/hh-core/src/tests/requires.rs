//! (401) Propellant discovery once a career, and a locked program line's "requires X" (its
//! hover card's Locked line).

use super::support::{act, own};
use super::{f, rules};
use crate::content::{content, Condition};
use crate::modules::{career, programs, research};
use crate::state::{Entry, Op, Verb};

const DISCOVERY: &str = "propellant_discovery";
const SYNTHESIS: &str = "propellant_synthesis";

fn shipments_needed() -> u32 {
    match content().event(DISCOVERY).unwrap().condition {
        Condition::ShipmentCompleted { count } => count,
        ref c => panic!("the discovery's condition is a shipment count: {c:?}"),
    }
}

/// Owns a Research Lab, so the item's group is revealed this run.
fn with_lab(r: &crate::Rules, g: &mut crate::GameState) {
    own(g, "research_lab", 1);
    r.advance(g, 1);
}

#[test]
fn propellant_discovery_fires_once_a_career_and_shows_the_research_every_run_after() {
    let r = rules();
    let mut g = r.new_game(1);
    let n = shipments_needed();
    // Run 1 falls short: nothing fires, and the item isn't shown.
    g.run.stats.shipments = n - 1;
    with_lab(&r, &mut g);
    assert!(!g.career.seen_events.contains(DISCOVERY));
    let item = content().research_item(SYNTHESIS).unwrap();
    assert!(!research::visible(&g, item));
    // Run 2 gets there: it fires that run.
    career::new_run(&r, &mut g);
    g.run.stats.shipments = n;
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key(DISCOVERY), "fired in the first run to reach {n} shipments");
    // Run 3: shown from the start (its group once revealed), no shipments yet; the card
    // never shows again, however many shipments.
    career::new_run(&r, &mut g);
    with_lab(&r, &mut g);
    assert!(research::visible(&g, item), "shown in every later run");
    assert!(!g.run.research.contains(SYNTHESIS), "still bought each run");
    g.run.stats.shipments = n;
    r.advance(&mut g, 1);
    assert!(!g.run.events.contains_key(DISCOVERY), "never fires again");
}

#[test]
fn a_save_that_saw_the_discovery_counts_as_unlocked() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.seen_events.insert(DISCOVERY.into());
    with_lab(&r, &mut g);
    assert!(research::visible(&g, content().research_item(SYNTHESIS).unwrap()));
}

#[test]
fn foundation_grant_starts_the_base() {
    let r = rules();
    let mut g = r.new_game(1);
    let base = |g: &crate::GameState, b: &str| g.owned(b);
    let before: Vec<u32> = ["solar_panel", "excavator", "smelter", "launch_pad"].iter().map(|b| base(&g, b)).collect();
    g.career.projects.completions.insert("foundation_grant".into(), 1);
    career::new_run(&r, &mut g);
    let after: Vec<u32> = ["solar_panel", "excavator", "smelter", "launch_pad"].iter().map(|b| base(&g, b)).collect();
    let added: Vec<u32> = after.iter().zip(&before).map(|(a, b)| a - b).collect();
    assert_eq!(added, [2, 2, 1, 1], "2 Solar Panels, 2 Excavators, a Smelter and a Launch Pad on top of the start");
    // 538 (Matt): its panels keep the first day's energy positive with all it gives running.
    assert_eq!(base(&g, "solar_panel"), 3);
    let start = g.amount("energy");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("energy") - start, f("8"), "a change to these buildings' energy rechecks the Grant");
}

/// 538 (Matt): Lunar Cartography makes an Excavator dig 15% more and land cost 20% less, each named
/// where the number is shown; Regolith the player buys is untouched.
#[test]
fn lunar_cartography_digs_more_and_cuts_land() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "excavator", 1);
    own(&mut g, "solar_panel", 3);
    let dug = |g: &crate::GameState| {
        let mut g = g.clone();
        r.advance(&mut g, 1);
        g.run.today.flows["regolith"]["building:excavator"].produced
    };
    let bought =
        |g: &crate::GameState| r.view(g).commands.iter().find(|c| c.id == "buy_regolith").map(|c| c.produces.clone());
    let (dig, land, buy) = (dug(&g), r.view(&g).land_price, bought(&g));
    crate::modules::projects::mark_completed(&mut g, "lunar_cartography");
    let v = r.view(&g);
    assert_eq!(dug(&g), dig * f("1.15"));
    assert_eq!(v.land_price, land * f("0.8"));
    assert_eq!(bought(&g), buy);
    let line = v.building("excavator").unwrap().lines.iter().find(|l| l.resource == "regolith").unwrap().math.clone();
    for (math, by) in [(&line, "1.15"), (&*v.land_math, "0.8")] {
        assert!(math.factors.iter().any(|x| x.label == "Lunar Cartography" && x.value == f(by)), "{math:?}");
    }
}

#[test]
fn a_locked_line_names_what_its_thing_requires() {
    let r = rules();
    let g = r.new_game(1);
    let n = shipments_needed();
    // An event-gated research item: the event's condition, not its title.
    let line = act(Verb::Research, Some(SYNTHESIS), None, None);
    assert_eq!(programs::thing_locked(&r, &g, &line), Some(format!("requires {n} shipments")));
    // A building behind research, a quest, or both (544: the first unmet): each by name.
    let build = |g: &crate::GameState, id: &str| {
        programs::thing_locked(&r, g, &Entry::new(Op::Build { building: id.into(), up_to: None }))
    };
    assert_eq!(build(&g, "smelter").as_deref(), Some("requires Basic Blueprints"));
    assert_eq!(build(&g, "excavator").as_deref(), Some("requires 1.1 — First Light"));
    assert_eq!(build(&g, "refinery").as_deref(), Some("requires Basic Blueprints"));
    let mut taught = g.clone();
    taught.run.research.insert("basic_blueprints".into());
    assert_eq!(build(&taught, "refinery").as_deref(), Some("requires 1.3 — First Shipment"));
    // Seen once, the item waits on its group's gate: a building by name.
    let mut g = g;
    g.career.seen_events.insert(DISCOVERY.into());
    assert_eq!(programs::thing_locked(&r, &g, &line), Some("requires a Research Lab".to_string()));
}

/// (521) A research item behind an Earth Tech row of its own name says which one it waits on.
#[test]
fn an_earth_tech_row_of_the_same_name_is_told_apart() {
    let r = rules();
    let g = r.new_game(1);
    let why = |id: &str| programs::thing_locked(&r, &g, &act(Verb::Research, Some(id), None, None)).unwrap();
    assert_eq!(why("rapid_cycling"), "requires Rapid Cycling (Earth Tech)");
    // Anything else needs no telling apart.
    assert!(!why("precision_lithography").contains("(Earth Tech)"));
}

#[test]
fn quest_and_rank_gates_read_as_names_and_ranks() {
    let r = rules();
    let g = r.new_game(1);
    // A flag the Telescope's quest sets: by name, never the quest's goal.
    let lithography = act(Verb::Research, Some("precision_lithography"), None, None);
    let quest = &content().event("qdeep_space_telescope").unwrap().title;
    assert_eq!(programs::thing_locked(&r, &g, &lithography), Some(format!("requires {quest}")));
    // A rank-opened project: both ranks and the faction (437).
    let fund = act(Verb::Fund, Some("power_exchange"), None, None);
    let why = programs::thing_locked(&r, &g, &fund).unwrap();
    assert_eq!(why, "requires Nationalist rank 5 this timeline, then rank 2 to fund it");
    // (493) A heavy: the first of its conditions that fails, the quest, then its Earth Tech row.
    let ranger = act(Verb::Fund, Some("ship_ranger"), None, None);
    let why = programs::thing_locked(&r, &g, &ranger).unwrap();
    assert!(why.starts_with("requires reaching ") && !why.contains(';'), "{why}");
    let mut h = g.clone();
    h.career.completed_quests.insert("qearths_armada".into());
    assert_eq!(programs::thing_locked(&r, &h, &ranger), Some("requires Ranger-class".to_string()));
    // A career-flag item bought for good isn't locked: the line is done (458).
    let mut g = g;
    let item = content()
        .research
        .iter()
        .find(|x| matches!(x.effect, Some(crate::content::ResearchEffect::CareerFlag { .. })))
        .unwrap();
    let Some(crate::content::ResearchEffect::CareerFlag { flag, .. }) = &item.effect else { unreachable!() };
    g.career.flags.insert(flag.clone());
    let line = act(Verb::Research, Some(&item.id), None, None);
    assert_eq!(programs::thing_locked(&r, &g, &line), None);
}
