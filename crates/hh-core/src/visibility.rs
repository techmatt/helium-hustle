//! A content visibility condition (`content::Visibility`) evaluated on a state: research's
//! `visible_when` and `reveal_when` (research.md), an achievements row's `reveal`
//! (achievements.md). One evaluator for every module that reads one (moved out of
//! `modules/research.rs` in 285).

use crate::content::Visibility;
use crate::modules::economy::BOREDOM;
use crate::modules::{earth_tech, events};
use crate::state::GameState;

/// `v` holds in `g` now.
pub fn shows(g: &GameState, v: &Visibility) -> bool {
    match v {
        Visibility::Always => true,
        Visibility::Never => false,
        Visibility::EventCompleted { event } => g.run.events.contains_key(event),
        Visibility::EventSeen { event } => g.career.seen_events.contains(event),
        Visibility::BoredomAbove { threshold } => g.amount(BOREDOM) > *threshold,
        Visibility::ResearchPurchased { research } => g.run.research.contains(research),
        Visibility::BuildingCount { building, count } => g.owned(building) >= *count,
        Visibility::ShipmentsCompleted { count } => g.career.lifetime.shipments + g.run.stats.shipments >= *count,
        Visibility::QuestCompleted { quest } => g.career.completed_quests.contains(quest),
        Visibility::QuestActive { quest } => events::quest_open_or_done(g, quest),
        Visibility::Flag { flag } => crate::modules::career::flag_set(g, flag),
        Visibility::PanelOpen { panel } => g.run.enabled_panels.contains(panel),
        Visibility::EarthTech { tech } => earth_tech::held(g, tech),
        Visibility::AllOf { all } => all.iter().all(|x| shows(g, x)),
        Visibility::AnyOf { any } => any.iter().any(|x| shows(g, x)),
    }
}
