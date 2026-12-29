//! The one path everything the rules produce takes on its way to the stock ([`produce`]): what
//! multiplies it, what is taken first and what counts it. No module of its own: it has no
//! params and no variants.

use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// What [`produce`] multiplies every credit by: the timeline credit record's multiplier
/// times `credit_income_mult`. Also what a view's credit preview (a pad's payout) multiplies by.
pub fn credit_factor(r: &Rules, g: &GameState) -> Fx {
    super::timeline::credit_mult(r, g) * crate::modifiers::modifier(r, g, "credit_income_mult")
}

/// The production path for buildings, projects, commands and launches, into
/// [`GameState::produce`] (a one-off grant such as a Cortex talent's is added to the stock,
/// [`GameState::add`], and is no production). Credits earned also size the speculators' waves
/// (`speculators::earned`); science first passes Earth Tech's funnel
/// ([`super::earth_tech::funnel`]); new Insight first pays ATLAS's price ([`super::atlas::pay`]).
/// Every credit the rules pay out passes here; the debug boost on it counts, the debug
/// cheat building's flat credits (`produce_unboosted`) don't.
pub fn produce(r: &Rules, g: &mut GameState, source: &str, resource: &str, v: Fx) {
    let before = g.amount(resource);
    // The timeline credit record multiplies every credit paid (timeline.md), and so does
    // `credit_income_mult` (248: Fringe's income branch).
    let credits = resource == super::economy::CREDITS;
    if credits {
        // 550: the record counts them without its own multiplier.
        let base = v * crate::modifiers::modifier(r, g, "credit_income_mult");
        g.count_base_credits(crate::cheat::boosted(g, resource, base));
    }
    let v = if credits { v * credit_factor(r, g) } else { v };
    // The Earth Tech funnel takes its share of science income first (earth_tech.md).
    let v = if resource == super::economy::SCIENCE { super::earth_tech::funnel(g, source, v) } else { v };
    // 306: ATLAS's share of new Insight is sent before it reaches the stock.
    let v = if resource == super::cortex::INSIGHT { super::atlas::pay(g, source, v) } else { v };
    g.produce(source, resource, v);
    if credits {
        // What was actually added (the debug boost included), never below 0.
        super::speculators::earned(g, (g.amount(resource) - before).max(Fx::ZERO));
    }
}
