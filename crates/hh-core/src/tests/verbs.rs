//! `act` lines (`<verb> <target> [amount]`) and the readings that guard them
//! (docs/rules/programs-verbs.md; docs/rules/programs-readings.md).

use super::support::{act, put, var};
use super::{all_lines_open, f, outcomes, rules, set};
use crate::modules::{career, economy, programs};
use crate::state::{Amount, Entry, GameState, Holding, LineOutcome as O, Reading, Verb};
use crate::{Action, Fx, Rules};

/// A new game with every line open and research too (First Light's panel).
fn game(r: &Rules) -> GameState {
    let mut g = all_lines_open(r);
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    // Launch Pads opens with Full Load.
    g.career.completed_quests.insert("qfull_load".into());
    g
}

/// Runs line 0 of program 0 once (one step; nothing else in the day matters
/// here): its outcome, `None` for a locked line (skipped free).
fn run_line(r: &Rules, g: &mut GameState, e: Entry) -> Option<O> {
    put(r, g, vec![e]).unwrap();
    r.advance(g, 1);
    outcomes(g)[0]
}

/// A pad command's line (`load pads [good]`, `launch pads [good]`).
fn pad(command: &str, good: Option<&str>) -> Entry {
    Entry::new(crate::state::Op::command(command, good, 1))
}

/// [`run_line`] for a line that runs.
fn run_one(r: &Rules, g: &mut GameState, e: Entry) -> O {
    run_line(r, g, e).expect("ran")
}

/// `n` copies of `b`, all free as a new game's starting copies are (`Holding::starting`);
/// `support::own`'s copies are paid for.
fn own_free(g: &mut GameState, b: &str, n: u32) {
    g.run.buildings.insert(b.into(), Holding::starting(n));
    economy::refresh(g);
}

#[test]
fn run_sets_how_many_run_and_is_done_when_so() {
    let r = rules();
    let mut g = game(&r);
    // Excavators aren't unlocked in a new game: the line is locked, skipped free.
    own_free(&mut g, "excavator", 3);
    assert_eq!(run_line(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::N(1)))), None);
    assert_eq!(g.active("excavator"), 3);
    // First Light done, they run. (A Solar Panel has no upkeep, so it can't be switched off at
    // all, 269; stopping Data Centers would take the program's own processors.)
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    assert_eq!(run_one(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::N(1)))), O::Ran);
    assert_eq!(g.active("excavator"), 1, "exactly N run");
    assert_eq!(run_one(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::N(1)))), O::Done);
    assert_eq!(run_one(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::N(0)))), O::Ran);
    assert_eq!(g.active("excavator"), 0, "0 stops them");
    assert_eq!(run_one(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::N(5)))), O::Ran);
    assert_eq!(g.active("excavator"), 3, "N past what is owned runs all owned");
    assert_eq!(run_one(&r, &mut g, act(Verb::Run, Some("excavator"), None, Some(Amount::All))), O::Done);
}

#[test]
fn research_buys_once_and_is_done_after() {
    let r = rules();
    let mut g = game(&r);
    let item = crate::content::content()
        .research
        .iter()
        .find(|it| it.requires.is_none() && crate::modules::research::visible(&g, it))
        .expect("an open item")
        .id
        .clone();
    let line = act(Verb::Research, Some(&item), None, None);
    assert_eq!(run_one(&r, &mut g, line.clone()), O::Failed, "no science");
    set(&mut g, "science", "100000");
    assert_eq!(run_one(&r, &mut g, line.clone()), O::Ran);
    assert!(g.run.research.contains(&item));
    assert_eq!(run_one(&r, &mut g, line), O::Done, "already researched: done");
}

#[test]
fn pad_lines_with_nothing_to_do_cost_the_step_only() {
    let r = rules();
    let mut g = game(&r);
    let mut early = g.clone();
    early.career.completed_quests.remove("qfull_load");
    assert_eq!(
        run_line(&r, &mut early, pad("launch_pads", None)),
        None,
        "locked (before Full Load is done): skipped free"
    );
    own_free(&mut g, "launch_pad", 1);
    own_free(&mut g, "solar_panel", 10);
    set(&mut g, "he3", "0");
    set(&mut g, "propellant", "100");
    // The same day with and without the line: only the line's outcome differs.
    let mut bare = g.clone();
    put(&r, &mut bare, vec![]).unwrap();
    r.advance(&mut bare, 1);
    for line in [pad("launch_pads", None), pad("load_pads", Some("he3"))] {
        let mut h = g.clone();
        assert_eq!(run_one(&r, &mut h, line), O::Done, "no pad ready, nothing to load");
        assert_eq!(h.run.resources, bare.run.resources, "no costs, no boredom");
    }
}

