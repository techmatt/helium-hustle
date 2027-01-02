//! Program tabs across runs (549, Matt): a new run keeps every tab as it is, whatever ended the
//! last one, and the startup program never loads over Program A's unsaved edits.

use super::support::{act, assign, cheat, four_data_centers, lines, put, retire, write};
use super::{act_2_lines_open, complete_chain_before, f, later, open_meta, reach_arrival, revealed, rules};
use crate::action::{Action, Cheat};
use crate::modules::programs::variables::value;
use crate::modules::{career, programs};
use crate::state::{Entry, GameState, Loadout, Saved, StartupMissed, Verb};
use crate::view::Light;
use crate::Rules;

fn idles(n: u32) -> Vec<Entry> {
    vec![Entry::command("idle", n), Entry::command("cloud_compute", 1)]
}

/// A edited and never saved, B a saved program, C one edited since it was saved, D empty with a
/// Text draft, E lines this run has locked; then two days played, all on A.
fn fill(r: &Rules, g: &mut GameState) {
    g.career.library.push(Loadout::new("Saved", idles(3)));
    r.apply(g, &Action::SetProgram { program: 0, entries: idles(2) }).unwrap();
    r.apply(g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    r.apply(g, &Action::LoadLoadout { loadout: 0, program: 2 }).unwrap();
    r.apply(g, &Action::SetProgram { program: 2, entries: idles(5) }).unwrap();
    r.apply(g, &Action::SetProgramDraft { program: 3, draft: true }).unwrap();
    r.apply(g, &Action::SetProgram { program: 4, entries: vec![Entry::command("dream", 1)] }).unwrap();
    assign(r, g, 0, 2);
    assign(r, g, 1, 1);
}

/// `g`'s new run holds the tabs [`fill`] made, each at its top with nothing done or noted, one
/// processor on A and none elsewhere.
fn kept(g: &GameState, how: &str) {
    assert_eq!(g.run.day, 0, "{how}: a new run");
    let p = &g.run.programs;
    assert_eq!((&p[0].entries, &p[0].saved, p[0].source), (&idles(2), &Saved::Never, None), "{how}: A");
    assert_eq!((&p[1].entries, &p[1].saved, p[1].source), (&idles(3), &Saved::Same, Some(0)), "{how}: B");
    assert_eq!((&p[2].entries, &p[2].saved), (&idles(5), &Saved::Was(idles(3))), "{how}: C");
    assert_eq!((p[2].source, p[2].unsaved()), (Some(0), true), "{how}: C's label and mark");
    assert!(p[3].entries.is_empty() && p[3].draft, "{how}: D's draft");
    assert_eq!(p[4].entries, [Entry::command("dream", 1)], "{how}: E");
    for (i, p) in p.iter().enumerate() {
        assert_eq!((p.entry, p.step, p.processors), (0, 0, u32::from(i == 0)), "{how}: tab {i}");
        assert!(p.repeats.is_empty() && p.unfinished.is_empty() && p.else_if.is_none(), "{how}: tab {i}");
        let r = &p.results;
        assert!(r.lines.is_empty() && r.passed.is_empty() && r.kept.is_empty(), "{how}: tab {i}'s notes");
        assert!(!p.startup_held, "{how}: none marked");
    }
    assert!(g.run.today.lines.is_empty(), "{how}");
}

#[test]
fn every_ending_keeps_every_tab() {
    let r = four_data_centers();
    let ready = || {
        let mut g = revealed(&r, 7);
        fill(&r, &mut g);
        r.advance(&mut g, 1);
        assert!(g.run.programs[0].step > 0 && !g.run.programs[0].results.lines.is_empty());
        g
    };

    let mut g = ready();
    retire(&r, &mut g);
    kept(&g, "by hand");

    let mut g = ready();
    let cap = crate::modules::boredom::cap(&r, &g).expect("Act 2: a cap");
    g.run.resources.insert("boredom".into(), cap);
    r.advance(&mut g, 1);
    assert!(g.career.last_run.as_ref().is_some_and(|l| l.forced));
    kept(&g, "forced");

    let mut g = ready();
    reach_arrival(&r, &mut g);
    assert_eq!((g.saga.ended, g.career.run_number), (1, 1));
    kept(&g, "a fall");

    let mut g = later(&r, 3);
    fill(&r, &mut g);
    cheat(&r, &mut g, Cheat::Warships { count: 160 });
    cheat(&r, &mut g, Cheat::ToArrival);
    for _ in 0..2000 {
        if g.saga.ended > 0 {
            break;
        }
        r.advance(&mut g, 1);
    }
    assert_eq!(g.saga.history[0].outcome, "won");
    kept(&g, "a won timeline");

    // Act 1's end, the Telescope complete.
    let mut g = r.new_game(1);
    complete_chain_before(&mut g, "qdeep_space_telescope");
    fill(&r, &mut g);
    let telescope = crate::content::content().project("deep_space_telescope").unwrap();
    for res in telescope.costs.keys() {
        let c = crate::modules::projects::cost(&r, &g, telescope, res);
        g.career.projects.progress.entry(telescope.id.clone()).or_default().insert(res.clone(), c);
    }
    g.run.project_rates.insert(telescope.id.clone(), [("credits".to_string(), f("1"))].into());
    r.advance(&mut g, 1);
    assert_eq!(g.career.retirements, 1);
    kept(&g, "Act 1's end");
}

/// A program's `retire` line ends the run; it and every other tab stay, and it runs again from its top.
#[test]
fn a_retire_line_keeps_the_tabs() {
    let r = rules();
    let mut g = act_2_lines_open(&r);
    let text = "retire\nidle";
    let program = lines(&r, &g, text);
    put(&r, &mut g, program.clone()).unwrap();
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: idles(4) }).unwrap();
    g.run.enabled_panels.insert(career::RETIREMENT_PANEL.into());
    let run = g.career.run_number;
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, run + 1);
    assert_eq!((&g.run.programs[0].entries, g.run.programs[0].entry), (&program, 0));
    assert_eq!(g.run.programs[1].entries, idles(4));
    // None marked: A runs what it holds, so it retires again once it can.
    g.run.enabled_panels.insert(career::RETIREMENT_PANEL.into());
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, run + 2);
}

