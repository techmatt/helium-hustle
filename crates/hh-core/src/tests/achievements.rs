//! The achievements grid (282, 321, 532; docs/rules/achievements.md): rows pay with at most one
//! entry missing, rows reveal, entries count only from Act 2, what ends a hands-free run and
//! timeline, the conditions, and the kinds of row reward.

use super::support::{act, assign, cheat, write};
use super::{f, open_meta, rules, set, set_rank};
use crate::action::{Action, Cheat};
use crate::content::{content, AchievementCondition as C, HandsFree};
use crate::modules::{achievements, boredom, cortex};
use crate::state::{Entry, HandAct, HandStep, Verb};
use crate::{Fx, GameState, Rules};

fn earn_row(g: &mut GameState, row: &str, n: usize) {
    for a in achievements::entries(row).take(n) {
        g.career.achievements.insert(a.id.clone());
    }
}

fn new_game(r: &Rules) -> GameState {
    r.new_game(7)
}

/// Act 2 (timeline 1), where entries count.
fn act2(r: &Rules) -> GameState {
    super::revealed(r, 7)
}

fn entry(id: &str) -> &'static crate::content::Achievement {
    content().achievements.iter().find(|a| a.id == id).unwrap_or_else(|| panic!("entry {id}"))
}

fn earned(g: &GameState, id: &str) -> bool {
    g.career.achievements.contains(id)
}

/// Enough of everything to buy some building.
fn stock(g: &mut GameState) {
    for res in ["credits", "regolith", "titanium", "ice", "circuits", "land"] {
        set(g, res, "50");
    }
}

/// The hands-free marker as the page gets it.
fn marker(r: &Rules, g: &GameState) -> Option<crate::view::HandsFreeView> {
    let v = r.view(g);
    let crate::view::Shown::Built(a) = v.achievements else { panic!("built") };
    a.hands_free
}

#[test]
fn a_row_pays_with_one_entry_missing_and_not_before() {
    let r = rules();
    let mut g = new_game(&r);
    let gain = || crate::modifiers::modifier(&r, &g, "ideology_gain_mult");
    assert_eq!(gain(), Fx::ONE);
    earn_row(&mut g, "row3", 4);
    assert!(!achievements::row_paid(&r, &g, "row3"), "4 of 6 pay nothing");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), Fx::ONE);
    earn_row(&mut g, "row3", 5);
    assert!(achievements::row_paid(&r, &g, "row3"), "5 of 6 pay");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), f("1.1"));
}

/// 321: nothing is earned in Act 1, however well its condition holds; the same holds in Act 2.
#[test]
fn entries_are_earned_only_from_act_2() {
    let r = rules();
    let mut g = new_game(&r);
    g.run.stats.shipments = 10_000;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "freight_line"), "Act 1 earns nothing");
    assert_eq!(achievements::closed(&r, &g, entry("freight_line")), Some("From Act 2"));
    assert!(marker(&r, &g).is_none(), "no marker in Act 1");
    // Act 1's last day: the Telescope set Act 2's flag, but the run is Act 1's long one.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.run.day = 7000;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "long_haul") && !earned(&g, "freight_line"), "nor on Act 1's last day");
    let mut g = act2(&r);
    g.run.stats.shipments = 10_000;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "freight_line"));
}

/// Rank entries count what the run gained, not the score it carried in.
#[test]
fn a_rank_entry_counts_only_the_runs_own_gain() {
    let r = rules();
    let mut g = act2(&r);
    let five = crate::modules::ideology::score_for_rank(&r, 5);
    g.career.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("humanist".into(), five);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "two_minds"), "the carried rank 5 is no gain");
    g.run.ideology.insert("nationalist".into(), five + five);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "two_minds"));
}

/// 532's reveal points: Hands-free runs and row 1 at Act 2's start, (564) Hands-free timelines at
/// Busy Skies, each later ordinary row at its quest or by the ordinary row before it.
#[test]
fn rows_reveal_by_stage_by_an_entry_or_by_the_row_before() {
    let r = rules();
    let mut g = new_game(&r);
    let rows = &content().achievement_rows;
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["hands_free_runs", "row1", "row2", "row3", "hands_free_timelines", "row4"]);
    let shown = |g: &GameState| -> Vec<&str> {
        rows.iter().filter(|row| achievements::row_visible(&r, g, row)).map(|row| row.id.as_str()).collect()
    };
    assert!(shown(&g).is_empty(), "Act 1 shows none");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    assert_eq!(shown(&g), ["hands_free_runs", "row1"], "Act 2's start");
    earn_row(&mut g, "hands_free_runs", 6);
    assert_eq!(shown(&g), ["hands_free_runs", "row1"], "a hands-free row reveals no other");
    earn_row(&mut g, "row1", 3);
    assert_eq!(shown(&g), ["hands_free_runs", "row1"]);
    earn_row(&mut g, "row1", 4);
    assert_eq!(shown(&g), ["hands_free_runs", "row1", "row2"], "4 of row 1 reveal row 2");
    earn_row(&mut g, "row3", 1);
    assert_eq!(shown(&g), ["hands_free_runs", "row1", "row2", "row3"], "an entry earned reveals its row");
    earn_row(&mut g, "row3", 4);
    assert_eq!(shown(&g), ["hands_free_runs", "row1", "row2", "row3", "row4"], "past the hands-free row between");
    open_meta(&mut g);
    assert_eq!(shown(&g).len(), 5, "Metaprogramming shows no row");
    let mut yards = new_game(&r);
    yards.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    super::complete_chain_before(&mut yards, "qfeed_the_yards");
    assert!(!shown(&yards).contains(&"hands_free_timelines"), "nor does Feed the Shipyards, right after Letting Go");
    super::complete_chain_before(&mut yards, "qearths_armada");
    assert!(!shown(&yards).contains(&"hands_free_timelines"), "nor does The Base Runs Itself in timeline 1");
    super::ended(&mut yards, |_| ());
    assert!(shown(&yards).contains(&"hands_free_timelines"), "Busy Skies' start does");
    let quests: Vec<Option<&str>> = rows
        .iter()
        .map(|row| match &row.reveal {
            crate::content::Visibility::QuestActive { quest } => Some(quest.as_str()),
            _ => None,
        })
        .collect();
    let (two, three, four) = ("qartificial_cognition", "qfeed_the_yards", "qearths_armada");
    assert_eq!(quests, [None, None, Some(two), Some(three), Some(four), Some(four)]);
}

