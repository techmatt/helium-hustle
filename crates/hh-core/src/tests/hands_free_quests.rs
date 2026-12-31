//! 564: Act 2's quests that teach programs, hands-free play and dreaming (Parallel
//! Processing, Letting Go, The Base Runs Itself, the side quest 2.i Electric Sheep),
//! and the skip past them; 630: Act 1's Double Duty, which asks for two programs.

use super::support::{assign, buy, cheat, done, execute, lines, own, retire};
use super::{act_2_lines_open, complete_chain_before, f, fall, later, open_meta, revealed, rules, set};
use crate::action::{Action, Cheat};
use crate::content::content;
use crate::modules::events::{
    active_quest, complete_for_sim, falls, force_complete, holds, progress, run_standing, RunStanding,
};
use crate::modules::{boredom, career, projects};
use crate::state::{Entry, HandAct, HandStep, Loadout};
use crate::{Fx, GameState, Rules};

const DOUBLE_DUTY: &str = "qdouble_duty";
const PARALLEL: &str = "qparallel_processing";
const LETTING_GO: &str = "qletting_go";
const BASE_RUNS: &str = "qbase_runs_itself";
const FEED: &str = "qfeed_the_yards";
const SHEEP: &str = "qelectric_sheep";

fn active(g: &GameState) -> &'static str {
    active_quest(g).map_or("", |q| q.id.as_str())
}

fn idles(n: u32) -> Vec<Entry> {
    vec![Entry::command("idle", n)]
}

/// Sets `program`'s lines and its processors.
fn run_tab(r: &Rules, g: &mut GameState, program: u32, entries: Vec<Entry>, processors: u32) {
    r.apply(g, &Action::SetProgram { program, entries }).unwrap();
    assign(r, g, program, processors);
}

/// Data centers for five programs and more, with the energy to run them.
fn processors(g: &mut GameState) {
    own(g, "data_center", 8);
    own(g, "solar_panel", 100);
    set(g, "energy", "100");
}

/// `id` the main quest, Metaprogramming owned, and `opening` the startup program.
fn at(r: &Rules, id: &str, opening: Vec<Entry>) -> GameState {
    let mut g = act_2_lines_open(r);
    open_meta(&mut g);
    complete_chain_before(&mut g, id);
    g.career.library.push(Loadout::new("Opening", opening));
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    g
}

/// The run began on the startup program and nothing was done by hand since its first day.
fn hands_free_from_startup(g: &GameState) -> bool {
    g.run.startup_loaded && g.run.hand.is_none()
}

/// [`at`] a run later, so the run began on the startup program, a day played.
fn started(r: &Rules, id: &str) -> GameState {
    let mut g = at(r, id, idles(1));
    retire(r, &mut g);
    r.advance(&mut g, 1);
    assert_eq!((active(&g), hands_free_from_startup(&g)), (id, true));
    g
}

/// The main quest's standing and its parts done, as the view tells them.
fn shown(r: &Rules, g: &GameState) -> (&'static str, Vec<bool>) {
    let q = r.view(g).quest.unwrap();
    (q.run.unwrap().standing, q.sub_objectives.iter().map(|s| s.done).collect())
}

/// Past both of Letting Go's numbers.
fn pass_letting_go(g: &mut GameState) {
    g.run.stats.credits_earned = f("5000");
    own(g, "solar_panel", 12);
}

/// A new game with Double Duty the main quest, one Data Center, power enough.
fn at_double_duty(r: &Rules) -> GameState {
    let mut g = r.new_game(1);
    complete_chain_before(&mut g, DOUBLE_DUTY);
    own(&mut g, "solar_panel", 20);
    set(&mut g, "energy", "100");
    g
}

/// 630: two Data Centers and a line in two programs, both on one day. Programming isn't owned.
#[test]
fn double_duty_wants_two_data_centers_and_two_programs_on_one_day() {
    let r = rules();
    let mut g = at_double_duty(&r);
    let bar = |g: &GameState| r.view(g).quest.unwrap().progress.map(|p| (p.now, p.target)).unwrap();
    run_tab(&r, &mut g, 0, idles(1), 1);
    own(&mut g, "data_center", 2);
    r.advance(&mut g, 2);
    assert!(!done(&g, DOUBLE_DUTY), "a second Data Center alone");
    assert_eq!(bar(&g), (f("1"), f("2")));
    // One program a day: A's day, then B's, never both.
    run_tab(&r, &mut g, 0, idles(1), 0);
    run_tab(&r, &mut g, 1, idles(1), 1);
    r.advance(&mut g, 1);
    assert!(!done(&g, DOUBLE_DUTY), "A ran yesterday, B today");
    run_tab(&r, &mut g, 0, idles(1), 1);
    r.advance(&mut g, 1);
    assert!(done(&g, DOUBLE_DUTY), "both on one day");
    assert_eq!(active(&g), "qtrade", "Supply Line opens next");
}