/// `free processors` folds a guard into one reading: above 0 exactly when
/// `assign processors <tab> all` would add some; `idle pads` counts pads with
/// no cargo aboard, which `set pads` switches before a loaded one (468).
#[test]
fn folded_readings_guard_assign_and_set_pads_exactly() {
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "launch_pad", 2);
    own_free(&mut g, "solar_panel", 10);
    own_free(&mut g, "data_center", 3);
    let read = |g: &GameState, what: Reading| programs::reading(&r, g, &what);
    let n = |v: i64| Some(Fx::from_int(v));
    let free = |g: &GameState| programs::capacity(g) - programs::assigned(g);
    assert!(free(&g) > 0, "new Data Centers' processors start unassigned");
    assert_eq!(read(&g, Reading::FreeProcessors), n(i64::from(free(&g))));
    let all = act(Verb::AssignProcessors, None, Some(1), Some(Amount::All));
    assert_eq!(run_one(&r, &mut g, all.clone()), O::Ran);
    r.advance(&mut g, 1);
    assert_eq!(read(&g, Reading::FreeProcessors), n(0));
    assert_eq!(run_one(&r, &mut g, all), O::Done, "none free: nothing to add");
    // New pads have No cargo: both idle.
    let idle = |g: &GameState| read(g, Reading::IdlePads);
    assert!(g.run.pads.iter().all(|p| p.good.is_none()));
    assert_eq!(idle(&g), n(2));
    // Both pads on He-3 and empty: both idle; cargo on one leaves the other.
    for p in &mut g.run.pads {
        p.good = Some("he3".into());
    }
    assert_eq!(idle(&g), n(2));
    g.run.pads[0].cargo = f("1");
    assert_eq!(idle(&g), n(1));
    // `set pads titanium` switches the empty He-3 pad first, the loaded one when it needs both.
    let set_ti = |n| act(Verb::SetPads, Some("titanium"), None, Some(Amount::N(n)));
    let goods = |g: &GameState| g.run.pads.iter().map(|p| p.good.clone().unwrap_or_default()).collect::<Vec<_>>();
    assert_eq!(run_one(&r, &mut g, set_ti(1)), O::Ran);
    assert_eq!(goods(&g), ["he3", "titanium"], "the loaded pad stays");
    assert_eq!(run_one(&r, &mut g, set_ti(2)), O::Ran);
    assert_eq!(goods(&g), ["titanium", "titanium"]);
    let v = r.view(&g);
    assert!(v.readings.iter().any(|x| x.reading == Reading::FreeProcessors));
    assert!(v.readings.iter().any(|x| x.reading == Reading::IdlePads));
}

#[test]
fn pad_lines_and_readings_address_pads_by_good() {
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "launch_pad", 2);
    own_free(&mut g, "solar_panel", 10);
    assert_eq!(g.run.pads.len(), 2);
    let set_ti = act(Verb::SetPads, Some("titanium"), None, Some(Amount::N(1)));
    assert_eq!(run_one(&r, &mut g, set_ti.clone()), O::Ran);
    assert_eq!(g.run.pads.iter().filter(|p| p.good.as_deref() == Some("titanium")).count(), 1);
    assert_eq!(g.run.pads[0].good.as_deref(), Some("titanium"), "a No-cargo pad switches, in pad order");
    assert_eq!(run_one(&r, &mut g, set_ti), O::Done, "one carries it already");
    set(&mut g, "titanium", "40");
    set(&mut g, "he3", "0");
    assert_eq!(run_one(&r, &mut g, pad("load_pads", Some("titanium"))), O::Ran);
    let per = crate::modules::shipments::load_amount(&r, &g);
    let cargo = |g: &GameState, good: &str| {
        g.run.pads.iter().filter(|p| p.good.as_deref() == Some(good)).fold(Fx::ZERO, |s, p| s + p.cargo)
    };
    assert_eq!((cargo(&g, "titanium"), cargo(&g, "he3")), (per, Fx::ZERO));
    // A full titanium pad, fuel aboard: `launch pads titanium` ships it alone.
    let ti = g.run.pads.iter().position(|p| p.good.as_deref() == Some("titanium")).unwrap();
    g.run.pads[ti].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "100");
    // Paused, it doesn't launch: done.
    g.run.pads[ti].paused = true;
    assert_eq!(run_one(&r, &mut g, pad("launch_pads", Some("titanium"))), O::Done);
    g.run.pads[ti].paused = false;
    assert_eq!(run_one(&r, &mut g, pad("launch_pads", Some("titanium"))), O::Ran);
    assert_eq!(g.run.stats.shipments, 1);
}

