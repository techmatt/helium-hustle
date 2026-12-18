//! Bootstrap (293, Matt's rulings of 2026-12-07): Fringe row 4's `forever` project (295), the
//! lines it opens (`focus`, `pick`, `send science`, the run number and
//! timeline readings, `%`), the startup program, the loop-safe verbs (`run`, `load`), the
//! Cheats-on programming unlocks and an old save's removed lines.

use super::support::{act, cheat, retire};
use super::{f, reach_arrival, revealed, rules};
use crate::action::{Action, Cheat};
use crate::modules::{cortex, earth_tech, programs, projects};
use crate::state::{
    Amount, Clause, Cmp, Condition, CortexSetup, Entry, GameState, LineOutcome as O, Loadout, Op, Reading, Verb,
};
use crate::Rules;

/// An Act 2 game with every programming unlock owned, as Cheats on gives it (ruling 6).
fn booted(r: &Rules) -> GameState {
    let mut g = revealed(r, 7);
    cheat(r, &mut g, Cheat::ProgrammingUnlocks);
    g
}

/// Ruling 6: Cheats on own every programming unlock, free, and mark nothing accelerated.
#[test]
fn the_programming_unlocks_cheat_owns_every_unlock_without_accelerating() {
    let r = rules();
    let mut g = revealed(&r, 7);
    assert!(!r.view(&g).programming_unlocks_owned);
    assert!(!programs::bootstrap_open(&g));
    cheat(&r, &mut g, Cheat::ProgrammingUnlocks);
    let v = r.view(&g);
    assert!(v.programming_unlocks_owned && v.if_open && v.startup_open);
    assert!(g.career.flags.contains("programming") && crate::modules::research::opens_program_readings(&g));
    assert!(projects::completed(&g, "conditional_logic") && projects::completed(&g, "bootstrap"));
    assert!(g.cheated && !g.accelerated, "a cheat, not an accelerator");
    // A fall keeps them: career flags and `forever` projects.
    reach_arrival(&r, &mut g);
    assert!(r.view(&g).programming_unlocks_owned);
}

/// The startup program loads into the first tab at every run's start: after a retirement
/// and after a fall alike; before Bootstrap none can be marked.
#[test]
fn the_startup_program_loads_after_a_retirement_and_after_a_fall() {
    let r = rules();
    let mut plain = revealed(&r, 7);
    let lines = vec![Entry::command("idle", 2), Entry::command("cloud_compute", 1)];
    r.apply(&mut plain, &Action::SetProgram { program: 0, entries: lines.clone() }).unwrap();
    r.apply(&mut plain, &Action::SaveLoadout { program: 0, slot: None, name: "Opening".into() }).unwrap();
    assert!(r.apply(&mut plain, &Action::SetStartup { loadout: Some(0) }).is_err(), "Bootstrap first");

    let mut g = booted(&r);
    g.career.library = plain.career.library.clone();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    assert!(r.apply(&mut g, &Action::SetStartup { loadout: Some(3) }).is_err(), "no such slot");
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, lines, "loaded after a retirement");
    assert_eq!((g.run.programs[0].entry, g.run.programs[0].step), (0, 0));
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(g.run.programs[0].entries, lines, "loaded after a fall");
    assert_eq!(g.career.startup, Some(0), "the mark outlives the timeline");
    // Deleting its slot clears it; a later slot moves up with it.
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Second".into() }).unwrap();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(1) }).unwrap();
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!(g.career.startup, Some(0), "moved up with its slot");
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!(g.career.startup, None);
}