/// 633 (Matt): Act 1's story text must reach every player. Supply Line's credits already earned as Double
/// Duty completes, it opens and finishes in the same day's check, and tells its story and its payoff.
#[test]
fn supply_line_done_the_day_its_turn_comes_keeps_its_story() {
    let r = rules();
    let mut g = at_double_duty(&r);
    g.run.stats.trade_credits = f("5000");
    own(&mut g, "data_center", 2);
    r.advance(&mut g, 1);
    assert_eq!(active(&g), DOUBLE_DUTY, "Supply Line waits its turn");
    for p in 0..2 {
        run_tab(&r, &mut g, p, idles(1), 1);
    }
    r.advance(&mut g, 1);
    assert_eq!(active(&g), "qa_voice", "both done in one day");
    let story = r.view(&g).story.into_inner();
    let supply = story.iter().find(|q| q.id == "qtrade").unwrap();
    assert!(!supply.skipped && !supply.story.is_empty() && !supply.payoff.is_empty());
}

/// 630: two programs on processors that aren't a second Data Center's don't do it, and the bar
/// stays short of full; a Cryo Data Center is one.
#[test]
fn double_duty_counts_data_centers_cryo_ones_too() {
    let r = rules();
    let mut g = at_double_duty(&r);
    own(&mut g, "data_center", 2);
    for p in 0..2 {
        run_tab(&r, &mut g, p, idles(1), 1);
    }
    let mut cryo = g.clone();
    // First the new one, so the assigned processors never exceed what is granted.
    own(&mut cryo, "superconductive_data_center", 1);
    own(&mut cryo, "data_center", 1);
    set(&mut cryo, "ice", "10");
    r.advance(&mut cryo, 1);
    assert!(done(&cryo, DOUBLE_DUTY), "one of each");
    let q = content().event(DOUBLE_DUTY).unwrap();
    let mut one = g.clone();
    r.advance(&mut one, 1);
    assert!(done(&one, DOUBLE_DUTY));
    // The same day, had the second one been sold after its program ran.
    own(&mut one, "data_center", 1);
    assert!(!holds(&r, &one, DOUBLE_DUTY, &q.condition));
    assert_eq!(progress(&r, &one, &q.condition), Some((f("1"), f("2"))));
}

/// 630: programs already running as Full Load completes finish Double Duty the same day.
#[test]
fn double_duty_counts_programs_already_running() {
    let r = rules();
    let mut g = at_double_duty(&r);
    g.career.completed_quests.remove("qfull_load");
    own(&mut g, "data_center", 2);
    for p in 0..2 {
        run_tab(&r, &mut g, p, idles(1), 1);
    }
    r.advance(&mut g, 1);
    assert_eq!(active(&g), "qfull_load");
    g.run.stats.best_cargo.insert("he3".into(), f("1000000"));
    r.advance(&mut g, 1);
    assert_eq!(active(&g), "qtrade");
}

#[test]
fn parallel_processing_wants_a_line_that_takes_a_day_in_each_of_five_programs() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, PARALLEL);
    processors(&mut g);
    for p in 0..5 {
        run_tab(&r, &mut g, p, idles(1), u32::from(p < 4));
    }
    r.advance(&mut g, 1);
    assert!(!done(&g, PARALLEL), "Program E has no processor");
    let p = r.view(&g).quest.unwrap().progress.unwrap();
    assert_eq!((p.now, p.target), (f("4"), f("5")));
    let note = lines(&r, &g, "# later");
    run_tab(&r, &mut g, 4, note, 1);
    r.advance(&mut g, 2);
    assert!(!done(&g, PARALLEL), "a note is free");
    run_tab(&r, &mut g, 4, idles(1), 1);
    r.advance(&mut g, 1);
    assert!(done(&g, PARALLEL), "five on one day");
    assert_eq!(active(&g), LETTING_GO);
}