#[test]
fn load_program_and_assign_processors_reach_other_tabs() {
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "data_center", 3);
    own_free(&mut g, "solar_panel", 10);
    put(&r, &mut g, vec![Entry::command("idle", 2)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Idle".into() }).unwrap();
    assert_eq!(run_one(&r, &mut g, act(Verb::LoadProgram, Some("Idle"), Some(2), None)), O::Ran);
    assert_eq!(g.run.programs[2].entries, vec![Entry::command("idle", 2)]);
    assert_eq!(run_one(&r, &mut g, act(Verb::LoadProgram, Some("missing"), Some(2), None)), O::Failed);
    let free = programs::capacity(&g) - programs::assigned(&g);
    assert!(free > 0);
    assert_eq!(run_one(&r, &mut g, act(Verb::AssignProcessors, None, Some(2), Some(Amount::All))), O::Ran);
    assert_eq!(g.run.programs[2].processors, free, "all: every processor not on another program");
    assert_eq!(run_one(&r, &mut g, act(Verb::AssignProcessors, None, Some(2), Some(Amount::All))), O::Done);
    // 360: up to N with spare processors only, never taken from another program.
    let others = programs::assigned(&g) - g.run.programs[2].processors;
    assert_eq!(
        run_one(&r, &mut g, act(Verb::AssignProcessors, None, Some(2), Some(Amount::N(99)))),
        O::Done,
        "all spare already"
    );
    // 493: its hover says why it gave none.
    let why = r.view(&g).programs[0].results[0].as_ref().and_then(|x| x.why.as_ref().map(|w| w.plain()));
    assert!(why.is_some_and(|w| w.starts_with("no other processor is free, so Program C keeps ")));
    assert_eq!(programs::assigned(&g) - g.run.programs[2].processors, others, "none taken from the others");
    assert_eq!(run_one(&r, &mut g, act(Verb::AssignProcessors, None, Some(2), Some(Amount::N(1)))), O::Ran);
    assert_eq!(g.run.programs[2].processors, 1);
    assert_eq!(run_one(&r, &mut g, act(Verb::AssignProcessors, None, Some(2), Some(Amount::N(99)))), O::Ran);
    assert_eq!(g.run.programs[2].processors, free, "as many as are spare");
    // Loading into its own tab: the new lines start at the top (395: its own lines saved).
    put(&r, &mut g, vec![act(Verb::LoadProgram, Some("Idle"), Some(0), None)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Loader".into() }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].entries, vec![Entry::command("idle", 2)]);
}

/// (395) A program's `load ... into <tab>` never replaces unsaved edits: the line is done,
/// the step only, its own tab's light yellow naming the tab, until the tab is saved to the
/// Library or loaded into by hand. An empty tab, or lines as loaded or saved, load.
#[test]
fn a_load_line_never_replaces_a_tabs_unsaved_edits() {
    use crate::view::Light;
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "data_center", 3);
    own_free(&mut g, "solar_panel", 10);
    let idle = vec![Entry::command("idle", 2)];
    let mine = vec![Entry::command("idle", 3)];
    let load = act(Verb::LoadProgram, Some("Idle"), Some(1), None);
    let set = |g: &mut GameState, program: u32, entries: &[Entry]| {
        r.apply(g, &Action::SetProgram { program, entries: entries.to_vec() }).unwrap();
    };
    let save = |g: &mut GameState, program: u32, name: &str| {
        r.apply(g, &Action::SaveLoadout { program, slot: None, name: name.into() }).unwrap();
    };
    let status = |g: &GameState| r.view(g).programs[0].status.clone().unwrap();
    set(&mut g, 1, &idle);
    assert!(g.run.programs[1].unsaved(), "written from scratch, never saved");
    save(&mut g, 1, "Idle");
    assert!(!g.run.programs[1].unsaved());
    set(&mut g, 1, &[]);
    assert!(!g.run.programs[1].unsaved(), "an empty tab never counts");
    // Into the empty tab: loads.
    assert_eq!(run_one(&r, &mut g, load.clone()), O::Ran);
    assert_eq!(g.run.programs[1].entries, idle);
    assert!(!g.run.programs[1].unsaved(), "as loaded");
    // Edited since: held back pass after pass, done, the light yellow and naming the tab.
    set(&mut g, 1, &mine);
    assert!(g.run.programs[1].unsaved());
    for _ in 0..3 {
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[0], Some(O::Done));
        assert_eq!(g.run.programs[1].entries, mine, "the unsaved lines stay");
        let s = status(&g);
        assert_eq!((s.light, s.full), (Light::Yellow, 0), "{}", s.words());
        assert!(s.words().ends_with(": Program B has unsaved edits"), "{}", s.words());
    }
    // Edited back to the lines as loaded: nothing unsaved, and it holds them already.
    r.apply(&mut g, &Action::EditProgram { program: 1, entries: idle.clone(), from: vec![None] }).unwrap();
    assert!(!g.run.programs[1].unsaved(), "back to what was loaded");
    set(&mut g, 1, &mine);
    // Saved to the Library: the next pass loads.
    save(&mut g, 1, "Mine");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(g.run.programs[1].entries, idle);
    assert_eq!(status(&g).light, Light::Green);
    // A manual Load from the Library replaces unsaved lines without a block, and clears it.
    set(&mut g, 1, &mine);
    let at = programs::loadout_named(&g, Some("Mine")).unwrap();
    set(&mut g, 1, &[Entry::command("idle", 4)]);
    r.apply(&mut g, &Action::LoadLoadout { loadout: at, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].entries, mine);
    assert!(!g.run.programs[1].unsaved());
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[1].entries, idle, "the line loads again");
    // Into its own tab, its own lines unsaved: held back too.
    let own_tab = act(Verb::LoadProgram, Some("Idle"), Some(0), None);
    assert_eq!(run_one(&r, &mut g, own_tab.clone()), O::Done);
    assert_eq!(g.run.programs[0].entries, vec![own_tab]);
    assert!(status(&g).words().ends_with(": Program A has unsaved edits"), "{}", status(&g).words());
    // The state is saved state: a reloaded game holds it.
    let back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    assert!(back.run.programs[0].unsaved() && !back.run.programs[1].unsaved());
}

