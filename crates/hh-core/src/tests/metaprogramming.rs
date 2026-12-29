//! The program language's three researches (452) and what Metaprogramming opens: the loads,
//! `retire`, `focus`, `pick`, `send science`, the run number and timeline readings, `%`, the
//! startup program; and what of it waits in Act 1 (563).

use super::support::{act, cheat, own_kept, research_cost, retire, LANGUAGE};
use super::{f, reach_arrival, revealed, rules};
use crate::action::{Action, Cheat};
use crate::modules::{cortex, earth_tech, programs, research, timeline};
use crate::state::{
    Amount, Clause, Cmp, Condition, CortexSetup, Entry, GameState, LineOutcome as O, Loadout, Op, Reading, VarLife,
    Verb,
};
use crate::Rules;

/// An Act 2 game that owns the whole program language.
fn booted(r: &Rules) -> GameState {
    let mut g = revealed(r, 7);
    own_kept(r, &mut g, LANGUAGE);
    g
}

/// (563) Metaprogramming owned in Act 1: a line or reading that needs an Act 2 system stays locked
/// for its own reason and is offered nowhere, none ends Act 1's run, and the rest run. The same
/// lines open with Act 2.
#[test]
fn metaprogramming_in_act_1_opens_no_act_2_system() {
    let r = rules();
    let mut g = r.new_game(7);
    own_kept(&r, &mut g, LANGUAGE);
    g.run.enabled_panels.insert("retirement".into());
    let act_2 = [
        "retire",
        "focus industry",
        "pick fuel cell array",
        "send science 50%",
        "if timeline % 2 = 1:\n  idle",
        "var TIMES = 1\nTIMES = timeline",
    ];
    let last_line = |g: &GameState, text: &str| {
        let p = crate::program_text::parse(&r, g, text);
        assert!(p.lines.iter().all(|l| l.status != "red"), "{text}: {:?}", p.lines);
        p.entries.into_iter().find(|e| !matches!(e.op, Op::Var { .. })).unwrap()
    };
    for text in act_2 {
        let e = last_line(&g, text);
        assert_eq!(programs::locked(&r, &g, &e).as_deref(), Some(programs::ACT_2_LOCKED), "{text}");
        super::support::put_ok(&r, &mut g, vec![e, Entry::command("idle", 1)]);
        r.advance(&mut g, 2);
        assert_eq!((g.career.run_number, super::outcomes(&g)[0]), (1, None), "{text}: passed over");
    }
    let var = |g: &GameState| crate::program_text::parse(&r, g, "timeline var LAPS = 1").entries.remove(0);
    assert_eq!(programs::locked(&r, &g, &var(&g)).as_deref(), Some(programs::ACT_2_LOCKED));
    let talents = last_line(&g, "load talents \"Late\"");
    assert_eq!(programs::locked(&r, &g, &talents).as_deref(), Some("requires the Cortex"));
    // Neither editor offers them, nor names a timeline.
    let v = r.view(&g);
    let gone = [Verb::Retire, Verb::Focus, Verb::Pick, Verb::SendScience, Verb::LoadTalents];
    assert!(v.verbs.iter().all(|x| !gone.contains(&x.verb)));
    assert!(v.readings.iter().all(|x| !matches!(x.reading, Reading::RunNumber | Reading::Timeline)));
    assert_eq!(v.variable_lives, [VarLife::Run, VarLife::Forever]);
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let listed: Vec<String> = groups
        .iter()
        .flat_map(|x| x.all())
        .flat_map(|i| [i.label.clone(), i.text.clone()].into_iter().chain(i.choices.iter().map(|c| c.text.clone())))
        .collect();
    for word in ["retire", "timeline", "run number", "focus ", "pick ", "send science", "talents"] {
        assert!(!listed.iter().any(|x| x.contains(word)), "{word}: {listed:?}");
    }
    for word in ["load \"", "load {", "assign processors", "set speed", "forever var", "var "] {
        assert!(listed.iter().any(|x| x.starts_with(word)), "{word}: {listed:?}");
    }
    // The rest run: a load, processors, the speed, variables, `%`.
    g.career.library.push(Loadout::new("Late", vec![Entry::command("idle", 1)]));
    let text = "var STEP = 1\nSTEP = STEP + 1\nload \"Late\" into B\nassign processors A 1\nset speed 10x\n\
                if run day % 1 = 0:\n  idle";
    let entries = crate::program_text::parse(&r, &g, text).entries;
    super::support::put_ok(&r, &mut g, entries);
    assert!(r.view(&g).programs[0].locked.iter().all(Option::is_none), "{:?}", r.view(&g).programs[0].locked);
    r.advance(&mut g, 5);
    assert_eq!(programs::variables::value(&g, "STEP"), f("2"));
    assert!(!g.run.programs[1].entries.is_empty(), "loaded");
    // Act 2 opens them, and lists them.
    let mut later = booted(&r);
    r.advance(&mut later, 1);
    for text in act_2.into_iter().filter(|t| !t.starts_with("focus")) {
        let e = last_line(&later, text);
        assert_eq!(programs::locked(&r, &later, &e), None, "{text}");
    }
    assert_eq!(programs::locked(&r, &later, &var(&later)), None);
    assert_eq!(r.view(&later).variable_lives, VarLife::ALL);
}