/// Five programs already running as the quest opens complete it at once.
#[test]
fn parallel_processing_counts_programs_already_running() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qartificial_cognition");
    processors(&mut g);
    for p in 0..5 {
        run_tab(&r, &mut g, p, idles(1), 1);
    }
    r.advance(&mut g, 2);
    assert_eq!(active(&g), "qartificial_cognition");
    force_complete(&r, &mut g).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(active(&g), LETTING_GO);
}

/// Parts met in two different runs don't complete Letting Go; both in one do.
#[test]
fn letting_go_wants_both_parts_in_one_run() {
    let r = rules();
    let mut g = started(&r, LETTING_GO);
    assert_eq!(shown(&r, &g), ("counts", vec![false, false]));
    g.run.stats.credits_earned = f("1000");
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g), ("counts", vec![true, false]));
    retire(&r, &mut g);
    own(&mut g, "solar_panel", 12);
    r.advance(&mut g, 1);
    assert!(!done(&g, LETTING_GO), "the last run's credits are gone");
    assert_eq!(shown(&r, &g), ("counts", vec![false, true]));
    g.run.stats.credits_earned = f("1000");
    r.advance(&mut g, 1);
    assert!(done(&g, LETTING_GO));
    assert_eq!(active(&g), FEED);
}

/// 595 (Matt): the run Letting Go opens in never counts, whatever it has done, and says so before
/// any other reason.
#[test]
fn letting_go_never_counts_the_run_it_opens_in() {
    let r = rules();
    let mut g = started(&r, PARALLEL);
    pass_letting_go(&mut g);
    force_complete(&r, &mut g).unwrap();
    r.advance(&mut g, 3);
    assert_eq!(active(&g), LETTING_GO, "past both numbers");
    assert_eq!(shown(&r, &g), ("before_quest", vec![false, false]));
    // Nothing the player does or lacks changes the reason, and it names no step.
    let mut by_hand = g.clone();
    by_hand.run.hand = Some(HandStep { what: HandAct::Building, run: g.career.run_number, day: 2 });
    r.apply(&mut by_hand, &Action::SetProgram { program: 0, entries: idles(9) }).unwrap();
    assert_eq!(told(&r, &by_hand), ("before_quest", None), "by hand, Program A edited");
    r.apply(&mut by_hand, &Action::SetStartup { loadout: None }).unwrap();
    assert_eq!(told(&r, &by_hand), ("before_quest", None), "no startup program");
    let mut locked = revealed(&r, 3);
    complete_chain_before(&mut locked, LETTING_GO);
    assert_eq!(told(&r, &locked), ("before_quest", None), "no Metaprogramming");
    // A retirement by hand checks the goals once more: they still don't count.
    retire(&r, &mut g);
    assert_eq!((active(&g), shown(&r, &g).0), (LETTING_GO, "counts"));
}

/// 595: any later run counts, however the one before it ended; the quest finishes in it.
#[test]
fn a_run_begun_after_letting_go_opens_counts_however_the_last_one_ended() {
    let r = rules();
    let mut open = started(&r, PARALLEL);
    force_complete(&r, &mut open).unwrap();
    assert_eq!(told(&r, &open).0, "before_quest");
    type End = fn(&Rules, &mut GameState);
    let ends: [(&str, End); 4] = [
        ("by hand", |r, g| retire(r, g)),
        ("forced", |r, g| career::retire(r, g, true)),
        ("by program", |r, g| {
            g.run.enabled_panels.insert("retirement".into());
            let run = g.career.run_number;
            g.run.retire_asked = true;
            r.advance(g, 1);
            assert_eq!(g.career.run_number, run + 1);
        }),
        ("a fall", |r, g| fall(r, g)),
    ];
    for (how, end) in ends {
        let mut g = open.clone();
        end(&r, &mut g);
        assert_eq!((active(&g), told(&r, &g).0), (LETTING_GO, "counts"), "{how}");
        pass_letting_go(&mut g);
        r.advance(&mut g, 1);
        assert!(done(&g, LETTING_GO), "{how}");
    }
}