/// (398) A tab with a Text draft not applied yet (`SetProgramDraft`) counts as unsaved for
/// the load block, its lines as loaded or the tab empty, until the page says the draft is
/// gone; it is no program edit (the run stays hands-free).
#[test]
fn a_load_line_never_replaces_a_tab_with_an_unapplied_text_draft() {
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "data_center", 3);
    own_free(&mut g, "solar_panel", 10);
    let idle = vec![Entry::command("idle", 2)];
    let mine = vec![Entry::command("idle", 3)];
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: mine.clone() }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Mine".into() }).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: idle.clone() }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Idle".into() }).unwrap();
    assert!(!g.run.programs[1].unsaved(), "as saved");
    let draft = |g: &mut GameState, draft: bool| {
        r.apply(g, &Action::SetProgramDraft { program: 1, draft }).unwrap();
    };
    draft(&mut g, true);
    assert!(g.run.programs[1].unsaved() && r.view(&g).programs[1].draft);
    let load = act(Verb::LoadProgram, Some("Mine"), Some(1), None);
    assert_eq!(run_one(&r, &mut g, load), O::Done);
    assert_eq!(g.run.programs[1].entries, idle, "the drafted tab's lines stay");
    let s = r.view(&g).programs[0].status.clone().unwrap();
    assert!(s.words().ends_with(": Program B has unsaved edits"), "{}", s.words());
    // An empty tab with a draft counts too.
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: vec![] }).unwrap();
    assert!(g.run.programs[1].unsaved(), "an empty tab's draft is work");
    // Discarded (or applied): the next pass loads.
    draft(&mut g, false);
    assert!(!g.run.programs[1].unsaved());
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(g.run.programs[1].entries, mine);
    assert!(crate::modules::achievements::hand_act(&g, &Action::SetProgramDraft { program: 1, draft: true }).is_none());
    assert!(r.apply(&mut g, &Action::SetProgramDraft { program: 9, draft: true }).is_err(), "no such tab");
}

#[test]
fn retire_fails_until_retiring_is_allowed_then_retires_at_the_days_end() {
    let r = rules();
    let mut g = game(&r);
    let line = || act(Verb::Retire, None, None, None);
    // Never in Act 1 (288), its panel open or not: the line is locked (563).
    assert_eq!(run_line(&r, &mut g, line()), None);
    g.run.enabled_panels.insert(career::RETIREMENT_PANEL.into());
    assert_eq!(run_line(&r, &mut g, line()), None);
    assert!(career::retire_blocker(&g).is_some());
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.run.enabled_panels.remove(career::RETIREMENT_PANEL);
    assert_eq!(run_one(&r, &mut g, line()), O::Failed);
    g.run.enabled_panels.insert(career::RETIREMENT_PANEL.into());
    put(&r, &mut g, vec![act(Verb::Retire, None, None, None)]).unwrap();
    let run = g.career.run_number;
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, run + 1);
    let last = g.career.last_run.as_ref().unwrap();
    assert!(!last.forced, "a voluntary retirement, summary and all");
    assert_eq!(last.days, 4, "the day it ran, played out");
}