/// (476) A debug checkpoint's override owns one kept research at a time, in order, for good;
/// a startup program loads by the Library's Load with Metaprogramming still to buy, its
/// line passed over.
#[test]
fn a_kept_research_is_owned_for_good_and_metaprogramming_is_left_to_buy() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let kept = |id: &str| Action::Cheat { cheat: Cheat::KeptResearch { research: id.into() } };
    g.career.flags.remove("programming");
    assert!(r.apply(&mut g, &kept("conditional_logic")).is_err(), "Programming first");
    assert!(r.apply(&mut g, &kept("basic_blueprints")).is_err(), "not kept for good");
    r.apply(&mut g, &kept("programming")).unwrap();
    r.apply(&mut g, &kept("conditional_logic")).unwrap();
    let v = r.view(&g);
    assert!(v.if_open && !v.meta_open && g.cheated && !g.accelerated);
    let row = |id: &str| v.research.iter().find(|x| x.id == id).map(|x| (x.visible, x.done));
    assert_eq!(row("metaprogramming"), Some((true, false)), "on sale");
    let lines = vec![act(Verb::Retire, None, None, None), Entry::command("idle", 1)];
    g.career.library.push(Loadout::new("start", lines.clone()));
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.run.programs[0].entries, lines);
    let run = g.career.run_number;
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, run, "`retire` waits for Metaprogramming");
    reach_arrival(&r, &mut g);
    assert!(r.view(&g).if_open, "kept through a fall");
}