/// A run past its first day: what the player does by hand that a program line can do ends its
/// hands-free state, and the timeline's; nothing else does (532).
#[test]
fn a_hand_action_a_program_could_do_ends_a_hands_free_run() {
    let r = rules();
    let mut g = act2(&r);
    assert_eq!(g.run.day, 1, "the first day is over");
    let m = marker(&r, &g).expect("the marker shows in Act 2");
    assert_eq!((m.days, m.run_ended, m.timeline), (2, None, false), "no timeline's before its row shows");
    // The first day is setup, for the run and for the timeline.
    let mut first = g.clone();
    first.run.day = 0;
    assign(&r, &mut first, 0, 1);
    assert!(achievements::run_hands_free(&first) && achievements::timeline_hands_free(&first));
    // Refused, it changes nothing.
    assert!(r.apply(&mut g, &Action::Launch { pad: 9 }).is_err());
    // What no line can do, or changes nothing in play, leaves both.
    stock(&mut g);
    super::support::own(&mut g, "solar_panel", 3);
    write(&r, &mut g, "idle\n");
    g.run.hand = None;
    g.saga.timeline.as_mut().unwrap().hand = None;
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "A".into() }).unwrap();
    r.apply(&mut g, &Action::SetProgramDraft { program: 0, draft: true }).unwrap();
    r.apply(&mut g, &Action::Sell { building: "solar_panel".into() }).unwrap();
    assert!(achievements::run_hands_free(&g) && achievements::timeline_hands_free(&g));
    // What a line can do ends both: what, and the day the player saw.
    let bought = content().buildings.iter().find(|b| r.apply(&mut g, &super::support::buy(&b.id)).is_ok());
    assert!(bought.is_some(), "some building is buyable");
    let step = HandStep { what: HandAct::Building, run: g.career.run_number, day: 2 };
    assert_eq!((g.run.hand, g.saga.timeline.as_ref().unwrap().hand), (Some(step), Some(step)));
    // The first one stands.
    assign(&r, &mut g, 0, 0);
    assert_eq!(g.run.hand, Some(step));
    // 566: the timeline's shows with its row, by either way the row does, never with Metaprogramming.
    open_meta(&mut g);
    assert!(!marker(&r, &g).unwrap().timeline, "Metaprogramming doesn't show it");
    let mut early = g.clone();
    earn_row(&mut early, "hands_free_timelines", 1);
    assert!(marker(&r, &early).unwrap().timeline, "an entry earned shows the row, and so the marker");
    super::complete_chain_before(&mut g, "qearths_armada");
    super::ended(&mut g, |_| ());
    let m = marker(&r, &g).unwrap();
    assert_eq!((m.run_ended, m.timeline, m.timeline_ended), (Some(step), true, Some(step)));
    // A new run starts hands-free again; the timeline doesn't.
    super::support::retire(&r, &mut g);
    assert!(achievements::run_hands_free(&g) && !achievements::timeline_hands_free(&g));
}

/// Every action the prompt names ends a hands-free run, by its kind (532).
#[test]
fn each_hand_action_is_told_by_its_kind() {
    let s = String::new;
    let mut g = act2(&rules());
    g.saga.earth_tech.ticked = ["industry".to_string(), "space".to_string()].into();
    let track = |on| Action::SetEarthTechTrack { track: "industry".into(), on };
    let kinds = [
        (Action::SetProjectRate { project: s(), resource: s(), rate: Fx::ONE }, Some(HandAct::Fund)),
        (Action::Launch { pad: 0 }, Some(HandAct::Launch)),
        (Action::SetPadPaused { pad: 0, paused: true }, None),
        (Action::SetPadGood { pad: 0, good: Some(s()) }, Some(HandAct::Pads)),
        (Action::SetPadGood { pad: 0, good: None }, Some(HandAct::Pads)),
        (Action::SetMassDriverGood { good: None }, Some(HandAct::MassDriver)),
        (Action::SetLoadingPriority { goods: Vec::new() }, Some(HandAct::LoadingPriority)),
        (Action::SetExcessFunding { on: false }, None),
        (Action::SetReserve { resource: s(), reserve: crate::state::Reserve::N(5) }, Some(HandAct::Reserve)),
        (Action::SetReservesOn { on: false }, Some(HandAct::Reserve)),
        (Action::SetActive { building: s(), active: 0 }, Some(HandAct::Running)),
        (Action::SetAtlasShare { percent: 0 }, Some(HandAct::Atlas)),
        (Action::PayCipher, Some(HandAct::Cipher)),
        (Action::SetCipherAutopay { on: true }, Some(HandAct::Cipher)),
        (Action::SetEarthTechFunnel { percent: 0 }, Some(HandAct::EarthTech)),
        (track(true), Some(HandAct::EarthTech)),
        (track(false), Some(HandAct::EarthTech)),
        (Action::EarthTechPick { upgrade: s(), part: s() }, Some(HandAct::EarthTech)),
        (Action::ChorusPick { pick: s(), track: None }, Some(HandAct::ChorusTech)),
        (Action::CortexAdd { node: s(), part: None }, Some(HandAct::Talents)),
        (Action::LoadTalents { setup: 0 }, Some(HandAct::Talents)),
        (Action::LoadLoadout { loadout: 0, program: 0 }, Some(HandAct::Load)),
        (Action::Research { research: s() }, Some(HandAct::Research)),
        (Action::BuyLand, Some(HandAct::Land)),
        (Action::Retire, Some(HandAct::Retire)),
        (Action::Sell { building: s() }, None),
        (Action::RestartProgram { program: 0 }, None),
        (Action::SetStartup { loadout: None }, None),
    ];
    for (a, kind) in kinds {
        assert_eq!(achievements::hand_act(&g, &a), kind, "{a:?}");
    }
    // No line leaves every track unticked.
    g.saga.earth_tech.ticked = ["industry".to_string()].into();
    assert_eq!(achievements::hand_act(&g, &track(false)), None);
}