#[test]
fn set_program_refuses_act_lines_with_the_wrong_slots() {
    let r = rules();
    let mut g = game(&r);
    let bad = [
        act(Verb::Run, Some("no_such"), None, Some(Amount::N(1))),
        // No upkeep, so it can't be switched off (269).
        act(Verb::Run, Some("solar_panel"), None, Some(Amount::N(1))),
        act(Verb::Run, Some("battery"), None, Some(Amount::N(1))),
        // `run` needs its amount.
        act(Verb::Run, Some("excavator"), None, None),
        act(Verb::SetMassDriver, Some("regolith"), None, None),
        act(Verb::SetMassDriver, None, None, None),
        act(Verb::Focus, Some("no_track"), None, None),
        act(Verb::Pick, Some("fringe_first"), None, None),
        act(Verb::SendScience, None, None, Some(Amount::N(7))),
        act(Verb::SendScience, None, None, Some(Amount::N(110))),
        act(Verb::SendScience, None, None, Some(Amount::All)),
        act(Verb::LoadTalents, Some(" "), None, None),
        act(Verb::Research, None, None, None),
        act(Verb::SetPads, Some("he3"), None, None),
        act(Verb::SetPads, Some("he3"), None, Some(Amount::All)),
        pad("launch_pads", Some("regolith")),
        act(Verb::AssignProcessors, None, Some(99), Some(Amount::N(1))),
        act(Verb::Retire, Some("x"), None, None),
        act(Verb::LoadProgram, Some("x"), None, None),
    ];
    for e in bad {
        assert!(put(&r, &mut g, vec![e.clone()]).is_err(), "{e:?}");
    }
    // Before the logic unlock, a verb line is taken but locked, like any line but a command.
    g.career.flags.clear();
    put(&r, &mut g, vec![act(Verb::Retire, None, None, None)]).unwrap();
    assert!(r.view(&g).programs[0].locked[0].is_some());
}

#[test]
fn fund_sets_every_cost_rate_as_the_panel_does() {
    let r = rules();
    let mut g = game(&r);
    let fund = |a| act(Verb::Fund, Some("foundation_grant"), None, a);
    // 405: not open yet, a wait: it runs (never a free locked line), a skip, no rate; `fund P 0`
    // there is done (nothing to stop).
    assert_eq!(run_line(&r, &mut g, fund(Some(Amount::N(3)))), Some(O::Skipped));
    assert!(g.run.project_rates.is_empty());
    assert_eq!(r.view(&g).programs[0].locked[0], None, "not a locked line");
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(0)))), O::Done);
    g.run.enabled_projects.insert("foundation_grant".into());
    set(&mut g, "credits", "0");
    set(&mut g, "titanium", "0");
    let rates = |g: &GameState| g.run.project_rates.get("foundation_grant").cloned().unwrap_or_default();
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(3)))), O::Ran);
    assert_eq!(rates(&g).get("credits"), Some(&Fx::from_int(3)));
    assert_eq!(rates(&g).get("titanium"), Some(&Fx::from_int(3)));
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(3)))), O::Done, "already at that rate: the step only");
    // The most a day is the funding cap.
    let grant = crate::content::content().project("foundation_grant").unwrap();
    let most = |res: &str| crate::modules::projects::max_rate(&r, &g, grant, res);
    let (credits_max, titanium_max) = (most("credits"), most("titanium"));
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(1_000_000)))), O::Ran);
    assert_eq!(rates(&g).get("credits"), Some(&credits_max), "capped at the most a day");
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(20)))), O::Ran);
    assert_eq!(rates(&g).get("credits"), Some(&Fx::from_int(20)));
    assert_eq!(rates(&g).get("titanium"), Some(&titanium_max), "each cost capped on its own");
    assert_eq!(run_one(&r, &mut g, fund(Some(Amount::N(0)))), O::Ran);
    assert!(rates(&g).is_empty(), "0 stops it");
    assert_eq!(run_one(&r, &mut g, fund(None)), O::Ran);
    assert_eq!(rates(&g).get("titanium"), Some(&titanium_max), "no amount: the most, as all");
    // 405: completed, the line is done and sets no rate.
    g.run.project_rates.clear();
    g.career.projects.completions.insert("foundation_grant".into(), 1);
    assert_eq!(run_line(&r, &mut g, fund(Some(Amount::All))), Some(O::Done));
    assert!(g.run.project_rates.is_empty(), "no rate on a completed project");
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(true), "Blocks tints it held");
    assert!(put(&r, &mut g, vec![act(Verb::Fund, Some("no_such"), None, None)]).is_err());
    assert!(put(&r, &mut g, vec![act(Verb::Fund, None, None, None)]).is_err());
}