/// The startup program loads into the first tab (no unsaved edits in it) at every run's start: after a retirement
/// and after a fall alike; before Metaprogramming none can be marked.
#[test]
fn the_startup_program_loads_after_a_retirement_and_after_a_fall() {
    let r = rules();
    let mut plain = revealed(&r, 7);
    let lines = vec![Entry::command("idle", 2), Entry::command("cloud_compute", 1)];
    r.apply(&mut plain, &Action::SetProgram { program: 0, entries: lines.clone() }).unwrap();
    r.apply(&mut plain, &Action::SaveLoadout { program: 0, slot: None, name: "Opening".into() }).unwrap();
    assert!(r.apply(&mut plain, &Action::SetStartup { loadout: Some(0) }).is_err(), "Metaprogramming first");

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
fn a_program_of_its_verbs_does_each_job_once_then_is_done_while_it_loops() {
    let r = rules();
    let mut g = booted(&r);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    let setup = CortexSetup {
        ranks: [("serenity-cap".to_string(), 1)].into(),
        order: vec!["serenity-cap".into()],
        ..CortexSetup::default()
    };
    let saved = vec![Entry::command("idle", 1)];
    g.career.library.push(Loadout::new("Late", saved.clone()));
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
    assert!(text.starts_with("if timeline % 2 = 1:\n"), "{text}");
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

/// (452) Fringe row 4 gives Theorize's Insight as soon as it is reached, with no project.
#[test]
fn fringe_row_4_gives_theorize_insight_as_soon_as_it_is_reached() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let row = |g: &GameState| {
        let et = r.view(g).earth_tech.unwrap();
        let t = et.tracks.iter().find(|t| t.id == "fringe").unwrap();
        let u = t.upgrades.iter().find(|u| u.row == 4).unwrap();
        (u.name.to_string(), u.reached)
    };
    assert_eq!(row(&g), ("Theorize gives Insight".to_string(), false));
    let theorize = crate::content::content().command("theorize").unwrap();
    let insight = |g: &GameState| programs::flows(&r, g, theorize).1.get("insight").copied();
    assert_eq!(insight(&g), None);
    cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: "theorize_insight".into() });
    assert_eq!(row(&g), ("Theorize gives Insight".to_string(), true));
    assert_eq!(insight(&g), Some(f("0.1")));
    // 361 (Matt, #13556): Theorize makes science now, and still the row's Insight beside it.
    assert_eq!(programs::flows(&r, &g, theorize).1.get("science").copied(), Some(f("0.5")));
    g.run.research.insert("thought_experiments".into());
    g.run.resources.insert("energy".into(), f("10"));
    g.run.resources.insert("science".into(), crate::fx::Fx::ZERO);
    let had = g.amount("insight");
    programs::execute(&r, &mut g, theorize, "program:0", "program:0:0", Default::default());
    assert_eq!((g.amount("science"), g.amount("insight") - had), (f("0.5"), f("0.1")));
}