/// The startup program marked ("Opening", slot 0) and "Other" (slot 1) in B.
fn marked(r: &Rules) -> GameState {
    let mut g = act_2_lines_open(r);
    g.career.library.push(Loadout::new("Opening", idles(7)));
    g.career.library.push(Loadout::new("Other", idles(4)));
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    g
}

fn shown_start(r: &Rules, g: &GameState) -> usize {
    crate::view::next_start(r, g).rows.iter().filter(|x| x.kind == "program").count()
}

#[test]
fn the_startup_program_loads_over_a_saved_tab_only() {
    let r = rules();
    let mut g = marked(&r);
    // A holds another saved program: startup replaces it, B stays.
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    assert_eq!(shown_start(&r, &g), 1, "the Retirement panel lists it");
    retire(&r, &mut g);
    assert_eq!((&g.run.programs[0].entries, g.run.programs[0].source), (&idles(7), Some(0)));
    assert_eq!((&g.run.programs[1].entries, g.run.programs[1].source), (&idles(4), Some(1)));

    // Edited: it does not load, the edit runs, the light says why from the first day on.
    put(&r, &mut g, idles(9)).unwrap();
    assert_eq!(shown_start(&r, &g), 0, "not listed: it will not load");
    retire(&r, &mut g);
    let light = |g: &GameState| r.view(g).programs[0].status.clone().map(|s| (s.light, s.words())).unwrap();
    assert_eq!((&g.run.programs[0].entries, g.run.programs[0].source), (&idles(9), Some(0)));
    assert_eq!(light(&g), (Light::Yellow, "1 processor · no runs today · Program A has unsaved edits".into()));
    assert_eq!(g.run.programs[1].entries, idles(4));
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].step, 1, "the edit runs");
    assert_eq!(light(&g), (Light::Yellow, "1 processor · 1 of 1 runs in full · Program A has unsaved edits".into()));
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(back, g);
    // Saved, the light is its own again, and an edit after that says nothing of the startup.
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Mine".into() }).unwrap();
    assert_eq!(light(&g).0, Light::Green);
    put(&r, &mut g, idles(8)).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(light(&g).0, Light::Green);

    // A manual Load overwrites without asking, as ever; then the startup loads again.
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, idles(7));
}