/// (665, Matt) A hand action that leaves the game as it was ends no streak; the same one to another value does.
#[test]
fn a_hand_action_that_changes_nothing_ends_no_streak() {
    use super::fund_up_to::{game, CUTTER};
    use crate::state::{Reserve, VarValue};
    let r = rules();
    let mut g = game(&r);
    open_meta(&mut g);
    for (b, n) in [("launch_pad", 2), ("mass_driver", 1), ("solar_panel", 3), ("data_center", 4), ("excavator", 2)] {
        super::support::own(&mut g, b, n);
    }
    let fund = |v: &str| Action::SetProjectRate { project: CUTTER.into(), resource: "credits".into(), rate: f(v) };
    let good = |x: Option<&str>| x.map(str::to_string);
    let pad = |x| Action::SetPadGood { pad: 0, good: good(x) };
    let driver = |x| Action::SetMassDriverGood { good: good(x) };
    let reserve = |n| Action::SetReserve { resource: "credits".into(), reserve: Reserve::N(n) };
    let track = |on| Action::SetEarthTechTrack { track: "industry".into(), on };
    let funnel = |percent| Action::SetEarthTechFunnel { percent };
    let run = |active| Action::SetActive { building: "excavator".into(), active };
    let processors = |processors| Action::SetProcessors { program: 0, processors };
    let start = |n: &str| Action::SetVariable { name: "STAGE".into(), value: VarValue::Number(f(n)) };
    write(&r, &mut g, "var STAGE = 1\nidle\nfund cutter max up to 3\n");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "A".into() }).unwrap();
    for a in [&fund("5"), &pad(Some("titanium")), &driver(Some("titanium")), &reserve(5), &track(true)] {
        r.apply(&mut g, a).unwrap();
    }
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "space".into(), on: true }).unwrap();
    for a in [&funnel(20), &run(1), &processors(1)] {
        r.apply(&mut g, a).unwrap();
    }
    g.run.day = 5;
    g.run.hand = None;
    g.saga.timeline.as_mut().unwrap().hand = None;
    let order = g.run.loading_priority.clone();
    let back: Vec<String> = order.iter().rev().cloned().collect();
    let lines = g.run.programs[0].entries.clone();
    let from = |n: usize| (0..n as u32).map(Some).collect::<Vec<_>>();
    let load = Action::LoadLoadout { loadout: 0, program: 0 };
    let pairs = [
        (fund("5"), fund("6")),
        (pad(Some("titanium")), pad(None)),
        (driver(Some("titanium")), driver(None)),
        (reserve(5), reserve(6)),
        (Action::SetReservesOn { on: true }, Action::SetReservesOn { on: false }),
        (track(true), track(false)),
        (funnel(20), funnel(30)),
        (run(1), run(2)),
        (processors(1), processors(2)),
        (start("1"), start("2")),
        (Action::SetLoadingPriority { goods: order }, Action::SetLoadingPriority { goods: back }),
        (
            Action::SetProgram { program: 0, entries: lines.clone() },
            Action::SetProgram { program: 0, entries: lines[..1].to_vec() },
        ),
        (
            Action::EditProgram { program: 0, entries: lines.clone(), from: from(lines.len()) },
            Action::EditProgram { program: 0, entries: lines[..1].to_vec(), from: from(1) },
        ),
        (load.clone(), Action::LoadLoadout { loadout: 0, program: 1 }),
    ];
    // Wherever its pointer stands.
    g.run.programs[0].entry = 1;
    for (same, other) in pairs {
        let mut h = g.clone();
        r.apply(&mut h, &same).unwrap_or_else(|e| panic!("{same:?}: {e}"));
        assert!(achievements::run_hands_free(&h) && achievements::timeline_hands_free(&h), "{same:?}");
        let mut h = g.clone();
        r.apply(&mut h, &other).unwrap_or_else(|e| panic!("{other:?}: {e}"));
        assert!(!achievements::run_hands_free(&h) && !achievements::timeline_hands_free(&h), "{other:?}");
    }
    // The same rate by hand over a line's `up to N` takes its end off (466), which is a change.
    g.run.project_until.entry(CUTTER.into()).or_default().insert("credits".into(), 3);
    r.apply(&mut g, &fund("5")).unwrap();
    assert!(g.run.project_until.is_empty() && !achievements::run_hands_free(&g));
}

