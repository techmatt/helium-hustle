//! **dream**: what the Dream command does to boredom (docs/rules/dream.md). A
//! module of its own so another Dream (Dream Echo) can be a variant.

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Building, BuildingEffect};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

use super::economy::BOREDOM;

pub static DEF: ModuleDef = ModuleDef {
    id: "dream",
    variants: &[VariantDef {
        name: "flat",
        params: &[
            param(
                "relief",
                K::Fx,
                Some(("0", "1000000")),
                "boredom removed per Dream, before the Humanist rank's factor",
            ),
            param(
                "garden_step",
                K::Fx,
                Some(("0", "1")),
                "share of the way the Gardens' effectiveness moves each day toward the share of their energy paid",
            ),
            param(
                "garden_snap",
                K::Fx,
                Some(("0", "1")),
                "an effectiveness this close to 100% becomes 100%, on a day that paid as large a share",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub relief: Fx,
    pub garden_step: Fx,
    pub garden_snap: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params { relief: mc.fx("relief"), garden_step: mc.fx("garden_step"), garden_snap: mc.fx("garden_snap") })
    }
}

/// Boredom removed by one Dream now: `(relief + gardens)` × the Humanist rank's tool factor ×
/// `dream_relief_mult` (the talents', the Dream research's). `gardens`: [`gardens`].
pub fn relief(r: &Rules, g: &GameState) -> Fx {
    (r.p.dream.relief + gardens(g))
        * super::ideology::tool_factor(r, g, crate::content::HUMANIST)
        * crate::modifiers::modifier(r, g, "dream_relief_mult")
}

/// The buildings that add to every Dream (271: the Meditation Garden), each with a copy's amount.
fn dream_buildings() -> impl Iterator<Item = (&'static Building, Fx)> {
    content().buildings.iter().filter_map(|b| garden_amount(b).map(|x| (b, x)))
}

/// What a copy of `b` adds to every Dream at full effectiveness; none for a building that adds nothing.
pub fn garden_amount(b: &Building) -> Option<Fx> {
    b.effects.iter().find_map(|e| match e {
        BuildingEffect::DreamRelief { amount } => Some(*amount),
        _ => None,
    })
}

/// What the Gardens add to every Dream (587, Matt): each one owned, on or off now, × their
/// shared [`effectiveness`].
pub fn gardens(g: &GameState) -> Fx {
    let full = dream_buildings().fold(Fx::ZERO, |a, (b, x)| a + x.mul_int(i64::from(g.owned(&b.id))));
    full * effectiveness(g)
}

/// The Gardens' shared effectiveness, 0 to 1 (587): 1 as a run starts, moved by [`settle_gardens`].
pub fn effectiveness(g: &GameState) -> Fx {
    Fx::ONE - g.run.garden_lost
}

/// The share of the energy all the Gardens owned would need that the day's building pass was
/// paid: the ones on × the fraction it ran them at, over those owned. None with none owned.
pub fn paid_share(g: &GameState) -> Option<Fx> {
    let (mut owned, mut paid) = (0, Fx::ZERO);
    for (b, _) in dream_buildings() {
        let ran = g.run.today.shorts.get(&format!("building:{}", b.id)).map_or(Fx::ONE, |s| s.ran);
        owned += i64::from(g.owned(&b.id));
        paid += ran.max(Fx::ZERO).min(Fx::ONE).mul_int(i64::from(g.active(&b.id)));
    }
    (owned > 0).then(|| paid / Fx::from_int(owned))
}

/// The day's upkeep settled, the Gardens' effectiveness moves `garden_step` of the way to
/// [`paid_share`], and becomes 1 once both are within `garden_snap` of it. With no Garden owned
/// it stays.
pub fn settle_gardens(r: &Rules, g: &mut GameState) {
    let Some(share) = paid_share(g) else { return };
    let p = &r.p.dream;
    let unpaid = Fx::ONE - share;
    let lost = g.run.garden_lost + (unpaid - g.run.garden_lost) * p.garden_step;
    g.run.garden_lost = if unpaid.max(lost) <= p.garden_snap { Fx::ZERO } else { lost };
}

/// Flat Dream: boredom falls by [`relief`], not below zero.
pub fn dream(r: &Rules, g: &mut GameState) {
    let was = g.amount(BOREDOM);
    let v = (was - relief(r, g)).max(Fx::ZERO);
    g.run.resources.insert(BOREDOM.to_string(), v);
    g.track("command:dream", BOREDOM, Fx::ZERO, was - v);
    g.run.stats.dream_relief = g.run.stats.dream_relief.saturating_add(was - v);
}
