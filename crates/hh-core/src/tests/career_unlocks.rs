//! (376) The career's unlocked set (`Career.unlocked`) and the Programs editor's lists: every
//! option unlocked at any point this career, grayed when not available now; a line naming
//! one not available now is passed over as any locked line (docs/rules/programs.md).

use super::{logic_open, rules};
use crate::modules::{programs, timeline};
use crate::program_text::instructions;
use crate::state::{Entry, Op, Verb};

const BUILDING: &str = "refinery";
const RESEARCH: &str = "advanced_blueprints";

#[test]
fn a_building_unlocked_in_an_earlier_run_is_listed_grayed_and_its_line_passed_over() {
    let r = rules();
    let mut g = logic_open(&r);
    assert!(!g.career.unlocked.buildings.contains(BUILDING));
    g.run.research.insert(RESEARCH.into());
    r.advance(&mut g, 1);
    assert!(g.career.unlocked.buildings.contains(BUILDING), "noted on the day it is unlocked");
    // A retirement past Act 1: the new run hasn't the research.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    super::support::retire(&r, &mut g);
    r.advance(&mut g, 1);
    let v = r.view(&g);
    let b = v.buildings.iter().find(|b| b.id == BUILDING).unwrap();
    assert!(!b.unlocked && b.known, "locked this run, known this career");
    // Run's choices (a building with upkeep): listed, grayed.
    let run = v.verbs.iter().find(|x| x.verb == Verb::Run).unwrap();
    let c = run.targets.as_ref().unwrap().iter().find(|c| c.value == BUILDING).expect("listed");
    assert!(c.unavailable);
    // The Text view's instruction panel lists `build refinery`, grayed.
    let groups = instructions(&r, &g, "", 0);
    let build = groups.iter().find(|x| x.name == "Build").unwrap();
    let choice = build.items[0].choices.iter().find(|c| c.text.contains("refinery")).expect("listed");
    assert!(choice.unavailable);
    assert!(!build.items[0].text.contains("refinery"), "the shape's line names one usable now");
    // At run time the line is passed over (locked), as before.
    let line = Entry::new(Op::Build { building: BUILDING.into(), up_to: None });
    assert!(programs::locked(&r, &g, &line).is_some());
    assert!(programs::feature_locked(&r, &g, &line).is_none());
}

/// 386 (381's deferred row): a building unlocked by research bought while paused, then Retire
/// at once with no day run between, is noted by the retirement itself.
#[test]
fn a_retirement_notes_what_the_run_unlocked_since_its_last_day() {
    let r = rules();
    let mut g = logic_open(&r);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.run.research.insert(RESEARCH.into());
    assert!(!g.career.unlocked.buildings.contains(BUILDING), "no day has run since");
    super::support::retire(&r, &mut g);
    assert!(g.career.unlocked.buildings.contains(BUILDING), "noted at the retirement");
}

#[test]
fn the_set_is_kept_through_a_fall() {
    let r = rules();
    let mut g = logic_open(&r);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    g.run.research.insert(RESEARCH.into());
    r.advance(&mut g, 1);
    assert!(g.career.unlocked.buildings.contains(BUILDING));
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert!(g.career.unlocked.buildings.contains(BUILDING), "kept through the fall");
}