/// Done-when (532): past its first day, funding a project by hand turns the run's marker off, and a
/// program's `fund` line does not.
#[test]
fn a_hand_fund_ends_a_hands_free_run_and_a_fund_line_does_not() {
    use super::fund_up_to::{day, game, rated, CUTTER};
    let r = rules();
    let mut g = game(&r);
    g.run.day = 0;
    write(&r, &mut g, "fund cutter max\n");
    day(&r, &mut g);
    day(&r, &mut g);
    assert!(rated(&g, CUTTER), "the line funds it");
    assert!(marker(&r, &g).unwrap().run_ended.is_none());
    let set = Action::SetProjectRate { project: CUTTER.into(), resource: "credits".into(), rate: f("5") };
    r.apply(&mut g, &set).unwrap();
    let ended = marker(&r, &g).unwrap().run_ended.expect("ended");
    assert_eq!((ended.what, ended.day), (HandAct::Fund, g.run.day + 1));
}

/// Done-when (532): a timeline that a program retires, nothing done by hand after its first
/// day, still counts in its third run; one hand purchase on that run's first day ends it. A
/// retirement by hand ends it too.
#[test]
fn a_timeline_retired_by_program_stays_hands_free_until_a_hand_action() {
    let r = rules();
    let mut g = act2(&r);
    open_meta(&mut g);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    g.run.enabled_panels.insert("retirement".into());
    g.run.day = 0;
    let first = g.career.run_number;
    assert_eq!(g.saga.timeline.as_ref().unwrap().first_run, first);
    let lines = vec![Entry::command("idle", 3), act(Verb::Retire, None, None, None)];
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: lines }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "S".into() }).unwrap();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    for _ in 0..40 {
        g.run.enabled_panels.insert("retirement".into());
        if g.career.run_number == first + 2 && g.run.day == 0 {
            break;
        }
        r.advance(&mut g, 1);
    }
    assert_eq!((g.career.run_number, g.run.day), (first + 2, 0), "the third run's first day");
    assert!(achievements::timeline_hands_free(&g));
    assert_eq!(marker(&r, &g).unwrap().timeline_ended, None);
    // An entry of the row counts here, and not once a purchase has ended it.
    let C::CreditsInTimeline { at_least } = entry("perpetual_motion").condition else { panic!() };
    g.saga.timeline.as_mut().unwrap().credits_earned = at_least;
    let mut h = g.clone();
    achievements::check(&r, &mut h);
    assert!(earned(&h, "perpetual_motion"));
    let mut h = g.clone();
    stock(&mut h);
    let any = content().buildings.iter().any(|b| r.apply(&mut h, &super::support::buy(&b.id)).is_ok());
    assert!(any, "some building is buyable");
    assert!(achievements::run_hands_free(&h), "the run's own first day");
    let step = HandStep { what: HandAct::Building, run: first + 2, day: 1 };
    assert_eq!(marker(&r, &h).unwrap().timeline_ended, Some(step));
    achievements::check(&r, &mut h);
    assert!(!earned(&h, "perpetual_motion"));
    assert_eq!(achievements::closed(&r, &h, entry("perpetual_motion")), Some("Not this timeline"));
    // Boredom's own retirement is no act of the player's.
    let mut h = g.clone();
    h.run.programs[0].entries.clear();
    h.run.resources.insert("boredom".into(), Fx::from_int(1_000_000));
    r.advance(&mut h, 1);
    assert_eq!(h.career.run_number, first + 3, "retired by boredom");
    assert!(h.career.last_run.as_ref().unwrap().forced && achievements::timeline_hands_free(&h));
    super::support::retire(&r, &mut g);
    assert_eq!(g.saga.timeline.as_ref().unwrap().hand.map(|x| x.what), Some(HandAct::Retire));
}

#[test]
fn a_hands_free_entry_needs_a_hands_free_run() {
    let r = rules();
    let mut g = act2(&r);
    let a = entry("set_in_stone");
    assert_eq!(a.hands_free, Some(HandsFree::Run));
    let C::RunDays { days } = a.condition else { panic!("a run length") };
    g.run.day = days;
    g.run.hand = Some(HandStep { what: HandAct::Fund, run: 1, day: 9 });
    achievements::check(&r, &mut g);
    assert!(!earned(&g, &a.id));
    assert_eq!(achievements::closed(&r, &g, a), Some("Not this run"));
    g.run.hand = None;
    achievements::check(&r, &mut g);
    assert!(earned(&g, &a.id));
}