/// 595: a save from before the rule, the quest already open, says nothing of when its run began:
/// that run doesn't count, the next does.
#[test]
fn a_run_saved_before_the_rule_does_not_count() {
    let r = rules();
    for id in [LETTING_GO, BASE_RUNS] {
        let mut g = started(&r, id);
        let mut json = serde_json::to_value(&g).unwrap();
        assert_eq!(json["run"].as_object_mut().unwrap().remove("quest_at_start"), Some(id.into()));
        g = serde_json::from_value(json).unwrap();
        assert_eq!(told(&r, &g), ("before_quest", None), "{id}");
        retire(&r, &mut g);
        assert_eq!(told(&r, &g), ("counts", None), "{id}");
    }
}

/// Each reason a run can't count, and what lifts it.
#[test]
fn a_run_says_why_it_cannot_count() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, LETTING_GO);
    retire(&r, &mut g);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g).0, "locked", "no Metaprogramming");
    open_meta(&mut g);
    assert_eq!(shown(&r, &g).0, "no_startup");
    let needs = |g: &GameState| r.view(g).quest.unwrap().run.unwrap().needs;
    assert_eq!(needs(&g), None);
    let mut g = at(&r, LETTING_GO, idles(1));
    r.apply(&mut g, &Action::SetStartup { loadout: None }).unwrap();
    retire(&r, &mut g);
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    // Both goals met in a run that can't count complete nothing.
    pass_letting_go(&mut g);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g), ("not_loaded", vec![false, false]), "marked after the run began");
    // Program A's unsaved edits hold the startup program back.
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: idles(9) }).unwrap();
    assert_eq!(needs(&g), Some("save"));
    retire(&r, &mut g);
    assert_eq!(shown(&r, &g).0, "not_yet");
    // Loaded by hand before the first day, into A, it counts (Matt); a day later it doesn't.
    let load = |g: &mut GameState, program| r.apply(g, &Action::LoadLoadout { loadout: 0, program }).unwrap();
    let mut late = g.clone();
    load(&mut g, 1);
    assert_eq!(shown(&r, &g).0, "not_yet", "into Program B");
    load(&mut g, 0);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g).0, "counts");
    r.advance(&mut late, 1);
    assert_eq!((shown(&r, &late).0, needs(&late)), ("not_loaded", Some("save")));
    load(&mut late, 0);
    assert_eq!((shown(&r, &late).0, needs(&late)), ("not_loaded", None));
}

/// Before the first day, what Program A holds decides: marked after the load counts, another
/// program loaded over it doesn't.
#[test]
fn before_the_first_day_program_a_decides_what_the_run_begins_on() {
    let r = rules();
    let mut g = started(&r, LETTING_GO);
    g.career.library.push(Loadout::new("Other", idles(4)));
    retire(&r, &mut g);
    assert_eq!(shown(&r, &g).0, "counts");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 0 }).unwrap();
    assert_eq!(shown(&r, &g).0, "not_yet");
    r.apply(&mut g, &Action::SetStartup { loadout: Some(1) }).unwrap();
    assert_eq!(shown(&r, &g).0, "counts");
    r.apply(&mut g, &Action::SetStartup { loadout: None }).unwrap();
    assert_eq!(shown(&r, &g).0, "not_yet");
}

/// (570) A run that began on the startup program still counts when Program A is edited before the
/// first day and another program is then loaded into Program B.
#[test]
fn a_load_into_program_b_leaves_a_counting_run_alone() {
    let r = rules();
    let mut g = started(&r, LETTING_GO);
    g.career.library.push(Loadout::new("Other", idles(4)));
    retire(&r, &mut g);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: idles(9) }).unwrap();
    assert_eq!(shown(&r, &g).0, "counts");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    assert_eq!(shown(&r, &g).0, "counts");
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g).0, "counts");
}

/// (573) What the quest says of this run: its standing, and the step it names.
fn told(r: &Rules, g: &GameState) -> (&'static str, Option<&'static str>) {
    let run = r.view(g).quest.unwrap().run.unwrap();
    (run.standing, run.needs)
}

/// (573) `id`'s run on its first day, the startup program kept out by an edit of its lines.
fn held_back(r: &Rules, id: &str) -> GameState {
    let mut g = started(r, id);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: idles(9) }).unwrap();
    retire(r, &mut g);
    assert!(g.run.programs[0].startup_held);
    assert_eq!(told(r, &g), ("not_yet", Some("save_over")));
    g
}

