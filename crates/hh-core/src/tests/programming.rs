//! Programming (089, 091): a research-view item on sale once 1.6 Friends in High Places starts
//! (111), bought once for the career (a career flag), opening the Programs nav
//! tile (the editors) and nothing else: programs run from day 1.

use super::{f, rules, set};
use crate::action::Action;
use crate::modules::{career, research, timeline};
use crate::state::Entry;
use crate::GameState;

const FLAG: &str = "programming";

fn nav_shown(r: &crate::Rules, g: &GameState, id: &str) -> bool {
    r.view(g).nav.iter().any(|t| t.id == id && t.visible)
}

fn research_shown(r: &crate::Rules, g: &GameState, id: &str) -> bool {
    r.view(g).research.iter().any(|x| x.id == id && x.visible)
}

/// The chain quests before 1.6 Friends in High Places.
const BEFORE_FRIENDS: [&str; 5] = ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load", "qtrade"];

/// A game with the research panel open and Friends in High Places started, science to spare.
fn past_supply_line(r: &crate::Rules) -> GameState {
    let mut g = r.new_game(7);
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    set(&mut g, "science", "500");
    g.career.completed_quests.extend(BEFORE_FRIENDS.map(String::from));
    g
}

#[test]
fn programming_is_sold_from_friends_in_high_places_and_bought_once_for_the_career() {
    let r = rules();
    let mut g = r.new_game(7);
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    set(&mut g, "science", "500");
    assert!(!nav_shown(&r, &g, "programs"), "a new game has no Programs tile");
    g.career.completed_quests.extend(BEFORE_FRIENDS[..4].iter().map(|q| q.to_string()));
    super::support::own(&mut g, "research_lab", 1);
    r.advance(&mut g, 1);
    assert!(!research_shown(&r, &g, FLAG), "not on sale after 1.4 or with the first lab");
    assert!(r.apply(&mut g, &Action::Research { research: FLAG.into() }).is_err());
    g.career.completed_quests.insert("qtrade".into());
    assert_eq!(r.view(&g).quest.unwrap().id, "qa_voice");
    assert!(research_shown(&r, &g, FLAG), "on sale once Friends in High Places starts");
    r.apply(&mut g, &Action::Research { research: FLAG.into() }).unwrap();
    assert_eq!(g.amount("science"), f("300"), "200 science");
    assert!(career::flag_set(&g, FLAG));
    assert!(nav_shown(&r, &g, "programs"), "the Programs tile opens");
    assert!(!research_shown(&r, &g, FLAG), "never shown again once bought");
    assert!(!r.view(&g).research.iter().any(|x| x.id == FLAG), "not even as done in the run it was bought");
    // A retirement (Act 2's: 288) keeps it, and it never goes back on sale.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    super::support::retire(&r, &mut g);
    assert!(nav_shown(&r, &g, "programs"), "kept across a retirement");
    assert!(!research_shown(&r, &g, FLAG));
}

#[test]
fn programming_survives_a_timeline_end() {
    let r = rules();
    let mut g = past_supply_line(&r);
    r.apply(&mut g, &Action::Research { research: FLAG.into() }).unwrap();
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 1);
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the timeline ended");
    assert!(nav_shown(&r, &g, "programs"), "kept through a timeline's end");
    assert!(!research_shown(&r, &g, FLAG));
}

/// (464) A save up to rules revision 182 holds a key no longer in the state: it loads the same.
#[test]
fn a_save_with_the_flag_research_key_loads() {
    let r = rules();
    let g = past_supply_line(&r);
    let mut v: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
    assert!(v["career"].as_object_mut().unwrap().insert("flag_research".into(), true.into()).is_none());
    assert_eq!(GameState::from_json(&v.to_string()).unwrap(), g);
}

/// (488, Matt: no hidden mechanics) In Act 2 a Sell Cloud Compute late in a run that has sold a
/// lot pays what its first did: the card's number, which is what reaches the stock.
#[test]
fn a_commands_credits_do_not_fade_with_the_runs_sales() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    assert!(!career::act1(&g), "Act 2");
    let card = |g: &GameState| r.view(g).commands.iter().find(|c| c.id == "cloud_compute").unwrap().produces["credits"];
    let sale = |g: &mut GameState| {
        set(g, "energy", "50");
        g.run.programs[0].entries = vec![Entry::command("cloud_compute", 1)];
        g.run.programs[0].processors = 1;
        let sold = g.run.stats.command_credits.get("cloud_compute").copied().unwrap_or_default();
        r.advance(g, 1);
        g.run.stats.command_credits["cloud_compute"] - sold
    };
    let (shown, first) = (card(&g), sale(&mut g));
    assert_eq!(first, shown, "the first sale pays its card");
    g.run.stats.command_credits.insert("cloud_compute".into(), f("1000000"));
    assert_eq!(card(&g), shown, "the card after a million credits sold");
    assert_eq!(sale(&mut g), first, "and the sale");
}

/// 091: programs work from day 1 without Programming (it gates only the Programs
/// view): a new game's program earns credits, and its loadout saves and loads.
#[test]
fn a_new_game_earns_through_its_program_without_programming() {
    let r = rules();
    let mut g = r.new_game(7);
    assert!(!career::flag_set(&g, FLAG));
    let entries = vec![Entry::command("cloud_compute", 1)];
    r.apply(&mut g, &Action::SetProgram { program: 0, entries }).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    let credits = g.amount("credits");
    r.advance(&mut g, 50);
    assert!(g.amount("credits") > credits, "the program sold compute");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "sell".into() }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].entries, g.run.programs[0].entries);
    assert!(!career::flag_set(&g, FLAG), "nothing here bought Programming");
}
