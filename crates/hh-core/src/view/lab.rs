//! The Research panel: each research item's price, state and scope icon.

use super::{keep, ResearchView};
use crate::content::content;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// The research items still on offer, in content order.
pub(super) fn research(r: &Rules, g: &GameState, skip: bool) -> Vec<ResearchView> {
    content()
        .research
        .iter()
        // A career-flag item once its flag is set (Programming bought) is gone for
        // good, the run it was bought in included.
        .filter(|item| !research::flag_held(g, item))
        .map(|item| {
            let cost = research::price(r, g, item);
            let over_cap = economy::over_cap(r, g, &research::needs_at(cost));
            ResearchView {
                id: &item.id,
                name: &item.name,
                description: &item.description,
                category: &item.category,
                cost,
                requires: item.requires.as_deref(),
                done: g.run.research.contains(&item.id),
                visible: research::shown(g, item),
                affordable: research::buyable_at(g, item, cost, &over_cap),
                over_cap,
                keep: keep::research(g, item),
                auto: g.career.auto_research.contains(&item.id),
                effects: super::Shown::new(skip, "effects", || super::effects::research(item)),
            }
        })
        .collect()
}