/// (573) On the first day, any step that leaves Program A holding the saved startup program lets
/// the run count, for both quests; the same step a day later doesn't.
#[test]
fn any_first_day_step_that_leaves_the_startup_program_in_a_counts() {
    let r = rules();
    let set = |n| Action::SetProgram { program: 0, entries: idles(n) };
    let steps: [(&str, Vec<Action>); 5] = [
        ("saved over it", vec![Action::SaveLoadout { program: 0, slot: Some(0), name: "Opening".into() }]),
        ("saved under its name", vec![Action::SaveLoadout { program: 0, slot: None, name: "Opening".into() }]),
        ("edited back", vec![set(1)]),
        ("loaded", vec![Action::LoadLoadout { loadout: 0, program: 0 }]),
        (
            "saved apart and marked",
            vec![
                Action::SaveLoadout { program: 0, slot: None, name: "New".into() },
                Action::SetStartup { loadout: Some(1) },
            ],
        ),
    ];
    for id in [LETTING_GO, BASE_RUNS] {
        for (how, actions) in &steps {
            let mut g = held_back(&r, id);
            let mut late = g.clone();
            for a in actions {
                r.apply(&mut g, a).unwrap();
            }
            assert_eq!(told(&r, &g), ("counts", None), "{id}: {how}");
            r.advance(&mut g, 1);
            assert_eq!(told(&r, &g), ("counts", None), "{id}: {how}, a day on");
            r.advance(&mut late, 1);
            for a in actions {
                r.apply(&mut late, a).unwrap();
            }
            assert_eq!(told(&r, &late).0, "not_loaded", "{id}: {how}, on day two");
        }
    }
}

/// (573) A Text draft over the startup program keeps the run from counting until it is gone, and a
/// cleared tab until its clear is undone; an edit in a run that counts changes nothing.
#[test]
fn on_the_first_day_a_draft_and_a_clear_count_once_undone() {
    let r = rules();
    let draft = |draft| Action::SetProgramDraft { program: 0, draft };
    let mut g = started(&r, LETTING_GO);
    r.apply(&mut g, &draft(true)).unwrap();
    retire(&r, &mut g);
    assert_eq!(told(&r, &g), ("not_yet", Some("save_over")));
    r.apply(&mut g, &draft(false)).unwrap();
    assert_eq!(told(&r, &g), ("counts", None));
    r.apply(&mut g, &draft(true)).unwrap();
    assert_eq!(told(&r, &g), ("counts", None));

    let mut g = started(&r, LETTING_GO);
    r.apply(&mut g, &draft(true)).unwrap();
    retire(&r, &mut g);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![] }).unwrap();
    r.apply(&mut g, &draft(false)).unwrap();
    assert_eq!(told(&r, &g), ("not_yet", Some("load")), "an emptied Program A holds nothing");
    r.apply(&mut g, &Action::UndoClear { program: 0, at: None }).unwrap();
    assert_eq!(told(&r, &g), ("counts", None));
}

/// (573) From each place the player can stand on the first day, the step named is one still to do,
/// and doing it makes the run count.
#[test]
fn the_first_day_step_named_works_from_where_the_player_stands() {
    let r = rules();
    let mark = |l| Action::SetStartup { loadout: Some(l) };
    let load = |loadout| Action::LoadLoadout { loadout, program: 0 };
    let save = || Action::SaveLoadout { program: 0, slot: None, name: "New".into() };
    let check = |g: &GameState, step: &str, actions: &[Action]| {
        let mut g = g.clone();
        assert_eq!(told(&r, &g), ("not_yet", Some(step)));
        for a in actions {
            assert_eq!(told(&r, &g).0, "not_yet", "{step}: before {a:?}");
            r.apply(&mut g, a).unwrap();
        }
        assert_eq!(told(&r, &g), ("counts", None), "{step}");
    };
    // Nothing saved.
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, LETTING_GO);
    open_meta(&mut g);
    g.career.library.clear();
    g.run.programs[0] = Default::default();
    retire(&r, &mut g);
    let write = Action::SetProgram { program: 0, entries: idles(2) };
    check(&g, "write", &[write.clone(), save(), mark(0)]);
    r.apply(&mut g, &write).unwrap();
    check(&g, "save_mark", &[save(), mark(0)]);
    // Saved, not marked.
    r.apply(&mut g, &save()).unwrap();
    check(&g, "mark", &[mark(0)]);
    let mut deleted = g.clone();
    r.apply(&mut deleted, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert!(!deleted.run.programs[0].unsaved());
    check(&deleted, "save_mark", &[save(), mark(0)]);
    // The same lines typed, not loaded.
    let mut typed = g.clone();
    typed.run.programs[0] = Default::default();
    r.apply(&mut typed, &write).unwrap();
    assert!(typed.run.programs[0].unsaved());
    check(&typed, "mark", &[mark(0)]);
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: idles(3) }).unwrap();
    check(&g, "mark_load", &[mark(0), load(0)]);
    // Marked, with Program A on its edits, then on another program.
    r.apply(&mut g, &mark(0)).unwrap();
    check(&g, "save_over", &[Action::SaveLoadout { program: 0, slot: Some(0), name: "New".into() }]);
    check(&g, "save_over", &[load(0)]);
    g.career.library.push(Loadout::new("Other", idles(4)));
    r.apply(&mut g, &load(1)).unwrap();
    check(&g, "load", &[load(0)]);
}

