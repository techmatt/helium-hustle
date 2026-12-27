//! **dream**: what the Dream command does to boredom (docs/rules/dream.md). A
//! module of its own so another Dream (Dream Echo) can be a variant.

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

use super::economy::BOREDOM;

pub static DEF: ModuleDef = ModuleDef {
    id: "dream",
    variants: &[VariantDef {
        name: "flat",
        params: &[param(
            "relief",
            K::Fx,
            Some(("0", "1000000")),
            "boredom removed per Dream, before the Humanist rank's factor",
        )],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub relief: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params { relief: mc.fx("relief") })
    }
}

/// Boredom removed by one Dream now: `(relief + gardens)` × the Humanist rank's tool factor ×
/// `dream_relief_mult` (the talents', the Dream research's). `gardens`: each working
/// building's `dream_relief` amount (271: the Meditation Garden).
pub fn relief(r: &Rules, g: &GameState) -> Fx {
    (r.p.dream.relief + gardens(g))
        * super::ideology::tool_factor(r, g, crate::content::HUMANIST)
        * crate::modifiers::modifier(r, g, "dream_relief_mult")
}

/// What the working buildings' `dream_relief` effects add to every Dream (271).
pub fn gardens(g: &GameState) -> Fx {
    let mut total = Fx::ZERO;
    for b in &crate::content::content().buildings {
        for e in &b.effects {
            if let crate::content::BuildingEffect::DreamRelief { amount } = e {
                total += amount.mul_int(i64::from(g.working(&b.id)));
            }
        }
    }
    total
}

/// Flat Dream: boredom falls by [`relief`], not below zero.
pub fn dream(r: &Rules, g: &mut GameState) {
    let was = g.amount(BOREDOM);
    let v = (was - relief(r, g)).max(Fx::ZERO);
    g.run.resources.insert(BOREDOM.to_string(), v);
    g.track("command:dream", BOREDOM, Fx::ZERO, was - v);
    g.run.stats.dream_relief = g.run.stats.dream_relief.saturating_add(was - v);
}