/// A program of `if timeline % 2 = 1` / `load` / `focus` / `pick` / `send science` / `load
/// cortex` lines does each job once, then shows each as done while it loops (ruling 1).
#[test]
fn a_bootstrap_program_does_each_job_once_then_is_done_while_it_loops() {
    let r = rules();
    let mut g = booted(&r);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    let setup = CortexSetup {
        ranks: [("serenity-cap".to_string(), 1)].into(),
        order: vec!["serenity-cap".into()],
        ..CortexSetup::default()
    };
    let saved = vec![Entry::command("idle", 1)];
    g.career.library.push(Loadout {
        name: "Late".into(),
        entries: saved.clone(),
        cortex: None,
        variables: Default::default(),
    });
    g.career.talents.push(crate::state::TalentSetup { name: "Late".into(), setup });
    // The row the pick names, reached; an open track to focus.
    cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: "fringe_first".into() });
    let track = crate::content::content()
        .earth_tech_tracks
        .iter()
        .find(|t| earth_tech::track_open(&r, &g, t))
        .expect("an open track")
        .id
        .clone();
    let odd = Clause { modulo: Some(2), ..Clause::new(Reading::Timeline, Cmp::Eq, f("1")) };
    let lines = vec![
        Entry::new(Op::If { when: Condition { first: odd, rest: None } }),
        act(Verb::LoadProgram, Some("Late"), Some(1), None).indent(),
        act(Verb::Focus, Some(&track), None, None).indent(),
        act(Verb::Pick, Some("fringe_dividends"), None, None).indent(),
        act(Verb::SendScience, None, None, Some(Amount::N(30))).indent(),
        act(Verb::LoadTalents, Some("Late"), None, None).indent(),
    ];
    // It reads back from its text, every line open.
    let text = crate::program_text::to_text(&lines);
    assert!(text.starts_with("if timeline % 2 = 1\n"), "{text}");
    let parsed = crate::program_text::parse(&r, &g, &text);
    assert_eq!(parsed.entries, lines, "{text}");
    assert!(parsed.lines.iter().all(|l| l.status == "ok" || l.status == "blank"), "{:?}", parsed.lines);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines }).unwrap();
    g.run.programs[0].processors = 1;
    // One step a day: the if, then each line once.
    let mut first = Vec::new();
    for _ in 0..6 {
        r.advance(&mut g, 1);
        let o = super::outcomes(&g);
        first.push(o);
    }
    let ran: Vec<Option<O>> = (0..6).map(|k| first[k][k]).collect();
    assert_eq!(ran, [Some(O::True), Some(O::Ran), Some(O::Ran), Some(O::Ran), Some(O::Ran), Some(O::Ran)]);
    assert_eq!(g.run.programs[1].entries, saved, "loaded into Program B");
    assert_eq!(g.saga.earth_tech.ticked, [track.clone()].into(), "focused");
    assert!(earth_tech::held(&g, "fringe_dividends"), "picked");
    assert_eq!(g.saga.earth_tech.funnel, 30);
    assert_eq!(g.career.cortex_auto.as_deref(), Some(&["serenity-cap".to_string()][..]), "the setup is the plan");
    // Looping: each is done, the step only.
    let mut again = Vec::new();
    for k in 0..6 {
        r.advance(&mut g, 1);
        again.push(super::outcomes(&g)[k]);
    }
    assert_eq!(again[0], Some(O::True));
    assert!(again[1..].iter().all(|o| *o == Some(O::Done)), "{again:?}");
    // 395: a hand-edited tab holds unsaved edits, which `load` never replaces; saved, the
    // next pass restores the named program from the top.
    let edited = vec![Entry::command("idle", 3)];
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: edited.clone() }).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[1].entries, edited);
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "Edited".into() }).unwrap();
    // One step a day: the six lines round to the `load` again.
    r.advance(&mut g, 6);
    assert_eq!(g.run.programs[1].entries, saved);
}

/// `pick` on a row not reached does nothing and the program moves on, its tab's light no
/// worse for it; the line is no trouble in the hover.
#[test]
fn pick_on_a_row_not_reached_is_skipped_and_no_trouble() {
    let r = rules();
    let mut g = booted(&r);
    let lines = vec![act(Verb::Pick, Some("heavy_lift"), None, None), Entry::command("idle", 1)];
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines }).unwrap();
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[0], Some(O::Skipped));
    let tally = g.run.today.steps[&0];
    assert_eq!((tally.taken, tally.full), (1, 1), "in full, as the tab's light counts it");
    let view = r.view(&g);
    let tip = &view.programs[0].status.as_ref().unwrap().tip;
    assert!(!tip.contains("Pick"), "{tip}");
}

