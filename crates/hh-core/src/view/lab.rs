//! The Research panel: each research item's price, state and scope icon.

use serde::Serialize;

use super::effects::{self, EffectGroup};
use super::{keep, Shown, Text};
use crate::content::{content, Research};
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// A project's discount on a research price: the project's name and the price's multiplier.
#[derive(Debug, Clone, Serialize)]
pub struct ResearchDiscountView {
    pub project: Text,
    pub mult: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResearchView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub category: Text,
    pub cost: Fx,
    /// Its price before the project discounts (`research::full_price`); `cost` when none.
    pub full_cost: Fx,
    /// Each live project discount on its price, in the order applied (386: the Universal
    /// Research Archive's, Blueprint Archive's; `research::discounts`).
    pub discounts: Vec<ResearchDiscountView>,
    /// Research it needs first, if any.
    pub requires: Option<Text>,
    pub done: bool,
    pub visible: bool,
    pub affordable: bool,
    /// (398) The science still missing for its price, none once the stock covers it
    /// (`research::short_of`).
    pub short: Option<Fx>,
    /// Resources whose cost exceeds their cap: refused until storage grows (267).
    pub over_cap: Vec<String>,
    /// Its scope icon: `legacy`, `eternal` or none (run-only; `keep.rs`).
    pub keep: Option<Text>,
    /// (431) It is the research that opens the 50x and 200x game speeds (its effect sets
    /// [`FAST_SPEEDS_FLAG`]): the page's Cheats can show those speeds unbought, and its card
    /// says so.
    pub opens_fast_speeds: bool,
    /// What it does, as effect lines (289, `effects::research_card`).
    pub effects: Shown<Vec<EffectGroup>>,
}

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
            effects::research_card(r, g, item, crate::modules::career::flag_set(g, timeline::REVEAL_FLAG))
        }),
    }
}