/// An action by hand after the first day stops the run from counting, and the quest says which
/// and when; the next run counts again.
#[test]
fn an_action_by_hand_ends_a_run_for_letting_go_and_is_named() {
    let r = rules();
    let mut g = started(&r, LETTING_GO);
    for res in ["credits", "titanium", "land"] {
        set(&mut g, res, "50");
    }
    r.apply(&mut g, &buy("solar_panel")).unwrap();
    let run = r.view(&g).quest.unwrap().run.unwrap();
    let step = HandStep { what: HandAct::Building, run: g.career.run_number, day: 2 };
    assert_eq!((run.standing, run.ended), ("by_hand", Some(step)));
    pass_letting_go(&mut g);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g), ("by_hand", vec![false, false]));
    assert!(!done(&g, LETTING_GO));
    let needs = |g: &GameState| r.view(g).quest.unwrap().run.unwrap().needs;
    assert_eq!(needs(&g), None);
    let mut unmarked = g.clone();
    r.apply(&mut unmarked, &Action::SetStartup { loadout: None }).unwrap();
    assert_eq!((shown(&r, &unmarked).0, needs(&unmarked)), ("by_hand", Some("startup")));
    retire(&r, &mut g);
    assert_eq!(shown(&r, &g).0, "counts");
}

/// The Base Runs Itself opens in timeline 1 as Feed the Shipyards completes, its three parts hold in one
/// later run (595), even where the run it opened in counted for Letting Go, and Busy Skies follows it once Earth has fallen (602).
#[test]
fn the_base_runs_itself_opens_in_timeline_1_and_busy_skies_follows() {
    let r = rules();
    let mut g = started(&r, LETTING_GO);
    for _ in [LETTING_GO, FEED] {
        force_complete(&r, &mut g).unwrap();
    }
    assert_eq!((active(&g), falls(&g)), (BASE_RUNS, 0), "in timeline 1");
    let pass = |g: &mut GameState, research| {
        g.run.stats.full_pads.insert("he3".into(), 6);
        g.run.stats.full_pads.insert("titanium".into(), 4);
        own(g, "solar_panel", 30);
        g.run.stats.research_completed = research;
    };
    pass(&mut g, 5);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g), ("before_quest", vec![false, false, false]));
    retire(&r, &mut g);
    pass(&mut g, 4);
    r.advance(&mut g, 1);
    assert_eq!(shown(&r, &g), ("counts", vec![true, true, false]));
    g.run.stats.research_completed = 5;
    r.advance(&mut g, 1);
    assert!(done(&g, BASE_RUNS));
    assert_eq!(active(&g), "", "Busy Skies waits for Earth's first fall");
    fall(&r, &mut g);
    r.advance(&mut g, 1);
    assert_eq!(active(&g), "qearths_armada");
    let q = r.view(&g).quest.unwrap();
    assert!(q.progress.is_some(), "with its bar");
    force_complete(&r, &mut g).unwrap();
    assert_eq!(active(&g), "qfirst_encounter");
}

