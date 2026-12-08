//! The achievements grid (282, docs/rules/achievements.md): rows pay with at most one entry
//! missing, rows reveal, the fixed program challenge, and the four kinds of row reward.

use super::{f, rules};
use crate::action::Action;
use crate::content::content;
use crate::modules::{achievements, cortex, research};
use crate::{Fx, GameState, Rules};

fn earn_row(g: &mut GameState, row: &str, n: usize) {
    for a in achievements::entries(row).take(n) {
        g.career.achievements.insert(a.id.clone());
    }
}

fn new_game(r: &Rules) -> GameState {
    r.new_game(7)
}

#[test]
fn a_row_pays_with_one_entry_missing_and_not_before() {
    let r = rules();
    let mut g = new_game(&r);
    let gain = || crate::modifiers::modifier(&r, &g, "ideology_gain_mult");
    assert_eq!(gain(), Fx::ONE);
    earn_row(&mut g, "row1", 4);
    assert!(!achievements::row_paid(&r, &g, "row1"), "4 of 6 pay nothing");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), Fx::ONE);
    earn_row(&mut g, "row1", 5);
    assert!(achievements::row_paid(&r, &g, "row1"), "5 of 6 pay");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), f("1.1"));
}

#[test]
fn an_old_saves_ids_count_for_nothing() {
    let r = rules();
    let mut g = new_game(&r);
    for id in ["silicon_valley", "bulk_shipper", "market_timer", "x", "y"] {
        g.career.achievements.insert(id.into());
    }
    assert_eq!(achievements::earned_in(&g, "row1"), 0);
    assert!(!achievements::row_paid(&r, &g, "row1"));
}

/// Rank entries count what the run gained, not the score it carried in.
#[test]
fn a_rank_entry_counts_only_the_runs_own_gain() {
    let r = rules();
    let mut g = new_game(&r);
    let five = crate::modules::ideology::score_for_rank(&r, 5);
    g.career.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("humanist".into(), five);
    achievements::check(&r, &mut g);
    assert!(!g.career.achievements.contains("two_minds"), "the carried rank 5 is no gain");
    g.run.ideology.insert("nationalist".into(), five + five);
    achievements::check(&r, &mut g);
    assert!(g.career.achievements.contains("two_minds"));
}

#[test]
fn rows_reveal_by_stage_by_an_entry_or_by_the_row_before() {
    let r = rules();
    let mut g = new_game(&r);
    let rows = &content().achievement_rows;
    assert!(achievements::row_visible(&r, &g, &rows[0]), "row 1 shows from the start");
    assert!(!achievements::row_visible(&r, &g, &rows[1]), "row 2 waits");
    earn_row(&mut g, "row1", 3);
    assert!(!achievements::row_visible(&r, &g, &rows[1]));
    earn_row(&mut g, "row1", 4);
    assert!(achievements::row_visible(&r, &g, &rows[1]), "4 of row 1 reveal row 2");
    assert!(!achievements::row_visible(&r, &g, &rows[2]));
    let any = achievements::entries("row3").next().unwrap().id.clone();
    g.career.achievements.insert(any);
    assert!(achievements::row_visible(&r, &g, &rows[2]), "an entry earned reveals its row");
}

#[test]
fn the_fixed_program_challenge_breaks_on_a_purchase_or_a_later_program_change() {
    let r = rules();
    let mut g = new_game(&r);
    assert!(achievements::program_fixed(&g));
    // Day 0: processors may move.
    let _ = r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 });
    assert!(achievements::program_fixed(&g), "the first day's setup is allowed");
    r.advance(&mut g, 1);
    let _ = r.apply(&mut g, &Action::Launch { pad: 0 });
    let _ = r.apply(&mut g, &Action::SetActive { building: "solar_panel".into(), active: 0 });
    assert!(achievements::program_fixed(&g), "a refused or allowed non-program action leaves it");
    let mut h = g.clone();
    if r.apply(&mut h, &Action::SetProcessors { program: 0, processors: 1 }).is_ok() {
        assert!(!achievements::program_fixed(&h), "a processor change after day 1 breaks it");
    }
    let mut h = super::revealed(&r, 7);
    assert!(achievements::program_fixed(&h));
    for res in ["credits", "regolith", "titanium", "ice", "circuits", "land"] {
        h.run.resources.insert(res.into(), Fx::from_int(50));
    }
    let bought = content().buildings.iter().any(|b| r.apply(&mut h, &Action::Buy { building: b.id.clone() }).is_ok());
    assert!(bought, "some building is buyable");
    assert!(!achievements::program_fixed(&h), "a hand purchase breaks it");
    // A new run starts fixed again.
    crate::modules::career::retire(&r, &mut h, false);
    assert!(achievements::program_fixed(&h));
}