/// (667) The page says so as a run starts without its startup program, and why, until Program A is
/// no longer held; each load into a tab counts, and nothing else does.
#[test]
fn a_startup_program_that_did_not_load_says_why() {
    let r = rules();
    let mut g = marked(&r);
    let missed = |g: &GameState| r.view(g).startup_missed;
    let loads = |g: &GameState| r.view(g).programs[0].loads;
    let at = loads(&g);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    assert_eq!((missed(&g), loads(&g)), (None, at + 1));
    retire(&r, &mut g);
    assert_eq!((missed(&g), loads(&g)), (None, at + 2), "the startup program's own load");
    put(&r, &mut g, idles(3)).unwrap();
    assert_eq!(missed(&g), None, "edits alone hold nothing back");
    retire(&r, &mut g);
    assert_eq!((missed(&g), loads(&g)), (Some(StartupMissed::Unsaved), at + 2));
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Mine".into() }).unwrap();
    assert_eq!((missed(&g), loads(&g)), (None, at + 2), "saved: no longer held");
    // Held again, until another program is marked (no run tried that one) or the edits come to the
    // startup program's own lines.
    put(&r, &mut g, idles(5)).unwrap();
    let marked = g.career.startup;
    let own = g.career.library[marked.unwrap() as usize].entries.clone();
    retire(&r, &mut g);
    assert_eq!(missed(&g), Some(StartupMissed::Unsaved));
    let mut other = g.clone();
    r.apply(&mut other, &Action::SetStartup { loadout: Some(1) }).unwrap();
    assert_eq!(missed(&other), None);
    r.apply(&mut g, &Action::SetStartup { loadout: marked }).unwrap();
    assert_eq!(missed(&g), Some(StartupMissed::Unsaved), "the same mark again");
    put(&r, &mut g, own).unwrap();
    assert_eq!(missed(&g), None, "it holds the program now");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Mine".into() }).unwrap();
    // Lines the tab can't take: a program held in the Library that no tab could hold.
    let over = r.p.programs.max_entries + 1;
    g.career.library[0].entries = idles(1).into_iter().cycle().take(over).collect();
    retire(&r, &mut g);
    assert_eq!(missed(&g), Some(StartupMissed::Refused));
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(missed(&back), Some(StartupMissed::Refused));
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    assert_eq!(missed(&g), None, "the player put another program there");
}

/// A Text draft alone, over saved lines, keeps the startup program out; discarded, the light is
/// its own. A failing program's light stays red, with the reason still there.
#[test]
fn a_draft_holds_the_startup_program_back() {
    let r = rules();
    let mut g = marked(&r);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    r.apply(&mut g, &Action::SetProgramDraft { program: 0, draft: true }).unwrap();
    retire(&r, &mut g);
    let p = &g.run.programs[0];
    assert!(p.entries == idles(4) && p.draft && p.startup_held);
    assert_eq!(r.view(&g).programs[0].status.as_ref().unwrap().light, Light::Yellow);
    r.apply(&mut g, &Action::SetProgramDraft { program: 0, draft: false }).unwrap();
    assert!(!r.view(&g).programs[0].status.as_ref().unwrap().words().contains("unsaved"));

    put(&r, &mut g, vec![act(Verb::LoadProgram, Some("Nowhere"), Some(1), None)]).unwrap();
    retire(&r, &mut g);
    r.advance(&mut g, 1);
    let s = r.view(&g).programs[0].status.clone().unwrap();
    assert_eq!(s.light, Light::Red, "{}", s.words());
    assert!(s.words().contains("Program A has unsaved edits"), "{}", s.words());
}

/// Unsaved lines that are the startup program's own are not held back, as a `load` of them is done.
#[test]
fn a_tab_that_already_holds_the_startup_program_is_not_held_back() {
    let r = rules();
    let mut g = marked(&r);
    put(&r, &mut g, idles(7)).unwrap();
    assert!(g.run.programs[0].unsaved());
    retire(&r, &mut g);
    let p = &g.run.programs[0];
    assert!(p.entries == idles(7) && !p.unsaved() && !p.startup_held);
    assert_eq!(p.source, Some(0));
}