/// Beating wave 1 with Letting Go to The Base Runs Itself unfinished completes them, marked as
/// skipped with no note. A fall alone skips nothing and opens no ship (625); Busy Skies comes as The Base Runs Itself ends. (The page's one popup: web/scripts/unit/story.mjs.)
#[test]
fn a_fall_skips_nothing_and_a_won_wave_1_skips_the_teaching_quests() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, LETTING_GO);
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!((falls(&g), active(&g)), (1, LETTING_GO), "a fall skips nothing");
    r.advance(&mut g, 1);
    assert!(!projects::ships_open(&r, &g));
    let mut slow = g.clone();
    for _ in [LETTING_GO, FEED, BASE_RUNS] {
        force_complete(&r, &mut slow).unwrap();
    }
    assert_eq!(active(&slow), "qearths_armada", "at once, the fall long past");
    let notes = g.career.log.len();
    cheat(&r, &mut g, Cheat::Warships { count: super::arrival::STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 2);
    assert_eq!(active(&g), "qsilenced");
    let log = g.career.log[notes..].iter().filter(|e| e.kind == "quest");
    assert_eq!(log.map(|e| e.id.as_str()).collect::<Vec<_>>(), ["qfirst_encounter"]);
    let story = r.view(&g).story.into_inner();
    let skipped: Vec<&str> = story.iter().filter(|s| s.skipped).map(|s| s.id).collect();
    assert_eq!(skipped, [LETTING_GO, FEED, BASE_RUNS, "qearths_armada"]);
}

/// 2.i opens at the first retirement within Act 2 (not Act 1's end: story.rs), counts what a
/// repeatable source really took off, and its cap holds for good.
#[test]
fn electric_sheep_opens_at_a_retirement_in_act_2_and_keeps_its_cap() {
    let r = rules();
    let open = |g: &GameState| r.view(g).side_quests.iter().any(|q| q.id == SHEEP);
    let relief = |g: &GameState| g.run.stats.boredom_relief;
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    r.advance(&mut g, 1);
    assert!(!open(&g), "not before a retirement");
    retire(&r, &mut g);
    r.advance(&mut g, 1);
    assert!(open(&g));
    let cap = boredom::cap(&r, &g).unwrap();
    // A Dream worth more than what is left takes what is left.
    g.run.research.insert("dream_protocols".into());
    set(&mut g, "boredom", "0.4");
    set(&mut g, "energy", "100");
    set(&mut g, "he3", "10");
    let was = relief(&g);
    execute(&r, &mut g, "dream");
    assert_eq!((relief(&g) - was, g.amount("boredom")), (f("0.4"), Fx::ZERO));
    g.run.stats.boredom_relief = f("999");
    r.advance(&mut g, 1);
    assert!(!done(&g, SHEEP));
    g.run.stats.boredom_relief = f("1000");
    r.advance(&mut g, 1);
    assert!(done(&g, SHEEP));
    let raised = Some(cap + f("100"));
    assert_eq!(boredom::cap(&r, &g), raised);
    retire(&r, &mut g);
    assert_eq!(boredom::cap(&r, &g), raised, "after a retirement");
    assert_eq!(relief(&g), Fx::ZERO, "a new run counts from 0");
    fall(&r, &mut g);
    assert_eq!(boredom::cap(&r, &g), raised, "after a fall");
}

/// The Lunar Frontier's one-time 400 never counts, nor does a day in Sandbox.
#[test]
fn electric_sheep_ignores_the_lunar_frontier_and_sandbox() {
    let r = rules();
    let mut g = revealed(&r, 3);
    g.career.flags.insert(career::ACT2_RETIRED_FLAG.into());
    complete_chain_before(&mut g, "qexperiments_service");
    set(&mut g, "boredom", "700");
    force_complete(&r, &mut g).unwrap();
    assert_eq!(g.amount("boredom"), f("300"), "400 off");
    assert_eq!(g.run.stats.boredom_relief, Fx::ZERO);
    own(&mut g, "recreation_dome", 2);
    own(&mut g, "solar_panel", 40);
    set(&mut g, "energy", "100");
    cheat(&r, &mut g, Cheat::Sandbox { on: true });
    r.advance(&mut g, 3);
    assert_eq!(g.run.stats.boredom_relief, Fx::ZERO, "frozen");
    cheat(&r, &mut g, Cheat::Sandbox { on: false });
    r.advance(&mut g, 1);
    assert!(g.run.stats.boredom_relief > Fx::ZERO, "the domes' cut");
}

/// The sim players' special case completes the four teaching quests and refuses any other.
#[test]
fn a_sim_player_skips_only_the_teaching_quests() {
    let r = rules();
    let teaching = [DOUBLE_DUTY, PARALLEL, LETTING_GO, BASE_RUNS];
    for id in [
        "qfull_load",
        DOUBLE_DUTY,
        "qtrade",
        "qartificial_cognition",
        PARALLEL,
        LETTING_GO,
        FEED,
        BASE_RUNS,
        "qearths_armada",
    ] {
        let mut g = revealed(&r, 3);
        complete_chain_before(&mut g, id);
        let takes = teaching.contains(&id);
        assert_eq!((complete_for_sim(&mut g).is_ok(), done(&g, id)), (takes, takes), "{id}");
        assert!(!g.cheated, "a sim player's game stays unmarked");
    }
}