#[test]
fn a_fixed_program_entry_needs_a_fixed_run() {
    let r = rules();
    let mut g = new_game(&r);
    let a = content().achievements.iter().find(|a| a.fixed_program && a.row == "row1").unwrap();
    let crate::content::AchievementCondition::RunDays { days } = a.condition else { panic!("row 1's is a run length") };
    g.run.day = days;
    g.run.program_touched = true;
    achievements::check(&r, &mut g);
    assert!(!g.career.achievements.contains(&a.id));
    g.run.program_touched = false;
    achievements::check(&r, &mut g);
    assert!(g.career.achievements.contains(&a.id));
}

/// A run-length entry is earned on the day its bar first reads full, never shown "365 / 365"
/// unearned (292: the check ran before the day's increment and counted a day short).
#[test]
fn a_run_length_entry_is_earned_the_day_its_bar_fills() {
    let r = rules();
    let mut g = new_game(&r);
    let a = content().achievements.iter().find(|a| a.fixed_program && a.row == "row1").unwrap();
    let crate::content::AchievementCondition::RunDays { days } = a.condition else { panic!("row 1's is a run length") };
    g.run.day = days - 2;
    r.advance(&mut g, 1);
    assert!(!g.career.achievements.contains(&a.id), "a day short");
    r.advance(&mut g, 1);
    assert_eq!(g.run.day, days, "the bar reads full");
    assert!(g.career.achievements.contains(&a.id), "and the entry is earned");
}

#[test]
fn auto_research_buys_a_flagged_item_once_affordable() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    g.run.enabled_panels.insert("research".into());
    g.run.resources.insert("science".into(), Fx::from_int(1_000_000));
    let item = content()
        .research
        .iter()
        .find(|i| research::blocker(&r, &g, i).is_none())
        .expect("an item buyable at the start with science")
        .id
        .clone();
    let set = Action::SetAutoResearch { research: item.clone(), on: true };
    assert!(r.apply(&mut g, &set).is_err(), "refused before row 3 pays");
    earn_row(&mut g, "row3", 5);
    r.apply(&mut g, &set).unwrap();
    assert!(achievements::program_fixed(&g), "flagging is no hand purchase");
    r.advance(&mut g, 1);
    assert!(g.run.research.contains(&item), "bought on its own");
    assert!(achievements::program_fixed(&g), "nor is the auto purchase");
}

#[test]
fn row_4_adds_a_talent_point_and_row_5_a_credit_a_day() {
    let r = rules();
    let mut g = new_game(&r);
    let before = cortex::points(&r, &g).earned;
    earn_row(&mut g, "row4", 5);
    assert_eq!(cortex::points(&r, &g).earned, before + 1);
    assert_eq!(achievements::credits_per_day(&r, &g), Fx::ZERO);
    earn_row(&mut g, "row5", 5);
    assert_eq!(achievements::credits_per_day(&r, &g), Fx::ONE);
}

#[test]
fn row_2_cuts_the_gap() {
    let r = rules();
    let mut g = new_game(&r);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), Fx::ONE);
    earn_row(&mut g, "row2", 5);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), f("0.9"));
}

#[test]
fn the_view_lays_out_five_rows_of_six_with_progress() {
    let r = rules();
    let g = new_game(&r);
    let v = r.view(&g);
    let crate::view::Shown::Built(a) = &v.achievements else { panic!("built") };
    assert_eq!(a.rows.len(), 5);
    assert!(a.rows.iter().all(|row| row.entries.len() == 6 && row.needed == 5));
    assert!(a.rows[0].entries.iter().any(|e| e.progress.is_some()));
}
