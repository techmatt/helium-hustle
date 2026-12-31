//! (376) The career's unlocked set (`Career.unlocked`) and the Programs editor's lists: every
//! option unlocked at any point this career, grayed when not available now; a line naming
//! one not available now is passed over as any locked line (docs/rules/programs-locked.md).

use super::{logic_open, rules};
use crate::modules::{programs, timeline};
use crate::program_text::instructions;
use crate::state::{Entry, Op, Verb};

const BUILDING: &str = "fabricator";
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
    // The Text view's instruction panel lists `build fabricator`, grayed.
    let groups = instructions(&r, &g, "", 0);
    let build = groups.iter().find(|x| x.name == "Build").unwrap();
    let choice = build.items[0].choices.iter().find(|c| c.text.contains(BUILDING)).expect("listed");
    assert!(choice.unavailable);
    assert!(!build.items[0].text.contains(BUILDING), "the shape's line names one usable now");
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

/// The choice `id` of `verb`'s dropdown: `None` not listed, else whether it is grayed.
fn grayed(v: &crate::view::View, verb: Verb, id: &str) -> Option<bool> {
    let targets = v.verbs.iter().find(|x| x.verb == verb)?.targets.as_ref()?;
    targets.iter().find(|c| c.value == id).map(|c| c.unavailable)
}

/// 495: a project a revealed milestone names is listed, grayed, though it was never open; its
/// line completes, reads and waits. One still "??" is nowhere.
#[test]
fn a_revealed_milestones_project_is_known_before_it_ever_opens() {
    const ARCHIVE: &str = "research_archive";
    let r = rules();
    let mut g = super::revealed(&r, 7);
    super::open_if(&mut g);
    super::open_meta(&mut g);
    let complete = crate::state::Reading::Complete { project: ARCHIVE.into() };
    let read = |g: &crate::GameState| r.view(g).readings.iter().any(|x| x.reading == complete);
    assert_eq!(grayed(&r.view(&g), Verb::Fund, ARCHIVE), None, "still ??");
    assert_eq!(crate::program_text::complete(&r, &g, "fund uni", 0), None);
    assert!(!read(&g));
    // Reached in an earlier timeline: this one's best is 0, so it isn't open.
    g.saga.ideology_record.insert("rationalist".into(), 5);
    assert!(!g.career.unlocked.projects.contains(ARCHIVE), "nothing noted: a loaded save has it at once");
    let v = r.view(&g);
    assert_eq!(grayed(&v, Verb::Fund, ARCHIVE), Some(true));
    assert_eq!(grayed(&v, Verb::Fund, "power_exchange"), None, "another axis's is still ??");
    assert!(read(&g), "an `if` reads it too");
    let c = crate::program_text::complete(&r, &g, "fund uni", 0).expect("completes");
    assert_eq!(c.insert, "versal research archive");
    let groups = instructions(&r, &g, "", 0);
    let mut funds = groups.iter().flat_map(|x| x.all()).filter(|x| x.label.starts_with("fund <project>"));
    assert!(funds.all(|x| x.choices.iter().any(|c| c.name.starts_with("Universal Research Archive") && c.unavailable)));
    // The line reads, and waits.
    let parsed = crate::program_text::parse(&r, &g, "fund universal research archive");
    assert_ne!(parsed.lines[0].status, "red");
    let line = Entry::new(crate::program_text::parse_op("fund universal research archive").unwrap());
    r.apply(&mut g, &crate::Action::SetProgram { program: 0, entries: vec![line] }).unwrap();
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[0], Some(crate::state::LineOutcome::Skipped), "waits");
}

/// 495: a track the Earth Tech screen shows is known before it opens; one it hides is not, until
/// it has been open. A line naming a closed track is passed over, as any locked line.
#[test]
fn a_track_the_screen_shows_is_known_and_its_line_waits_unlocked() {
    use crate::modules::{career, earth_tech};
    let r = rules();
    let mut g = super::revealed(&r, 7);
    super::open_if(&mut g);
    super::open_meta(&mut g);
    // No track in content waits on a quest today: one that would, "Opens with ...".
    let quest = "qearths_armada";
    let mut waits = crate::content::content().earth_tech_track("industry").unwrap().clone();
    (waits.id, waits.requires) = ("waits".into(), Some(quest.into()));
    assert!(!earth_tech::track_open(&r, &g, &waits) && career::track_known(&r, &g, &waits));
    assert_eq!(earth_tech::track_closed(&r, &g, &waits), Some(Ok(quest)));
    // Fringe: hidden until its scene, so on no list.
    let v = r.view(&g);
    assert!(v.earth_tech.as_ref().unwrap().tracks.iter().any(|t| t.id == "fringe" && t.hidden));
    assert_eq!(grayed(&v, Verb::Focus, "fringe"), None);
    assert_eq!(crate::program_text::complete(&r, &g, "focus fri", 0), None);
    // Known (open in an earlier timeline) and closed: grayed, completed, passed over free.
    g.career.unlocked.tracks.insert("fringe".into());
    assert_eq!(grayed(&r.view(&g), Verb::Focus, "fringe"), Some(true));
    assert_eq!(crate::program_text::complete(&r, &g, "focus fri", 0).expect("completes").insert, "nge");
    assert_ne!(crate::program_text::parse(&r, &g, "focus fringe").lines[0].status, "red");
    let focus = |t: &str| Entry::new(crate::program_text::parse_op(&format!("focus {t}")).unwrap());
    assert_eq!(programs::locked(&r, &g, &focus("fringe")).as_deref(), Some("Fringe is not open yet"));
    let lines = vec![focus("industry, fringe"), focus("society")];
    r.apply(&mut g, &crate::Action::SetProgram { program: 0, entries: lines }).unwrap();
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 1);
    let ran = super::outcomes(&g);
    assert_eq!((ran[0], ran[1]), (None, Some(crate::state::LineOutcome::Ran)), "passed over free");
    assert!(g.saga.earth_tech.ticked.iter().eq(["society"]));
    // Open, it runs.
    g.saga.timeline.as_mut().unwrap().number = 9;
    assert_eq!(programs::locked(&r, &g, &focus("fringe")), None);
}

/// 495: a row's picks are listed once the Earth Tech screen shows the row's name.
#[test]
fn picks_are_known_where_the_screen_names_their_row() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    super::open_if(&mut g);
    super::open_meta(&mut g);
    let v = r.view(&g);
    let (mut named, mut hidden) = (0, 0);
    for t in &v.earth_tech.as_ref().unwrap().tracks {
        for (u, p) in t.upgrades.iter().flat_map(|u| u.parts.iter().map(move |p| (u, p))) {
            let shown = u.known && !t.hidden;
            assert_eq!(grayed(&v, Verb::Pick, p.id).is_some(), shown, "{}", p.id);
            *(if shown { &mut named } else { &mut hidden }) += 1;
        }
    }
    assert!(named > 0 && hidden > 0, "{named} {hidden}");
}