/// Ruling 3 (Fringe row 4 since 295, Matt, Dec 8): the row opens Bootstrap; its lines are
/// locked (amber) before it is built; built, the row shows Theorize gives Insight, gives its
/// effect and no longer offers the project.
#[test]
fn fringe_row_4_opens_bootstrap_then_gives_theorize_insight() {
    let r = rules();
    let mut g = revealed(&r, 7);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    let focus = act(Verb::Focus, Some("industry"), None, None);
    let modded = Entry::new(Op::If {
        when: Condition {
            first: Clause { modulo: Some(4), ..Clause::new(Reading::RunNumber, Cmp::Eq, f("1")) },
            rest: None,
        },
    });
    for e in [&focus, &modded] {
        assert_eq!(programs::locked(&r, &g, e).as_deref(), Some(programs::BOOTSTRAP_LOCKED));
    }
    let row = |g: &GameState| {
        let et = r.view(g).earth_tech.unwrap();
        let t = et.tracks.iter().find(|t| t.id == "fringe").unwrap();
        let u = t.upgrades.iter().find(|u| u.row == 4).unwrap();
        (u.name.to_string(), u.reached)
    };
    assert_eq!(row(&g), ("Bootstrap".to_string(), false));
    let p = crate::content::content().project("bootstrap").unwrap();
    assert!(!projects::unlocked(&r, &g, p), "not before its row");
    cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: "bootstrap_tech".into() });
    assert!(projects::unlocked(&r, &g, p), "the row opens the project");
    // Theorize's Insight is unavailable until it is built.
    let theorize = crate::content::content().command("theorize").unwrap();
    let insight = |g: &GameState| programs::flows(&r, g, theorize).1.get("insight").copied();
    assert_eq!(insight(&g), None);
    projects::mark_completed(&mut g, "bootstrap");
    assert_eq!(row(&g).0, "Theorize gives Insight");
    assert!(!projects::unlocked(&r, &g, p), "no longer offered");
    assert_eq!(insight(&g), Some(f("0.05")));
    // 361 (Matt, #13556): Theorize makes science now, and still the row's Insight beside it.
    assert_eq!(programs::flows(&r, &g, theorize).1.get("science").copied(), Some(f("1")));
    g.run.research.insert("thought_experiments".into());
    g.run.resources.insert("energy".into(), f("10"));
    g.run.resources.insert("science".into(), crate::fx::Fx::ZERO);
    let had = g.amount("insight");
    programs::execute(&r, &mut g, theorize, "program:0", "program:0:0", None);
    assert_eq!((g.amount("science"), g.amount("insight") - had), (f("1"), f("0.05")));
    for e in [&focus, &modded] {
        assert_eq!(programs::locked(&r, &g, e), None);
    }
}

/// Ruling 1: `run` replaces `pause` and `resume`; an old saved `pause` line loads as a line
/// that doesn't read, the rest of its program and the library kept, and an old save's reset
/// plan is dropped.
#[test]
fn an_old_save_with_pause_lines_and_a_reset_plan_still_loads() {
    let r = rules();
    let g = revealed(&r, 7);
    let mut v: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
    let lines = serde_json::json!([
        {"op": "act", "verb": "pause", "target": "data_center", "amount": {"n": 1}},
        {"op": "command", "command": "idle", "count": 2},
        {"op": "act", "verb": "resume", "target": "smelter", "amount": "all", "indented": true}
    ]);
    v["run"]["programs"][0]["entries"] = lines.clone();
    v["career"]["library"] = serde_json::json!([{"name": "Old", "entries": lines}]);
    v["saga"]["reset_plan"] = serde_json::json!({"0": 0});
    let back = GameState::from_json(&v.to_string()).expect("loads");
    let want = vec![
        Entry::new(Op::Unparsed { text: "pause data center 1".into() }),
        Entry::command("idle", 2),
        Entry::new(Op::Unparsed { text: "resume smelter all".into() }).indent(),
    ];
    assert_eq!(back.run.programs[0].entries, want);
    assert_eq!(back.career.library[0].entries, want);
    let why = crate::program_text::parse_op("pause data center 1").unwrap_err();
    assert!(why.contains("run <building>"), "{why}");
    // The text still reads Run Simulations as the command.
    assert_eq!(
        crate::program_text::parse_op("run simulations").unwrap(),
        Op::Command { command: "run_simulations".into(), target: None, count: 1 }
    );
    assert_eq!(
        crate::program_text::parse_op("3x run simulations").unwrap(),
        Op::Command { command: "run_simulations".into(), target: None, count: 3 }
    );
}