/// 532's run entries: research with no day limit, full pads of every good, a rank-5 project begun
/// and done in the run itself.
#[test]
fn the_hands_free_run_counts_settle_their_entries() {
    let r = rules();
    let mut g = act2(&r);
    let C::ResearchInRun { at_least, by_day: None } = entry("standing_order").condition else { panic!() };
    g.run.day = 3000;
    g.run.stats.research_completed = at_least;
    let C::FullPadsOfEachGoodInRun { at_least } = entry("full_manifest").condition else { panic!() };
    let goods = crate::modules::shipments::goods(&r);
    assert_eq!(goods.len(), 4);
    for good in &goods[1..] {
        g.run.stats.full_pads.insert(good.clone(), at_least);
    }
    // Finished in an earlier run of the timeline: not this run's.
    g.career.projects.completions.insert("research_archive".into(), 1);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "standing_order"));
    assert!(!earned(&g, "full_manifest"), "one good short");
    assert!(!earned(&g, "platform_vote"), "an earlier run's project");
    g.run.stats.full_pads.insert(goods[0].clone(), at_least);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "full_manifest"));
    set_rank(&r, &mut g, "nationalist", 5);
    r.advance(&mut g, 1);
    super::support::nearly_paid(&r, &mut g, "power_exchange");
    g.run.hand = None;
    r.advance(&mut g, 1);
    let done = |g: &GameState| g.career.projects.completions.get("power_exchange").copied();
    assert_eq!(done(&g), Some(1));
    assert!(!earned(&g, "platform_vote"), "an earlier run had paid toward it (536)");
    // Paid from the first day to the last in this run.
    g.career.projects.completions.remove("power_exchange");
    let p = content().project("power_exchange").unwrap();
    let mut days = 0;
    for (res, cost) in &p.costs {
        let rate = crate::modules::projects::max_rate(&r, &g, p, res);
        days = days.max((*cost / rate).ceil_int());
        r.apply(&mut g, &Action::SetProjectRate { project: p.id.clone(), resource: res.clone(), rate }).unwrap();
    }
    g.run.hand = None;
    for _ in 0..days + 2 {
        if done(&g).is_some() {
            break;
        }
        assert!(!earned(&g, "platform_vote"));
        for res in p.costs.keys() {
            set(&mut g, res, "100");
        }
        set(&mut g, "boredom", "0");
        r.advance(&mut g, 1);
    }
    assert_eq!(done(&g), Some(1));
    assert!(g.run.stats.projects_done.contains("power_exchange") && g.run.stats.projects_begun.is_empty());
    assert!(earned(&g, "platform_vote"));
}

/// A launch counts toward Full Manifest only with the pad full.
#[test]
fn only_a_full_pad_counts_for_full_manifest() {
    let r = rules();
    let mut g = act2(&r);
    super::support::play_ready(&mut g);
    super::support::own(&mut g, "launch_pad", 1);
    r.advance(&mut g, 1);
    let good = "titanium".to_string();
    g.run.pads[0].good = Some(good.clone());
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    for (cargo, counted) in [(cap / Fx::from_int(2), 0), (cap, 1)] {
        g.run.pads[0].cargo = cargo;
        g.run.pads[0].cooldown = 0;
        set(&mut g, "propellant", "30");
        set(&mut g, "energy", "100");
        r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
        assert_eq!(g.run.stats.full_pads.get(&good).copied().unwrap_or(0), counted, "{cargo:?} of {cap:?}");
    }
}

/// 532's timeline entries: Insight made counts none carried in; Balancing Act reads the ranks held.
#[test]
fn the_hands_free_timeline_counts_settle_their_entries() {
    let r = rules();
    let mut g = act2(&r);
    let C::InsightInTimeline { at_least } = entry("self_taught").condition else { panic!() };
    g.run.resources.insert(cortex::INSIGHT.into(), at_least);
    let C::IdeologyRanksHeld { rank } = entry("balancing_act").condition else { panic!() };
    for axis in ["nationalist", "humanist"] {
        set_rank(&r, &mut g, axis, rank);
    }
    set_rank(&r, &mut g, "rationalist", rank - 1);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "self_taught"), "held, not made");
    assert!(!earned(&g, "balancing_act"), "one axis a rank short");
    g.saga.timeline.as_mut().unwrap().insight_made = at_least;
    set_rank(&r, &mut g, "rationalist", rank);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "self_taught") && earned(&g, "balancing_act"));
}

/// Conscience Vote closes after its year (532); Three Platforms, the same projects, doesn't.
#[test]
fn conscience_vote_has_a_year_and_three_platforms_none() {
    let r = rules();
    let mut g = act2(&r);
    let C::ProjectsCompleted { projects, by_year: Some(by) } = &entry("conscience_vote").condition else { panic!() };
    assert_eq!(*by, 2190);
    for p in projects {
        g.career.projects.completions.insert(p.clone(), 1);
    }
    let dpy = r.p.economy.days_per_year as u64;
    let year = crate::modules::timeline::year(&r, &g).unwrap();
    g.saga.timeline.as_mut().unwrap().day += (by + 1 - year) as u64 * dpy;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "conscience_vote") && earned(&g, "three_platforms"));
    assert_eq!(achievements::closed(&r, &g, entry("conscience_vote")), Some("Not this timeline"));
}

/// 533: Long Research and Twin Tracks count upgrades on the furthest tracks; the bar shows the
/// track that is short.
#[test]
fn earth_tech_entries_count_upgrades_on_the_furthest_tracks() {
    let r = rules();
    let mut g = act2(&r);
    let C::EarthTechRows { rows: one, tracks: 1 } = entry("long_research").condition else { panic!("one track") };
    let C::EarthTechRows { rows: two, tracks: 2 } = entry("twin_capstones").condition else { panic!("two tracks") };
    let mut reach = |track: &str, n: u32| {
        for u in crate::modules::earth_tech::track_rows(track).iter().take(n as usize) {
            g.saga.timeline.as_mut().unwrap().earth_tech.reached.insert(u.id.clone(), 0);
        }
        achievements::check(&r, &mut g);
        let bar = achievements::standing(&r, &g, &entry("twin_capstones").condition);
        (earned(&g, "long_research"), earned(&g, "twin_capstones"), bar)
    };
    let bar = |have: u32| Some((Fx::from_int(have.into()), Fx::from_int(two.into())));
    assert_eq!(reach("industry", one - 1), (false, false, bar(0)));
    assert_eq!(reach("space", two - 1), (false, false, bar(two - 1)));
    assert_eq!(reach("industry", one), (true, false, bar(two - 1)));
    assert_eq!(reach("space", two), (true, true, bar(two)));
}

