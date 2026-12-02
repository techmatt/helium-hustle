//! The plain author's own research lists (the casual and medium tiers, the oracle's
//! table): hand-written orders that name research of content. The skilled player (the
//! planner under the author, docs/planner.md) reads none of them: its research is its
//! model's pick (`Author::next_research`), and each use of these lists is on a branch
//! the planner does not take.

/// Research, first wanted first.
pub const RESEARCH: &[&str] = &[
    "basic_blueprints",
    "advanced_blueprints",
    "propellant_synthesis",
    "market_awareness",
    "dream_protocols",
    "stress_tolerance",
    "shipping_efficiency",
    "geopolitical_intelligence",
    "efficient_dreaming",
    "trade_promotion",
    "speculator_analysis",
    "overclock_protocols",
    "overclock_boost",
];

/// Research the main plan buys by program line every run, once science
/// covers its price (the rest the author buys on its looks).
pub(crate) const PLAN_RESEARCH: &[&str] = &["propellant_synthesis", "market_awareness", "dream_protocols", "stress_tolerance", "geopolitical_intelligence"];

/// A committed player's research before anything else: the research opening Fund (shown
/// once Friends in High Places starts), after only the Blueprints that open the base's
/// science (before them it waited all run 2 on science it couldn't make).
pub(crate) const FUND_RESEARCH: &[&str] = &["basic_blueprints", "advanced_blueprints", "geopolitical_intelligence"];
