//! The Research panel: each research item's price, state and scope icon.

use super::{keep, ResearchDiscountView, ResearchView};
use crate::content::{content, Research};
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// The research items still on offer, in content order.
pub(super) fn research(r: &Rules, g: &GameState, skip: bool) -> Vec<ResearchView> {
    // An item kept for good (Programming once bought, one a quest keeps) is gone from
    // the list, the run that brought it included.
    content().research.iter().filter(|item| !research::kept(g, item)).map(|item| card(r, g, item, skip)).collect()
}

/// The items kept for good, in content order.
pub(super) fn kept(r: &Rules, g: &GameState) -> Vec<ResearchView> {
    content().research.iter().filter(|item| research::kept(g, item)).map(|item| card(r, g, item, false)).collect()
}

fn card(r: &Rules, g: &GameState, item: &'static Research, skip: bool) -> ResearchView {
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
        done: research::owned(g, item),
        visible: research::shown(g, item),
        affordable: research::buyable_at(g, item, cost, &over_cap),
        short: research::short_of(g, cost),
        over_cap,
        keep: keep::research(g, item),
        opens_fast_speeds: matches!(
            &item.effect,
            Some(crate::content::ResearchEffect::CareerFlag { flag, .. }) if flag == super::FAST_SPEEDS_FLAG
        ),
        effects: super::Shown::new(skip, "effects", || {
            super::effects::research_card(r, g, item, crate::modules::career::flag_set(g, timeline::REVEAL_FLAG))
        }),
    }
}