/// 462: a save may hold a rate and progress in a resource its project no longer takes (here
/// Foundation Grant's science). The rate draws nothing, the fund
/// line sets the costs of now and the program runs on past it, and the project completes on them.
#[test]
fn a_fund_line_runs_past_a_resource_its_project_no_longer_costs() {
    let r = rules();
    let mut g = game(&r);
    let id = "foundation_grant";
    g.run.enabled_projects.insert(id.into());
    g.run.project_rates.entry(id.into()).or_default().insert("science".into(), f("10"));
    g.career.projects.progress.entry(id.into()).or_default().insert("science".into(), f("200"));
    set(&mut g, "science", "300");
    let fund = act(Verb::Fund, Some(id), None, Some(Amount::All));
    put(&r, &mut g, vec![fund, Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran), "the fund line");
    r.advance(&mut g, 1);
    assert!(outcomes(&g)[1].is_some(), "the program runs on past it");
    assert_eq!(g.amount("science"), f("300"), "the old rate draws nothing");
    let p = crate::content::content().project(id).unwrap();
    for res in p.costs.keys() {
        assert_eq!(
            g.run.project_rates[id].get(res),
            Some(&crate::modules::projects::max_rate(&r, &g, p, res)),
            "{res}"
        );
        let cost = crate::modules::projects::cost(&r, &g, p, res);
        g.career.projects.progress.get_mut(id).unwrap().insert(res.clone(), cost);
    }
    r.advance(&mut g, 1);
    assert!(crate::modules::projects::finished(&g, p), "complete on the costs of now");
}

#[test]
fn the_fund_verb_switches_off_in_config() {
    let r = Rules::new(&super::baseline_with(&[("programs", "fund_verb", serde_json::json!(0))])).unwrap();
    let mut g = game(&r);
    let fund = act(Verb::Fund, Some("foundation_grant"), None, Some(Amount::All));
    put(&r, &mut g, vec![fund.clone()]).unwrap();
    assert_eq!(r.view(&g).programs[0].locked[0].as_deref(), Some("the fund verb is off"));
    let v = crate::view::build(&r, &g);
    assert!(!v.verbs.iter().any(|x| x.verb == Verb::Fund));
    // Held (as a loadout brings it), the fund line is skipped free when run.
    g.run.enabled_projects.insert("foundation_grant".into());
    g.run.programs[0].entries = vec![fund];
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], None);
    assert!(g.run.project_rates.is_empty());
}

#[test]
fn an_act_line_is_flat_json() {
    let e = act(Verb::SetPads, Some("he3"), None, Some(Amount::N(2)));
    let json = serde_json::to_string(&e).unwrap();
    assert_eq!(json, r#"{"op":"act","verb":"set_pads","target":"he3","amount":{"n":2}}"#);
    let back: Entry =
        serde_json::from_str(r#"{"op":"act","verb":"assign_processors","tab":1,"amount":"all"}"#).unwrap();
    assert_eq!(back, act(Verb::AssignProcessors, None, Some(1), Some(Amount::All)));
}

/// 359: `set speed <speed | pause>` runs as a step and is the day's ask
/// (`speed_asked`); 50x and 200x wait each for its research (locked, skipped free).
#[test]
fn set_game_speed_is_the_days_ask_and_only_speeds_the_player_has() {
    use crate::program_text::{op_text, parse_op};
    let r = rules();
    let mut g = game(&r);
    for (line, want) in [("set speed 10x", 10), ("Set Speed 3", 3), ("set speed pause", 0)] {
        let op = parse_op(line).unwrap();
        assert_eq!(parse_op(&op_text(&op)), Ok(op.clone()), "{line} round trip");
        assert_eq!(run_one(&r, &mut g, Entry::new(op)), O::Ran, "{line}");
        assert_eq!(programs::speed_asked(&g), Some(want), "{line}");
    }
    assert_eq!(op_text(&parse_op("set speed 10").unwrap()), "set speed 10x");
    // No speed line today: no ask.
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(programs::speed_asked(&g), None);
    // Only the game's speeds.
    assert!(put(&r, &mut g, vec![Entry::new(parse_op("set speed 7x").unwrap())]).is_err());
    assert!(parse_op("set speed").is_err());
    // A speed is never a variable.
    let p = crate::program_text::parse(&r, &g, "set speed SPEED");
    assert_eq!(p.lines[0].status, "red", "{:?}", p.lines[0]);
    // 50x waits for Accelerated Scheduling.
    let fast = Entry::new(parse_op("set speed 50x").unwrap());
    assert_eq!(run_line(&r, &mut g, fast.clone()), None, "locked: skipped free");
    assert_eq!(programs::speed_asked(&g), None);
    let faster = Entry::new(parse_op("set speed 200x").unwrap());
    let why = |g: &crate::GameState, e: &Entry| programs::locked(&r, g, e);
    assert_eq!(why(&g, &fast).as_deref(), Some("requires Accelerated Scheduling"));
    assert_eq!(why(&g, &faster).as_deref(), Some("requires Priority Scheduling"));
    super::support::own_kept(&r, &mut g, &["accelerated_scheduling"]);
    assert_eq!(run_one(&r, &mut g, fast), O::Ran);
    assert_eq!(programs::speed_asked(&g), Some(50));
    // 563: 200x is a second research.
    assert_eq!(run_line(&r, &mut g, faster.clone()), None);
    super::support::own_kept(&r, &mut g, &["priority_scheduling"]);
    assert_eq!(run_one(&r, &mut g, faster), O::Ran);
    assert_eq!(programs::speed_asked(&g), Some(200));
}

/// 359: a saved program's name is quoted in a line (`load "Program A, run 1" into C`).
#[test]
fn a_quoted_load_line_loads_a_saved_program_named_with_a_comma() {
    use crate::program_text::{op_text, parse_op};
    let r = rules();
    let mut g = game(&r);
    put(&r, &mut g, vec![Entry::command("idle", 2)]).unwrap();
    let name = "Program A, run 1";
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: name.into() }).unwrap();
    let op = parse_op("load \"Program A, run 1\" into tab c").unwrap();
    assert_eq!(Entry::new(op.clone()), act(Verb::LoadProgram, Some(name), Some(2), None));
    assert_eq!(op_text(&op), "load \"Program A, run 1\" into C", "360: the tab by its letter");
    assert_eq!(parse_op("load \"Program A, run 1\" into C"), Ok(op.clone()));
    assert_eq!(run_one(&r, &mut g, Entry::new(op)), O::Ran);
    assert_eq!(g.run.programs[2].entries, vec![Entry::command("idle", 2)]);
}

