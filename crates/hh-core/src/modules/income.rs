//! The one path everything the rules produce takes on its way to the stock ([`produce`]): what
//! multiplies it, what is taken first and what counts it; beside it, a project's fixed credits, which
//! nothing multiplies or taxes ([`fixed_credits`]). No module of its own: it has no
//! params and no variants.

use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// What [`produce`] multiplies every credit by: the timeline credit record's multiplier times
/// `credit_income_mult`, less what ATLAS's Land tax takes now (594). Also what a view's credit
/// preview (a pad's payout) multiplies by.
pub fn credit_factor(r: &Rules, g: &GameState) -> Fx {
    untaxed_factor(r, g) * super::atlas::credit_factor(g)
}

/// [`credit_factor`] before the Land tax.
fn untaxed_factor(r: &Rules, g: &GameState) -> Fx {
    super::timeline::credit_mult(r, g) * crate::modifiers::modifier(r, g, "credit_income_mult")
}

/// (666, Matt) `v` credits from `source` that nothing multiplies or taxes, the debug boost included:
/// the day's pay of a project's `fixed_credits_per_day`. They count as credits earned, and so toward
/// the speculators' waves, but not in the timeline's credit record.
pub fn fixed_credits(g: &mut GameState, source: &str, v: Fx) {
    g.produce_unboosted(source, super::economy::CREDITS, v);
    g.run.stats.fixed_credits = g.run.stats.fixed_credits.saturating_add(v);
    super::speculators::earned(g, v);
}

/// The production path for buildings, projects, commands and launches, into
/// [`GameState::produce`] (a one-off grant such as a Cortex talent's is added to the stock,
/// [`GameState::add`], and is no production). ATLAS's Land tax is taken from every credit first
/// (594): what is left is what the run earned, in every count. Credits earned also size the speculators' waves
/// (`speculators::earned`); new Insight first pays ATLAS's price ([`super::atlas::pay`]).
/// Every credit the rules pay out but [`fixed_credits`]'s passes here; the debug boost on it counts, the debug
/// cheat building's flat credits (`produce_unboosted`) don't.
pub fn produce(r: &Rules, g: &mut GameState, source: &str, resource: &str, v: Fx) {
    let before = g.amount(resource);
    // The timeline credit record multiplies every credit paid (timeline.md), and so does
    // `credit_income_mult` (248: Fringe's income branch).
    let credits = resource == super::economy::CREDITS;
    if credits {
        // 550: the record counts them without its own multiplier; 594: after the Land tax.
        let base = v * crate::modifiers::modifier(r, g, "credit_income_mult") * super::atlas::credit_factor(g);
        g.count_base_credits(crate::cheat::boosted(g, resource, base));
    }
    let full = v;
    let v = if credits { v * credit_factor(r, g) } else { v };
    // 306: ATLAS's share of new Insight is sent before it reaches the stock.
    let v = if resource == super::cortex::INSIGHT { super::atlas::pay(g, source, v) } else { v };
    g.produce(source, resource, v);
    if credits {
        // 594: the breakdown shows the source's credits before the Land tax and what the tax took
        // of them, as Insight's shows ATLAS's share (`atlas::pay`). Flows are display only.
        let took = if super::atlas::credit_factor(g) < Fx::ONE { full * untaxed_factor(r, g) - v } else { Fx::ZERO };
        let took = crate::cheat::boosted(g, resource, took);
        g.track(source, resource, took, Fx::ZERO);
        g.track(super::atlas::TAX_SOURCE, resource, Fx::ZERO, took);
        // What was actually added (the debug boost included), never below 0.
        super::speculators::earned(g, (g.amount(resource) - before).max(Fx::ZERO));
    }
}