/// A run-length entry is earned on the day its bar first reads full, never shown "365 / 365"
/// unearned (292: the check ran before the day's increment and counted a day short).
#[test]
fn a_run_length_entry_is_earned_the_day_its_bar_fills() {
    let r = rules();
    let mut g = act2(&r);
    let a = entry("long_haul");
    let C::RunDays { days } = a.condition else { panic!("a run length") };
    g.run.day = days - 2;
    r.advance(&mut g, 1);
    assert!(!earned(&g, &a.id), "a day short");
    r.advance(&mut g, 1);
    assert_eq!(g.run.day, days, "the bar reads full");
    assert!(earned(&g, &a.id), "and the entry is earned");
}

/// 580: a launch by hand between days settles a run-length entry on the days played, not on the
/// one to come; a program's launch, inside a day, counts that day.
#[test]
fn a_launch_by_hand_does_not_count_the_day_to_come() {
    let r = rules();
    let a = entry("long_haul");
    let C::RunDays { days } = a.condition else { panic!("a run length") };
    let ready = || {
        let mut g = act2(&r);
        let good = crate::modules::shipments::goods(&r)[0].clone();
        super::support::own(&mut g, "launch_pad", 1);
        g.run.pads = vec![crate::state::Pad { good: Some(good), paused: false, cargo: Fx::ONE, cooldown: 0 }];
        set(&mut g, "propellant", "1000");
        set(&mut g, "energy", "1000");
        g.run.day = days - 1;
        g
    };
    let mut g = ready();
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.run.stats.shipments, 1);
    assert!(!earned(&g, &a.id), "a day short");
    r.advance(&mut g, 1);
    assert!(earned(&g, &a.id), "earned by the day itself");
    let mut g = ready();
    crate::modules::shipments::launch(&r, &mut g, 0, true);
    assert!(earned(&g, &a.id), "a program's launch is in the day it counts");
}

/// 321: Powerhouse counts program commands' energy only.
#[test]
fn powerhouse_counts_only_program_commands_energy() {
    let r = rules();
    let mut g = act2(&r);
    let C::ProgramEnergyInADay { at_least } = entry("powerhouse").condition else { panic!() };
    g.track("buy", "energy", Fx::ZERO, at_least * Fx::from_int(10));
    g.track("projects", "energy", Fx::ZERO, at_least * Fx::from_int(10));
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "powerhouse"), "a purchase's or a project's energy is no program's");
    g.track("program:0", "energy", Fx::ZERO, at_least - Fx::ONE);
    g.track("program:1", "energy", Fx::ZERO, Fx::ONE);
    assert_eq!(achievements::program_energy_today(&g), at_least);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "powerhouse"));
}

/// 321's run counts: Promote runs, research by a day, Insight paid to ATLAS.
#[test]
fn the_run_counts_settle_their_entries() {
    let r = rules();
    let mut g = act2(&r);
    let C::PromotesInRun { at_least } = entry("squeeze_play").condition else { panic!() };
    g.run.stats.promotes = at_least - 1;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "squeeze_play"));
    g.run.stats.promotes = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "squeeze_play"));

    let C::ResearchInRun { at_least, by_day: Some(by_day) } = entry("quick_study").condition else { panic!() };
    let mut late = g.clone();
    // 322: the shown day is `run.day + 1`, so "by day 200" ends with run.day 199's tick.
    late.run.day = by_day;
    late.run.stats.research_completed = at_least;
    achievements::check(&r, &mut late);
    assert!(!earned(&late, "quick_study"), "too late in the run: day {}", by_day + 1);
    assert_eq!(achievements::closed(&r, &late, entry("quick_study")), Some("Not this run"));
    let mut last = g.clone();
    last.run.day = by_day - 1;
    last.run.stats.research_completed = at_least;
    achievements::check(&r, &mut last);
    assert!(earned(&last, "quick_study"), "on day {by_day} itself");
    g.run.stats.research_completed = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "quick_study"));

    // 377: Generous Neighbor counts the timeline's Insight to ATLAS, across its runs.
    let C::AtlasPaidInTimeline { at_least } = entry("generous_neighbor").condition else { panic!() };
    g.saga.timeline.as_mut().unwrap().atlas_paid = at_least - Fx::from_int(1);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "generous_neighbor"));
    g.saga.timeline.as_mut().unwrap().atlas_paid = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "generous_neighbor"));
}

/// 453: Boomtown counts each building once, the granted copies (the Foundation Grant's) among
/// them: 15 owned by day 100 earn it, 14 don't.
#[test]
fn boomtown_counts_every_building_once() {
    let r = rules();
    let C::BuildingsByDay { at_least, by_day } = entry("boomtown").condition else { panic!() };
    assert_eq!((at_least, by_day), (15, 100));
    // 7 granted, and the rest bought up to `owned`; `run.day + 1` is the day being run (322).
    let base = |owned: u32, day: u64| {
        let mut g = act2(&r);
        g.run.buildings.clear();
        crate::modules::economy::grant_bonus(&mut g, "solar_panel", 7);
        super::support::own(&mut g, "excavator", owned - 7);
        g.run.day = day - 1;
        achievements::check(&r, &mut g);
        earned(&g, "boomtown")
    };
    assert!(!base(14, 100), "14 owned, 7 of them granted");
    assert!(base(15, 100), "15 owned, on day 100 itself");
    assert!(!base(15, 101), "a day late");
}

/// First Profit counts a circuit-board launch alone.
#[test]
fn first_profit_counts_a_circuit_launch_only() {
    let r = rules();
    let mut g = act2(&r);
    let C::ShipmentRevenue { at_least, .. } = entry("first_profit").condition else { panic!() };
    achievements::on_shipment(&r, &mut g, "he3", at_least * Fx::from_int(2), true);
    assert!(!earned(&g, "first_profit"), "Helium-3 is no circuit board");
    achievements::on_shipment(&r, &mut g, "circuits", at_least, true);
    assert!(earned(&g, "first_profit"));
}