/// 452's done-when path: `if` right after buying Conditional Logic in Act 1; `load` and
/// `retire` locked until Metaprogramming, on sale then (563); bought in Act 2 the same lines run and a
/// program marked as the startup program loads at the next run; both last through a
/// retirement and a fall.
#[test]
fn the_language_opens_through_its_researches() {
    let r = rules();
    let mut g = r.new_game(7);
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    let buy = |g: &mut GameState, id: &str| r.apply(g, &Action::Research { research: id.into() });
    let shown = |g: &GameState, id: &str| r.view(g).research.iter().any(|x| x.id == id && x.visible);
    let cond = Condition { first: Clause::new(Reading::RunDay, Cmp::Ge, f("0")), rest: None };
    let lines = vec![
        Entry::new(Op::If { when: cond }),
        act(Verb::LoadProgram, Some("Late"), Some(1), None).indent(),
        act(Verb::Retire, None, None, None),
    ];
    let locked = |g: &GameState| r.view(g).programs[0].locked.clone();
    let (if_first, meta) = (Some(programs::IF_LOCKED.to_string()), Some(programs::META_LOCKED.to_string()));
    let holds = |g: &mut GameState, id: &str| g.run.resources.insert("science".into(), research_cost(id));
    holds(&mut g, "conditional_logic");
    assert!(!shown(&g, "conditional_logic") && buy(&mut g, "conditional_logic").is_err(), "Programming first");
    g.career.flags.insert("programming".into());
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines.clone() }).unwrap();
    assert_eq!(locked(&g), [if_first, meta.clone(), meta.clone()]);
    assert!(shown(&g, "conditional_logic"));
    buy(&mut g, "conditional_logic").unwrap();
    assert_eq!(g.amount("science"), f("0"), "its price");
    assert_eq!(locked(&g), [None, meta.clone(), meta]);
    assert!(!shown(&g, "conditional_logic"), "bought for good");
    // 458: the view keeps the research kept for good apart, each with its card (535).
    let kept: Vec<_> = r.view(&g).kept_research.iter().map(|x| (x.id, x.done)).collect();
    assert_eq!(kept, [("programming", true), ("conditional_logic", true)]);
    assert!(r.view(&r.new_game(7)).kept_research.is_empty());
    // The locked line is passed free: the program goes on, nothing loaded.
    let saved = vec![Entry::command("idle", 1)];
    g.career.library.push(Loadout::new("Late", saved.clone()));
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 2);
    assert!(g.run.programs[1].entries.is_empty() && g.career.run_number == 1);
    assert!(shown(&g, "metaprogramming"), "in Act 1 too (563)");
    // Act 2 without Conditional Logic: neither on sale nor noted as seen (the pickers' gray rows).
    let mut without = super::revealed(&r, 7);
    without.career.flags.insert("programming".into());
    r.advance(&mut without, 1);
    assert!(!shown(&without, "metaprogramming") && !without.career.unlocked.research.contains("metaprogramming"));

    // Act 2, a run later: Conditional Logic still opens it.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    retire(&r, &mut g);
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    assert!(shown(&g, "metaprogramming"), "from Act 2's start");
    holds(&mut g, "metaprogramming");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines[..2].to_vec() }).unwrap();
    buy(&mut g, "metaprogramming").unwrap();
    assert_eq!(locked(&g), [None, None]);
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 2);
    assert_eq!(g.run.programs[1].entries, saved, "the same line loads");
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    // 549: it never loads over unsaved edits.
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Main".into() }).unwrap();
    retire(&r, &mut g);
    assert_eq!(g.run.programs[0].entries, saved, "the startup program");
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert!(programs::if_unlocked(&g) && programs::meta_open(&g), "kept through a fall");
    assert_eq!(g.run.programs[0].entries, saved);
    // The `retire` line runs too.
    let run = g.career.run_number;
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines[2..].to_vec() }).unwrap();
    assert_eq!(locked(&g), [None]);
    g.run.programs[0].processors = 1;
    r.advance(&mut g, 1);
    assert_ne!((g.career.run_number, g.run.day), (run, 1), "retired");
}

/// (458) A `research` line whose item is bought for good is done, in this run and every later one:
/// never locked or failed, and no `until done` waits on it.
#[test]
fn a_research_line_is_done_once_its_item_is_kept_for_good() {
    let r = rules();
    let mut g = booted(&r);
    let text = "research conditional logic\nresearch metaprogramming\nuntil done:\n  if credits < 0\n    research conditional logic\n  idle\nidle";
    let entries = crate::program_text::parse(&r, &g, text).entries;
    super::support::put_ok(&r, &mut g, entries);
    assert!(!g.run.research.contains("conditional_logic"), "bought in an earlier run");
    assert!(r.view(&g).programs[0].locked.iter().all(Option::is_none));
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[0], Some(O::Done));
    let light = format!("{:?}", r.view(&g).programs[0].status.as_ref().unwrap().light);
    assert_eq!(light, "Green");
    let research = r.view(&g).verbs.into_iter().find(|v| v.verb == Verb::Research).unwrap();
    assert!(research.targets.unwrap().iter().all(|c| c.value != "conditional_logic" || !c.unavailable));
    r.advance(&mut g, 5);
    assert!(super::support::at(&g) == 6 || super::support::at(&g) == 0, "the block ended: {}", super::support::at(&g));
}

