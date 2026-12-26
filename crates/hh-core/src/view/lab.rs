//! The Research panel: each research item's price, state and scope icon.

use super::{keep, ResearchDiscountView, ResearchView};
use crate::content::content;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// The research items still on offer, in content order.
pub(super) fn research(r: &Rules, g: &GameState, skip: bool) -> Vec<ResearchView> {
    content()
        .research
        .iter()
        // An item kept for good (Programming once bought, one a quest keeps) is gone from
        // the list, the run that brought it included.
        .filter(|item| !research::kept(g, item))
        .map(|item| {
            let full_cost = research::full_price(r, g, item);
            let discounts: Vec<ResearchDiscountView> = research::discounts(g, item)
                .into_iter()
                .map(|(p, mult)| ResearchDiscountView { project: &p.name, mult })
                .collect();
            // `research::price`'s own product, so the card's number is what's charged.
            let cost = discounts.iter().fold(full_cost, |c, d| c * d.mult);
            let over_cap = economy::over_cap(r, g, &research::needs_at(cost));
            ResearchView {
                id: &item.id,
                name: &item.name,
                description: &item.description,
                category: &item.category,
                cost,
                full_cost,
                discounts,
                requires: item.requires.as_deref(),
                done: g.run.research.contains(&item.id),
                visible: research::shown(g, item),
                affordable: research::buyable_at(g, item, cost, &over_cap),
                short: research::short_of(g, cost),
                over_cap,
                keep: keep::research(g, item),
                auto: g.career.auto_research.contains(&item.id),
                opens_fast_speeds: matches!(
                    &item.effect,
                    Some(crate::content::ResearchEffect::CareerFlag { flag, .. }) if flag == super::FAST_SPEEDS_FLAG
                ),
                effects: super::Shown::new(skip, "effects", || {
                    super::effects::research_card(
                        r,
                        g,
                        item,
                        crate::modules::career::flag_set(g, timeline::REVEAL_FLAG),
                    )
                }),
            }
        })
        .collect()
}