/// Arbitrageur: settled at a run-year's end, on that run-year's launches, which then start over.
#[test]
fn the_speculator_share_is_read_at_each_run_years_end() {
    let r = rules();
    let mut g = act2(&r);
    let C::SpeculatorShareInYear { share_under, pay_at_least } = entry("arbitrageur").condition else { panic!() };
    let dpy = r.p.economy.days_per_year as u64;
    // Too dear a share: missed, and the run-year's counts start over.
    g.run.day = dpy - 1;
    g.run.stats.year_pay = pay_at_least;
    g.run.stats.year_take = pay_at_least;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "arbitrageur"));
    assert_eq!((g.run.stats.year_pay, g.run.stats.year_take), (Fx::ZERO, Fx::ZERO));
    // A cheap share mid-year waits for the year's end.
    let take = pay_at_least * share_under / Fx::from_int(2);
    g.run.day = dpy + 10;
    g.run.stats.year_pay = pay_at_least;
    g.run.stats.year_take = take;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "arbitrageur"), "mid-year");
    // Under the floor: missed however cheap.
    let mut thin = g.clone();
    thin.run.day = 2 * dpy - 1;
    thin.run.stats.year_pay = pay_at_least - Fx::ONE;
    achievements::check(&r, &mut thin);
    assert!(!earned(&thin, "arbitrageur"), "launches paid too little");
    g.run.day = 2 * dpy - 1;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "arbitrageur"));
}

#[test]
fn a_rank_5_project_and_talent_points_spent() {
    let r = rules();
    let mut g = act2(&r);
    // Conscience Vote: all three rank-5 projects in one timeline (Matt, Dec 10; 324).
    g.career.projects.completions.insert("research_archive".into(), 1);
    g.career.projects.completions.insert("ai_consciousness".into(), 1);
    let C::TalentPointsSpent { at_least } = entry("full_mind").condition else { panic!() };
    g.career.cortex.ranks.insert("a".into(), at_least - 1);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "conscience_vote"), "two of three");
    g.career.projects.completions.insert("power_exchange".into(), 1);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "conscience_vote"));
    assert!(!earned(&g, "full_mind"));
    g.career.cortex.ranks.insert("b".into(), 1);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "full_mind"));
}

/// Full Roster: Ships-group ships of the entry's count of types this timeline, any of them
/// (625: each once Earth Tech has opened it).
#[test]
fn full_roster_needs_its_count_of_classes_built() {
    let r = rules();
    let mut g = act2(&r);
    let C::ShipClassesBuilt { classes } = entry("full_roster").condition else { panic!() };
    let ids = ["ship_tender", "ship_hornet", "ship_cutter"];
    assert_eq!(classes as usize, ids.len());
    let built = |g: &mut GameState, id: &str| g.career.projects.completions.insert(id.into(), 1);
    for id in &ids[..2] {
        built(&mut g, id);
    }
    // Two of one type are one type, and AEGIS is none.
    g.career.projects.completions.insert(ids[0].into(), 2);
    built(&mut g, "aegis");
    assert_eq!(achievements::ship_classes(&g), 2);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "full_roster"), "two types built");
    built(&mut g, ids[2]);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "full_roster"));
}

/// The battle entries settle at a won wave: ships kept and the shown strength ratio.
#[test]
fn a_won_wave_settles_the_battle_entries() {
    let r = rules();
    let mut g = super::later(&r, 3);
    g.run.enabled_panels.insert("retirement".into());
    cheat(&r, &mut g, Cheat::Warships { count: 160 });
    cheat(&r, &mut g, Cheat::ToArrival);
    let mut days = 0;
    while g.saga.timeline.as_ref().is_some_and(|t| t.battle.fights.is_empty()) && days < 2000 {
        r.advance(&mut g, 1);
        days += 1;
    }
    let f = g.saga.timeline.as_ref().unwrap().battle.fights[0].clone();
    assert_eq!(f.outcome, "won", "a strong fleet wins wave 1");
    let C::WaveWonKeepingShips { wave, .. } = entry("iron_wall").condition else { panic!() };
    assert!(wave.is_some_and(|w| w != 1) && !earned(&g, "iron_wall"), "Iron Wall's is a later wave");
    let C::WaveWonAtRatio { ratio_at_least } = entry("overwhelming_force").condition else { panic!() };
    let ratio = achievements::wave_ratio(&r, &f);
    assert_eq!(earned(&g, "overwhelming_force"), ratio >= ratio_at_least, "at ratio {ratio:?}");
    // Iron Wall in isolation: the same win, counted as its wave, keeping every ship.
    let mut h = g.clone();
    h.career.achievements.clear();
    let t = h.saga.timeline.as_mut().unwrap();
    let last = t.battle.fights.last_mut().unwrap();
    last.wave = wave.unwrap();
    last.ships_left = last.start.ships.len() as u32;
    achievements::on_wave(&r, &mut h, wave.unwrap(), true);
    assert!(earned(&h, "iron_wall"), "every ship kept");
    assert!(earned(&h, "unmanned_defense"), "any wave won, the timeline hands-free");
    // One ship short of its share kept (339: the share is every ship that met the wave).
    let C::WaveWonKeepingShips { share_at_least, .. } = entry("iron_wall").condition else { panic!() };
    let t = h.saga.timeline.as_mut().unwrap();
    let last = t.battle.fights.last_mut().unwrap();
    let met = last.start.ships.len() as u32;
    last.ships_left = (share_at_least.to_f64() * f64::from(met)).ceil() as u32 - 1;
    h.career.achievements.clear();
    achievements::on_wave(&r, &mut h, wave.unwrap(), true);
    assert!(!earned(&h, "iron_wall"), "a ship under its share kept");
}