/// The same with variables of its own, which the new run has yet to declare (the diff review's).
#[test]
fn a_tab_holding_a_startup_program_with_variables_is_not_held_back() {
    let r = rules();
    let mut g = act_2_lines_open(&r);
    write(&r, &mut g, "var STEP = 1\nSTEP = 5\nidle");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Opening".into() }).unwrap();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    let own = g.run.programs[0].entries.clone();
    put(&r, &mut g, idles(2)).unwrap();
    put(&r, &mut g, vec![]).unwrap();
    put(&r, &mut g, own.clone()).unwrap();
    assert!(g.run.programs[0].unsaved() && g.run.programs[0].source.is_none());
    assert_eq!(shown_start(&r, &g), 1);
    retire(&r, &mut g);
    let p = &g.run.programs[0];
    assert!(p.entries == own && !p.unsaved() && !p.startup_held);
}

/// A draft over the startup program's own lines holds it back too, the light saying so and the
/// Retirement panel not listing it, until no unsaved edits are left: an edit after that says nothing.
#[test]
fn a_draft_over_the_startup_programs_lines_holds_it_until_the_edits_are_gone() {
    let r = rules();
    let why = "Program A has unsaved edits";
    let tip = |g: &GameState| r.view(g).programs[0].status.clone().unwrap().words();
    let draft = |g: &mut GameState, draft| r.apply(g, &Action::SetProgramDraft { program: 0, draft }).unwrap();
    let mut g = marked(&r);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    draft(&mut g, true);
    assert_eq!(shown_start(&r, &g), 0);
    retire(&r, &mut g);
    assert!(g.run.programs[0].entries == idles(7) && g.run.programs[0].draft);
    assert!(tip(&g).contains(why));
    // Applied, the lines are unsaved edits still.
    put(&r, &mut g, idles(8)).unwrap();
    draft(&mut g, false);
    assert!(tip(&g).contains(why));
    // Edited back to the saved lines, none are left; a later edit is not what held it back.
    put(&r, &mut g, idles(7)).unwrap();
    assert!(!g.run.programs[0].startup_held);
    put(&r, &mut g, idles(8)).unwrap();
    assert!(!tip(&g).contains(why));

    // A draft in an empty tab, applied: still held back; discarded instead: not.
    for apply in [true, false] {
        let mut g = marked(&r);
        put(&r, &mut g, vec![]).unwrap();
        draft(&mut g, true);
        retire(&r, &mut g);
        assert!(g.run.programs[0].startup_held);
        if apply {
            put(&r, &mut g, idles(3)).unwrap();
        }
        draft(&mut g, false);
        assert_eq!(g.run.programs[0].startup_held, apply);
    }
}

/// Before Metaprogramming no startup program loads: A keeps its saved lines.
#[test]
fn a_startup_mark_without_metaprogramming_loads_nothing() {
    let r = rules();
    let mut g = marked(&r);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    g.career.flags.remove(programs::META_FLAG);
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, idles(4));
    assert!(!g.run.programs[0].startup_held);
    open_meta(&mut g);
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, idles(7));
}

/// The kept tabs' variables start the run declared: a plain one from its start value, a
/// `timeline var` where it was.
#[test]
fn a_kept_tabs_variables_start_over_or_last_as_their_lines_say() {
    let r = rules();
    let mut g = act_2_lines_open(&r);
    write(&r, &mut g, "var STEP = 1\ntimeline var COUNT = 1\nSTEP = 5\nCOUNT = 5\nidle");
    r.advance(&mut g, 2);
    assert_eq!((value(&g, "STEP"), value(&g, "COUNT")), (f("5"), f("5")));
    retire(&r, &mut g);
    assert_eq!((value(&g, "STEP"), value(&g, "COUNT")), (f("1"), f("5")));
    assert_eq!(g.run.programs[0].entry, 2, "past its `var` lines");
}