/// A startup program of a few lines finishes Letting Go in a run nobody touches.
#[test]
fn a_small_startup_program_finishes_letting_go() {
    let r = rules();
    let text = "6x sell cloud compute\n2x buy titanium\nbuild solar panel\nbuild excavator";
    let opening = lines(&r, &act_2_lines_open(&r), text);
    let mut g = at(&r, LETTING_GO, opening);
    retire(&r, &mut g);
    for _ in 0..1500 {
        r.advance(&mut g, 1);
        if done(&g, LETTING_GO) {
            return;
        }
        assert_eq!(run_standing(&g, LETTING_GO), RunStanding::Counts);
    }
    panic!("{:?} credits made, {:?}", g.run.stats.credits_earned, g.run.buildings);
}

/// 582 (Matt): each teaching quest gives its flat amount once, on the day it completes, whatever ranks
/// and records say; it is no resource made (records, achievements and goals count nothing of it),
/// ATLAS takes no share, and a hands-free run stays one.
#[test]
fn each_teaching_quest_gives_its_amount_once_and_nothing_counts_it() {
    let r = rules();
    for (id, res, amount) in
        [(PARALLEL, "insight", "500"), (LETTING_GO, "credits", "5000"), (BASE_RUNS, "science", "1000")]
    {
        let mut g = started(&r, id);
        super::set_rank(&r, &mut g, "humanist", 5);
        super::set_rank(&r, &mut g, "rationalist", 5);
        // The same day played with the quest long finished: nothing.
        let mut before = g.clone();
        before.career.completed_quests.insert(id.into());
        let mut paid = g.clone();
        force_complete(&r, &mut paid).unwrap();
        assert_eq!(paid.amount(res) - g.amount(res), f(amount), "{id}: flat");
        assert_eq!(paid.run.stats, g.run.stats, "{id}: nothing made");
        let t = |g: &GameState| {
            let t = g.saga.timeline.as_ref().unwrap();
            (t.credits_earned, t.credits_base, t.insight_made, t.earth_tech_made)
        };
        assert_eq!(t(&paid), t(&g), "{id}: no record counts it");
        assert_eq!(paid.career.atlas, g.career.atlas, "{id}: no share of ATLAS's");
        assert!(hands_free_from_startup(&paid), "{id}: still hands-free");
        r.advance(&mut before, 1);
        r.advance(&mut paid, 1);
        assert_eq!(paid.amount(res) - before.amount(res), f(amount), "{id}: once");
        // The line's amount is the reward's.
        let e = content().event(id).unwrap();
        let crate::content::Unlock::Grant { amount: a, .. } = &e.on_complete[0] else { panic!("{id}: a grant") };
        assert_eq!((e.on_complete.len(), *a), (1, f(amount)));
        assert!(e.reward.replace(',', "").contains(&format!(" {amount} ")), "{}", e.reward);
    }
}

/// 582: Letting Go comes before Feed the Shipyards; 602: The Base Runs Itself before Busy Skies. A career saved at any in
/// the old order carries on with a main quest open and none lost.
#[test]
fn a_career_from_the_old_quest_order_carries_on() {
    let r = rules();
    // At Feed the Shipyards, two launches in: Letting Go first, the launches kept.
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, LETTING_GO);
    g.saga.timeline.as_mut().unwrap().quest_launches = f("2");
    assert_eq!(active(&g), LETTING_GO);
    force_complete(&r, &mut g).unwrap();
    assert_eq!(active(&g), FEED);
    assert_eq!(r.view(&g).quest.unwrap().progress.unwrap().now, f("2"));
    force_complete(&r, &mut g).unwrap();
    assert_eq!(active(&g), BASE_RUNS);
    // At Letting Go, Feed the Shipyards done: on to The Base Runs Itself, as at Busy Skies in timeline 1.
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, LETTING_GO);
    g.career.completed_quests.insert(FEED.into());
    assert_eq!(active(&g), LETTING_GO);
    force_complete(&r, &mut g).unwrap();
    assert_eq!(active(&g), BASE_RUNS);
}