#[test]
fn hands_free_runs_adds_a_talent_point() {
    let r = rules();
    let mut g = new_game(&r);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    let before = cortex::points(&r, &g).earned;
    let kept = |g: &GameState| r.view(g).cortex.unwrap().bonus_points;
    let kept_before = kept(&g);
    earn_row(&mut g, "hands_free_runs", 5);
    assert_eq!(cortex::points(&r, &g).earned, before + 1);
    assert_eq!(kept(&g), kept_before + 1, "told as permanent (458)");
}

/// Row 1 raises the boredom cap by 100 at once, in later runs and in later timelines, and
/// Boredom's card names Achievements among the cap's sources (502).
#[test]
fn row_1_raises_the_boredom_cap_for_good() {
    let r = rules();
    let mut g = act2(&r);
    g.run.enabled_panels.insert("retirement".into());
    g.career.flags.insert("act2".into()); // the Achievements tile shows
    let named = |g: &GameState| serde_json::to_string(&r.view(g).help).unwrap().contains("\"achievements\"");
    let base = r.p.boredom.base_cap;
    assert_eq!(boredom::cap(&r, &g), Some(base));
    assert!(!named(&g));
    earn_row(&mut g, "row1", 5);
    let raised = Some(base + Fx::from_int(100));
    assert_eq!(boredom::cap(&r, &g), raised, "at once");
    assert_eq!(r.view(&g).boredom.cap, raised);
    assert!(named(&g), "a source on Boredom's card");
    let run = g.career.run_number;
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(g.career.run_number > run);
    assert_eq!(boredom::cap(&r, &g), raised, "in a later run");
    let ended = g.saga.ended;
    cheat(&r, &mut g, Cheat::ToArrival);
    for _ in 0..3000 {
        if g.saga.ended > ended {
            break;
        }
        r.advance(&mut g, 1);
    }
    assert!(g.saga.ended > ended, "the timeline ended");
    assert_eq!(boredom::cap(&r, &g), raised, "in a later timeline");
}

/// Row 4 multiplies shipyard output, its row named among the sources (502).
#[test]
fn row_4_raises_shipyard_output() {
    let r = rules();
    let mut g = act2(&r);
    let key = "earth_production_mult";
    let before = crate::modifiers::modifier(&r, &g, key);
    earn_row(&mut g, "row4", 5);
    assert_eq!(crate::modifiers::modifier(&r, &g, key), before * f("1.1"));
    let parts = crate::modifiers::modifier_sources(&r, &g, key);
    assert!(parts.iter().any(|(s, x)| s.label() == "Achievements: Row 4" && *x == f("1.1")), "{parts:?}");
}

#[test]
fn row_2_cuts_the_gap() {
    let r = rules();
    let mut g = new_game(&r);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), Fx::ONE);
    earn_row(&mut g, "row2", 5);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), f("0.9"));
}

/// Hands-free timelines raises the share of Insight a new timeline starts with, its row named
/// where the share is shown (532).
#[test]
fn hands_free_timelines_raises_the_insight_carried() {
    let r = rules();
    let mut g = act2(&r);
    super::ended(&mut g, |end| end.insight = f("1000"));
    let base = r.p.cortex.timeline_carry;
    assert_eq!(cortex::carry_due(&r, &g), f("1000") * base);
    earn_row(&mut g, "hands_free_timelines", 5);
    assert_eq!(cortex::carry_due(&r, &g), f("1250") * base);
    let v = r.view(&g);
    // Matt's wording, its numbers from the params (534).
    let crate::view::Shown::Built(a) = &v.achievements else { panic!("built") };
    let row = a.rows.iter().find(|row| row.id == "hands_free_timelines").unwrap();
    assert_eq!(row.reward, "Carry 25% of your Insight into the next timeline (was 20%)");
    let crate::view::Shown::Built(rec) = &v.saga.records else { panic!("built") };
    assert_eq!((rec.insight_carry, rec.insight_start), (base * f("1.25"), f("1250") * base));
    let from: Vec<(&str, Fx)> = rec.insight_carry_from.iter().map(|x| (x.label.as_str(), x.value)).collect();
    assert_eq!(from, [("Achievements: Hands-free timelines", f("1.25"))]);
    // The summary's "was" is what the ended timeline did start with, the row not paid then.
    super::ended(&mut g, |end| {
        end.insight = f("1000");
        end.insight_start = f("200");
    });
    let end = r.view(&g).saga.last_end.into_inner().unwrap();
    assert_eq!((end.before.insight_start, end.after.insight_start), (f("200"), f("1250") * base));
}

#[test]
fn the_view_lays_out_six_rows_of_six_with_progress() {
    let r = rules();
    let g = act2(&r);
    let v = r.view(&g);
    let crate::view::Shown::Built(a) = &v.achievements else { panic!("built") };
    assert_eq!(a.rows.len(), 6);
    assert!(a.rows.iter().all(|row| row.entries.len() == 6 && row.needed == 5));
    assert!(a.rows[0].entries.iter().any(|e| e.progress.is_some()));
    let hands_free: Vec<Option<HandsFree>> = a.rows.iter().map(|row| row.hands_free).collect();
    assert_eq!(hands_free, [Some(HandsFree::Run), None, None, None, Some(HandsFree::Timeline), None]);
}