/// (458) A line made another instruction in place keeps none of the old one's day: no outcome, no
/// shortfall, no repeat days. A count changed keeps them.
#[test]
fn a_line_made_another_instruction_keeps_nothing_of_the_old_one() {
    let r = rules();
    let mut g = booted(&r);
    let parse = |g: &GameState, t: &str| crate::program_text::parse(&r, g, t).entries;
    let entries = parse(&g, "3x idle\nidle");
    super::support::put_ok(&r, &mut g, entries);
    r.advance(&mut g, 3);
    let edit = |g: &mut GameState, t: &str| {
        let entries = parse(g, t);
        r.apply(g, &Action::EditProgram { program: 0, entries, from: vec![Some(0), Some(1)] }).unwrap();
        (super::outcomes(g)[0].is_some(), g.run.programs[0].repeats.contains_key(&0))
    };
    assert_eq!(edit(&mut g, "4x idle\nidle"), (true, true), "a count changed");
    assert_eq!(edit(&mut g, "4x sell cloud compute\nidle"), (false, false), "another command");
}

/// (452) No text a player can be shown names an unlock that is gone.
#[test]
fn no_content_text_names_bootstrap_or_process_telemetry() {
    let dir = "../../content";
    let mut read = 0;
    for file in std::fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|x| x == "json" || x == "md") {
            let text = std::fs::read_to_string(&path).unwrap().to_lowercase().replace('_', " ");
            for gone in ["bootstrap", "process telemetry"] {
                assert!(!text.contains(gone), "{} names {gone}", path.display());
            }
            read += 1;
        }
    }
    assert!(read > 10);
}