/// `=` and `%` read as written; `%` only on the three counts.
#[test]
fn equals_and_remainders_read_and_check() {
    let r = rules();
    let mut g = booted(&r);
    let parse = |s: &str| crate::program_text::parse_op(s);
    let Op::If { when } = parse("if run number % 3 = 0 and timeline=1").unwrap() else { panic!() };
    assert_eq!(when.first.modulo, Some(3));
    assert_eq!(when.first.cmp, Cmp::Eq);
    assert!(parse("if credits % 3 = 0").is_err(), "% only on the counts");
    assert!(parse("if run day % = 0").is_err());
    g.career.run_number = 7;
    assert!(!programs::clause_holds(&r, &g, &when.first));
    g.career.run_number = 9;
    assert!(programs::holds(&r, &g, &when));
    let e = Entry::new(Op::If {
        when: Condition {
            first: Clause { modulo: Some(0), ..Clause::new(Reading::RunDay, Cmp::Eq, f("0")) },
            rest: None,
        },
    });
    assert!(r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![e] }).is_err(), "% 0");
}

/// `load talents` (360; 293's `load cortex` still reads) reads first, unless the line reads
/// whole as `load <name> into <tab>` (a saved program named "cortex ..."); a bare `load
/// talents` says what it wants. A typed `-` matches a part name's minus sign.
#[test]
fn load_talents_and_pick_read_as_a_player_types_them() {
    let parse = crate::program_text::parse_op;
    let cortex = |name: &str| Op::Act { verb: Verb::LoadTalents, target: Some(name.into()), tab: None, amount: None };
    assert_eq!(parse("load talents \"Late Game\"").unwrap(), cortex("Late Game"));
    assert_eq!(parse("load cortex Late Game").unwrap(), cortex("Late Game"));
    assert_eq!(parse("load cortex Into the Night").unwrap(), cortex("Into the Night"));
    assert_eq!(parse("load cortex A into the B side").unwrap(), cortex("A into the B side"));
    assert_eq!(
        parse("load cortex notes into program B").unwrap(),
        Op::Act { verb: Verb::LoadProgram, target: Some("cortex notes".into()), tab: Some(1), amount: None },
    );
    assert_eq!(parse("load talents").unwrap_err(), "load talents \"<setup>\"");
    let r = rules();
    let g = booted(&r);
    let parsed = crate::program_text::parse(&r, &g, "pick Fund -10%\n");
    assert_eq!(parsed.entries, vec![act(Verb::Pick, Some("meditation_fund_discount"), None, None)]);
}

/// (360) `load talents "<name>"` loads the Talents library's setup of that name, as its Load
/// button does; refused before the Cortex opens or with no such setup. Bootstrap not needed.
#[test]
fn load_talents_loads_the_named_setup_and_is_refused_without_one() {
    let r = rules();
    let mut g = super::logic_open(&r);
    let setup = CortexSetup { order: vec!["serenity-cap".into()], ..CortexSetup::default() };
    g.career.talents = vec![crate::state::TalentSetup { name: "Main".into(), setup }];
    let run = |g: &mut GameState, name: &str| {
        let lines = vec![act(Verb::LoadTalents, Some(name), None, None)];
        r.apply(g, &Action::SetProgram { program: 0, entries: lines }).unwrap();
        g.run.programs[0].processors = 1;
        r.advance(g, 1);
        super::outcomes(g)[0]
    };
    assert_eq!(run(&mut g.clone(), "Main"), Some(O::Failed), "the Cortex isn't open yet");
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    assert_eq!(run(&mut g.clone(), "Other"), Some(O::Failed), "no such setup");
    let mut h = g.clone();
    assert_eq!(run(&mut h, "Main"), Some(O::Ran));
    assert!(crate::modules::cortex::following(&h, 0), "the setup is the plan");
    assert_eq!(h.career.cortex.rank("serenity-cap"), 1, "taken with the free point");
}