/// (391) With an empty library, `load` and `load talents` are still offered, naming the
/// library's placeholder; a line left on it does nothing and is done, inside `until done:`
/// too; once a program is saved the placeholder goes.
#[test]
fn an_empty_library_offers_its_placeholder_and_a_line_on_it_is_done() {
    use crate::program_text::{instructions, op_text, parse_op};
    use crate::state::Op;
    let r = rules();
    let mut g = game(&r);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    assert!(g.career.library.is_empty() && g.career.talents.is_empty());
    let targets = |g: &GameState, verb: Verb| -> Vec<String> {
        let v = r.view(g);
        let x = v.verbs.iter().find(|x| x.verb == verb).expect("offered");
        x.targets.as_ref().unwrap().iter().map(|c| c.value.clone()).collect()
    };
    assert_eq!(targets(&g, Verb::LoadProgram), [programs::NO_SAVED_PROGRAMS]);
    assert_eq!(targets(&g, Verb::LoadTalents), [programs::NO_SAVED_TALENTS]);
    let groups = instructions(&r, &g, "", 0);
    let meta = groups.iter().find(|x| x.name == "Metaprogramming").expect("meta");
    let text = |label: &str| meta.items.iter().find(|i| i.label == label).map(|i| i.text.clone());
    assert_eq!(text("load talents \"<setup>\"").as_deref(), Some("load talents \"<no saved talents>\""));
    assert_eq!(text("load \"<program>\" into <tab>").as_deref(), Some("load \"<no saved programs>\" into A"));
    // The line reads back as itself and does nothing, done.
    let load = act(Verb::LoadProgram, Some(programs::NO_SAVED_PROGRAMS), Some(2), None);
    let talents = act(Verb::LoadTalents, Some(programs::NO_SAVED_TALENTS), None, None);
    for e in [&load, &talents] {
        assert_eq!(parse_op(&op_text(&e.op)), Ok(e.op.clone()));
    }
    assert_eq!(run_one(&r, &mut g, load.clone()), O::Done);
    assert_eq!(run_one(&r, &mut g, talents.clone()), O::Done);
    let own_tab = act(Verb::LoadProgram, Some(programs::NO_SAVED_PROGRAMS), Some(0), None);
    assert_eq!(run_one(&r, &mut g, own_tab), O::Done);
    assert!(g.run.programs[2].entries.is_empty());
    // Inside `until done:` the block is done at its first pass: the line after it runs.
    let block = vec![Entry::new(Op::UntilDone {}), load.indent(), talents.indent(), Entry::command("idle", 1)];
    put(&r, &mut g, block).unwrap();
    r.advance(&mut g, 4);
    assert_eq!(outcomes(&g)[3], Some(O::Ran), "{:?}", outcomes(&g));
    // A saved program replaces the placeholder in the list.
    put(&r, &mut g, vec![Entry::command("idle", 2)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Idle".into() }).unwrap();
    assert_eq!(targets(&g, Verb::LoadProgram), ["Idle"]);
}

/// 393: a pad line is its command's line, one form: `2x load pads` repeats; with nothing to
/// load it is done, the step only; a good after it works on that good's pads alone.
/// The plain line is open before program logic
/// (it is a command), a line naming a good only with it.
#[test]
fn pad_lines_are_one_form_and_repeat() {
    use crate::program_text::{op_text, parse, parse_op};
    use crate::state::Op;
    let r = rules();
    let mut g = game(&r);
    own_free(&mut g, "launch_pad", 2);
    own_free(&mut g, "solar_panel", 10);
    set(&mut g, "he3", "0");
    set(&mut g, "titanium", "0");
    let line = |command: &str, good, count| Op::command(command, good, count);
    let two = line("load_pads", None, 2);
    for text in ["2x load pads", "2x load pads all", "2 x Load Pads", "2x load_pads"] {
        assert_eq!(parse_op(text), Ok(two.clone()), "{text}");
    }
    assert_eq!(op_text(&two), "2x load pads");
    assert_eq!(parse_op("3x launch pads titanium"), Ok(line("launch_pads", Some("titanium"), 3)));
    assert_eq!(op_text(&line("launch_pads", Some("he3"), 1)), "launch pads helium-3");
    assert!(parse_op("load pads castle").unwrap_err().contains("no good"), "an unknown good says so");
    assert!(parse_op("load pads 3").unwrap_err().contains("3x load pads"), "a trailing count's hint");
    // A count from a variable, as any command's.
    var(&r, &mut g, "BATCH", f("2"));
    let p = parse(&r, &g, "BATCH x load pads helium-3");
    assert_eq!(p.entries[0].var.as_deref(), Some("BATCH"), "{:?}", p.lines);
    // Nothing to load: done, and the day is the day without the line.
    let mut bare = g.clone();
    put(&r, &mut bare, vec![]).unwrap();
    r.advance(&mut bare, 1);
    let mut h = g.clone();
    assert_eq!(run_one(&r, &mut h, Entry::new(two.clone())), O::Done);
    assert_eq!(h.run.resources, bare.run.resources, "no costs, no boredom");
    // Titanium on one pad, stock for it: a repeated `load pads titanium` loads once per run.
    assert_eq!(run_one(&r, &mut g, act(Verb::SetPads, Some("titanium"), None, Some(Amount::N(1)))), O::Ran);
    set(&mut g, "titanium", "40");
    let per = crate::modules::shipments::load_amount(&r, &g);
    let cargo = |g: &GameState| g.run.pads.iter().fold(Fx::ZERO, |s, p| s + p.cargo);
    let steps = g.run.programs[0].processors;
    let twice = Entry::new(line("load_pads", Some("titanium"), 2 * steps));
    put(&r, &mut g, vec![twice, Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(cargo(&g), per.mul_int(i64::from(steps)), "a load each run");
    assert_eq!(g.run.programs[0].entry, 0, "the repeat goes on");
    r.advance(&mut g, 1);
    assert_eq!(cargo(&g), per.mul_int(i64::from(2 * steps)));
    assert_eq!(g.run.programs[0].entry, 1, "then the next line");
    // A count from a variable at 0: done in full, not the light's "no pad ready".
    let mut zero = g.clone();
    super::open_meta(&mut zero);
    var(&r, &mut zero, "NONE", Fx::ZERO);
    let mut none = Entry::new(line("launch_pads", None, 1));
    none.var = Some("NONE".into());
    put(&r, &mut zero, vec![none]).unwrap();
    r.advance(&mut zero, 1);
    let light = r.view(&zero).programs[0].status.clone().unwrap();
    assert_eq!(outcomes(&zero)[0], Some(O::Done));
    assert!(light.steps == light.full && !light.words().contains("no pad ready"), "{}", light.words());
    // `load pads helium-3` leaves the titanium pad alone: no He-3 pad, so done.
    assert_eq!(run_one(&r, &mut g, Entry::new(line("load_pads", Some("he3"), 1))), O::Done);
    // Before program logic the plain line is open, a good's waits; no such good is refused.
    let mut early = r.new_game(1);
    assert!(!programs::logic_unlocked(&early));
    own_free(&mut early, "launch_pad", 1);
    assert_eq!(programs::locked(&r, &early, &Entry::new(line("load_pads", None, 1))), None);
    assert!(programs::locked(&r, &early, &Entry::new(line("load_pads", Some("he3"), 1))).is_some());
    assert!(put(&r, &mut early, vec![Entry::new(line("load_pads", Some("energy"), 1))]).is_err());
    assert!(put(&r, &mut early, vec![Entry::new(line("idle", Some("he3"), 1))]).is_err());
}