/// The text still reads Run Simulations as the command, not a `run` line.
#[test]
fn run_simulations_reads_as_the_command() {
    assert_eq!(crate::program_text::parse_op("run simulations").unwrap(), Op::command("run_simulations", None, 1));
    assert_eq!(crate::program_text::parse_op("3x run simulations").unwrap(), Op::command("run_simulations", None, 3));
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

/// `load talents "<setup>"` (360): the name in quotes, as written; without them the line says so.
/// A typed `-` matches a part name's minus sign.
#[test]
fn load_talents_and_pick_read_as_a_player_types_them() {
    let parse = crate::program_text::parse_op;
    let talents = |name: &str| Op::act(Verb::LoadTalents, Some(name), None, None);
    assert_eq!(parse("load talents \"Late Game\"").unwrap(), talents("Late Game"));
    assert_eq!(parse("load talents \"A into B\"").unwrap(), talents("A into B"));
    for bad in ["load talents", "load talents \"\"", "load talents Late Game", "load talents A into B"] {
        assert!(parse(bad).unwrap_err().contains("in quotes"), "{bad}");
    }
    assert!(parse("load cortex \"Late Game\"").is_err());
    let r = rules();
    let g = booted(&r);
    let parsed = crate::program_text::parse(&r, &g, "pick Building energy -20%\n");
    assert_eq!(parsed.entries, vec![act(Verb::Pick, Some("building_energy_cut"), None, None)]);
}

/// (360) `load talents "<name>"` loads the Talents library's setup of that name, as its Load
/// button does; locked before the Cortex opens (532), refused with no such setup.
#[test]
fn load_talents_loads_the_named_setup_and_fails_without_one() {
    let r = rules();
    let mut g = super::all_lines_open(&r);
    let setup = CortexSetup { order: vec!["serenity-cap".into()], ..CortexSetup::default() };
    g.career.talents = vec![crate::state::TalentSetup { name: "Main".into(), setup }];
    let run = |g: &mut GameState, name: &str| {
        let lines = vec![act(Verb::LoadTalents, Some(name), None, None)];
        r.apply(g, &Action::SetProgram { program: 0, entries: lines }).unwrap();
        g.run.programs[0].processors = 1;
        r.advance(g, 1);
        super::outcomes(g)[0]
    };
    assert_eq!(run(&mut g.clone(), "Main"), None, "locked until the Cortex opens");
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    assert_eq!(run(&mut g.clone(), "Other"), Some(O::Failed), "no such setup");
    let mut h = g.clone();
    assert_eq!(run(&mut h, "Main"), Some(O::Ran));
    assert!(crate::modules::cortex::following(&h, 0), "the setup is the plan");
    assert_eq!(h.career.cortex.rank("serenity-cap"), 1, "taken with the free point");
}

/// (420) `focus <track>[, <track>...]`: ticks exactly the named tracks and unticks the rest;
/// done when the ticked set matches; refused, nothing changed, with a named track locked or
/// no timeline. Commas are written, `+` reads as one, the tracks in their own order.
#[test]
fn focus_ticks_exactly_the_tracks_it_names() {
    use crate::program_text::{op_text, parse_op};
    let r = rules();
    let mut g = booted(&r);
    let c = crate::content::content();
    let open: Vec<&str> =
        c.earth_tech_tracks.iter().filter(|t| earth_tech::track_open(&r, &g, t)).map(|t| t.id.as_str()).collect();
    assert!(["industry", "space", "society"].iter().all(|t| open.contains(t)), "{open:?}");
    let set = |ids: &[&str]| ids.iter().map(|x| x.to_string()).collect::<std::collections::BTreeSet<_>>();
    // The text: commas written, `+` and any order read, each track once, one track as before.
    let two = act(Verb::Focus, Some("industry,society"), None, None).op;
    assert_eq!(op_text(&two), "focus industry, society");
    for text in [
        "focus industry, society",
        "focus society + industry",
        "focus Society,industry , society",
        "FOCUS industry+society",
    ] {
        assert_eq!(parse_op(text), Ok(two.clone()), "{text}");
    }
    assert_eq!(parse_op("focus aerospace"), Ok(act(Verb::Focus, Some("space"), None, None).op));
    assert_eq!(
        op_text(&act(Verb::Focus, Some("industry,space,society"), None, None).op),
        "focus industry, aerospace, society"
    );
    for text in ["focus", "focus industry,", "focus , society", "focus industry society", "focus industry, nowhere"] {
        assert!(parse_op(text).is_err(), "{text}");
    }
    // The rule.
    g.saga.earth_tech.ticked = set(&["space"]);
    assert_eq!(earth_tech::focus(&r, &mut g, "industry,society"), Ok(true));
    assert_eq!(g.saga.earth_tech.ticked, set(&["industry", "society"]), "exactly the named tracks");
    assert_eq!(earth_tech::focus(&r, &mut g, "industry,society"), Ok(false), "done");
    assert_eq!(earth_tech::focus(&r, &mut g, "society"), Ok(true));
    assert_eq!(g.saga.earth_tech.ticked, set(&["society"]), "one track as before");
    // A locked track among them: refused whole.
    if let Some(shut) = c.earth_tech_tracks.iter().find(|t| !earth_tech::track_open(&r, &g, t)) {
        let named = earth_tech::focus_target(["industry", shut.id.as_str()]).unwrap();
        assert!(earth_tech::focus(&r, &mut g, &named).is_err(), "{named}");
        assert_eq!(g.saga.earth_tech.ticked, set(&["society"]), "nothing changed");
    }
    // As a program line: ran, then done; a list the engine can't hold is refused.
    let run = |g: &mut GameState, target: &str| {
        let lines = vec![act(Verb::Focus, Some(target), None, None)];
        r.apply(g, &Action::SetProgram { program: 0, entries: lines }).map(|_| {
            g.run.programs[0].processors = 1;
            r.advance(g, 1);
            super::outcomes(g)[0]
        })
    };
    assert_eq!(run(&mut g, "industry,space"), Ok(Some(O::Ran)));
    assert_eq!(g.saga.earth_tech.ticked, set(&["industry", "space"]));
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[0], Some(O::Done));
    for bad in ["industry,industry", "industry,nope", "industry,", ""] {
        assert!(run(&mut g.clone(), bad).is_err(), "{bad:?}");
    }
    // Read from JSON (a client's action, a save), the tracks go in their own order, each once.
    let read: Entry =
        serde_json::from_str(r#"{"op": "act", "verb": "focus", "target": "society,industry,society"}"#).unwrap();
    assert_eq!(read, act(Verb::Focus, Some("industry,society"), None, None));
    // No timeline: it fails.
    let mut none = g.clone();
    none.saga.timeline = None;
    assert!(earth_tech::focus(&r, &mut none, "industry,society").is_err());
    // The editor's verb takes several; a line naming two known tracks is kept in the list.
    let v = r.view(&g);
    assert!(v.verbs.iter().all(|x| x.multi == matches!(x.verb, Verb::Focus | Verb::Prioritize)));
    assert!(v.verbs.iter().all(|x| x.ordered == (x.verb == Verb::Prioritize)));
}

/// (420) All instructions: a shape whose choices' cards differ shows the verb's own card
/// (`help:<id>`, a `programs.<id>_help` row of panels.json), never one choice's; each choice
/// keeps its own.
#[test]
fn a_shape_shows_its_verbs_card_and_each_choice_its_own() {
    let r = rules();
    let mut g = booted(&r);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: "fringe_first".into() });
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let items: Vec<_> = groups.iter().flat_map(|g| g.all()).collect();
    let card = |label: &str| {
        let i = items.iter().find(|i| i.label == label).unwrap_or_else(|| panic!("no entry {label}"));
        (i.card.clone().unwrap_or_default(), i.choices.iter().filter_map(|c| c.card.clone()).collect::<Vec<_>>())
    };
    let (focus, tracks) = card("focus <track>");
    assert_eq!(focus, "help:focus");
    assert!(tracks.contains(&"track:industry".to_string()), "{tracks:?}");
    let (pick, parts) = card("pick <part>");
    assert_eq!(pick, "help:pick");
    assert!(parts.iter().all(|c| c.starts_with("part:")) && !parts.is_empty());
    for (label, help, own) in [
        ("build <building> [up to N]", "help:build", "building:"),
        ("run <building> <N | all>", "help:run", "building:"),
        ("research <research>", "help:research", "research:"),
        ("buy <resource>", "help:buy", "command:"),
    ] {
        let (shape, choices) = card(label);
        assert_eq!(shape, help, "{label}");
        assert!(choices.iter().all(|c| c.starts_with(own)) && !choices.is_empty(), "{label}: {choices:?}");
    }
    // 424: the entries that name no card-bearing thing have their verb's card too, and a
    // choice with no card of its own (`set speed pause`, `if credits > 0`) shows it.
    for (label, help) in [
        ("buy land [up to N]", "help:buy_land"),
        ("set pads <good> [up to N]", "help:set_pads"),
        ("prioritize <good>", "help:prioritize"),
        ("pay atlas [N%]", "help:pay_atlas"),
        ("load \"<program>\" into <tab>", "help:load_program"),
        ("assign processors <tab> <N | all>", "help:assign_processors"),
        ("set speed <speed | pause>", "help:set_speed"),
        ("if <reading> <comparison> N:", "help:if"),
        ("while <reading> <comparison> N:", "help:while"),
    ] {
        // An entry the game hasn't opened here is not listed.
        let Some(i) = items.iter().find(|i| i.label == label) else {
            let shut = matches!(label, "pay atlas [N%]" | "set pads <good> [up to N]" | "prioritize <good>");
            assert!(shut, "no entry {label}");
            continue;
        };
        assert_eq!(i.card.as_deref(), Some(help), "{label}");
        assert!(i.choices.iter().all(|c| c.card.as_deref() == Some(help)), "{label}: {:?}", i.choices);
    }
    // Every `help:` card has its text.
    let texts = crate::content::panel_texts();
    for i in &items {
        if let Some(id) = i.card.as_deref().and_then(|c| c.strip_prefix("help:")) {
            let row = format!("programs.{id}_help");
            assert!(texts.iter().any(|p| p.id == row), "panels.json has no {row} ({})", i.label);
        }
    }
}
