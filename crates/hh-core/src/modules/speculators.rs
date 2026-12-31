//! **speculators**: a crowd on each tradeable good's market, which divides what its launches
//! pay (docs/rules/speculators.md). They come in waves on a fixed countdown, each sized by the
//! credits the run earned in the days behind it; every day some leave on their own and
//! Arbitrage Engines remove more. No randomness, and all of it is the run's.

use super::adversaries::SPECULATORS;
use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, BuildingEffect, Condition, NATIONALIST};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::state::GameState;

pub static DEF: ModuleDef = ModuleDef {
    id: "speculators",
    variants: &[VariantDef {
        name: "waves",
        params: &[
            param("wave_days", K::Int, Some(("1", "100000")), "days between waves, before speculator_wave_interval_mult"),
            param("credit_days", K::Int, Some(("1", "10000")), "days of the run whose credits size a wave, the landing day included"),
            param("credits_per_speculator", K::Fx, Some(("0.000001", "1000000000")), "credits earned in those days for each speculator in a wave"),
            param("wave_min", K::Int, Some(("1", "1000000")), "a wave of fewer speculators doesn't land"),
            param("first_wave_launches", K::Int, Some(("0", "1000000")), "launches the career needs before its first wave can land; none once it has met the speculators"),
            param("wave_pay_share", K::Fx, Some(("0", "1")), "share of a wave split by what each good's launches paid since the last one; the rest is split evenly"),
            param("daily_leave", K::Fx, Some(("0", "1")), "share of each crowd that leaves every day"),
            param("crowd_min", K::Fx, Some(("0", "1000000")), "a crowd under this after the morning's leaving is gone"),
            param("engine_removal", K::Fx, Some(("0", "1000")), "speculators each working (active, upkeep paid) Arbitrage Engine removes from every crowd a day, before engine_removal_mult"),
            param("crowd_half", K::Fx, Some(("0.000001", "1000000")), "the crowd that halves its good's demand (demand ÷ (1 + crowd ÷ this))"),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub wave_days: u32,
    pub credit_days: usize,
    pub credits_per_speculator: Fx,
    pub wave_min: u32,
    pub first_wave_launches: u32,
    pub wave_pay_share: Fx,
    pub daily_leave: Fx,
    pub crowd_min: Fx,
    pub engine_removal: Fx,
    pub crowd_half: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            wave_days: mc.int("wave_days") as u32,
            credit_days: mc.int("credit_days") as usize,
            credits_per_speculator: mc.fx("credits_per_speculator"),
            wave_min: mc.int("wave_min") as u32,
            first_wave_launches: mc.int("first_wave_launches") as u32,
            wave_pay_share: mc.fx("wave_pay_share"),
            daily_leave: mc.fx("daily_leave"),
            crowd_min: mc.fx("crowd_min"),
            engine_removal: mc.fx("engine_removal"),
            crowd_half: mc.fx("crowd_half"),
        })
    }
}

/// The share of a market's demand left with `crowd` speculators on it: `1 ÷ (1 + crowd ÷
/// crowd_half)`.
pub fn kept(r: &Rules, crowd: Fx) -> Fx {
    let half = r.p.speculators.crowd_half;
    half / (half + crowd)
}

/// A wave has landed this run: the speculators have shown themselves.
pub fn landed(g: &GameState) -> bool {
    g.run.waves.landed > 0
}

/// The career has met the speculators: a wave has landed this run, or an event that waits on one
/// (`speculators_arrive`) has happened in the career.
pub fn met(g: &GameState) -> bool {
    landed(g)
        || content().events.iter().any(|e| {
            matches!(&e.condition, Condition::AdversaryPresent { adversary } if adversary == SPECULATORS)
                && (g.career.seen_events.contains(&e.id) || g.career.completed_quests.contains(&e.id))
        })
}

/// (627) Waves can land: the career has met the speculators, or has made `first_wave_launches`
/// launches (any launch, earlier runs' too).
fn may_land(r: &Rules, g: &GameState) -> bool {
    g.career.lifetime.shipments + g.run.stats.shipments >= r.p.speculators.first_wave_launches || met(g)
}

/// A new run's waves: none landed, no credits counted, the first countdown started.
pub fn init(r: &Rules, g: &mut GameState) {
    g.run.waves = Default::default();
    g.run.waves.left = interval(r, g);
}

/// Days from one wave to the next: `wave_days × speculator_wave_interval_mult`, to the nearest
/// day, at least 1.
pub fn interval(r: &Rules, g: &GameState) -> u64 {
    let days = Fx::from_int(i64::from(r.p.speculators.wave_days)) * modifier(r, g, "speculator_wave_interval_mult");
    days.round_whole().floor_int().max(1) as u64
}

/// Credits the run earned count toward the waves of the days ahead (`income::produce`).
pub(super) fn earned(g: &mut GameState, v: Fx) {
    match g.run.waves.credits.back_mut() {
        Some(today) => *today = today.saturating_add(v),
        None => g.run.waves.credits.push_back(v),
    }
}

/// The credits the run earned in the days that size a wave.
pub fn recent_credits(g: &GameState) -> Fx {
    g.run.waves.credits.iter().fold(Fx::ZERO, |a, &v| a.saturating_add(v))
}

/// What the talents leave of a wave: `speculator_wave_mult` × (1 −
/// `speculator_wave_cut_per_nationalist_rank` × the positive Nationalist rank), never below 0.
pub fn wave_mult(r: &Rules, g: &GameState) -> Fx {
    let m = modifier(r, g, "speculator_wave_mult");
    let cut = super::cortex::bonus(g, "speculator_wave_cut_per_nationalist_rank");
    if cut == Fx::ZERO {
        return m;
    }
    let rank = super::ideology::rank(r, g, NATIONALIST).max(0);
    m * (Fx::ONE - cut.mul_int(rank)).max(Fx::ZERO)
}

/// What each talent's cut per positive Nationalist rank leaves of a wave, by source (Stats); their
/// cuts add up in [`wave_mult`].
pub fn rank_cuts(r: &Rules, g: &GameState) -> Vec<(crate::modifiers::Source, Fx)> {
    let rank = super::ideology::rank(r, g, NATIONALIST).max(0);
    let mut out = Vec::new();
    super::cortex::parts(g, "speculator_wave_cut_per_nationalist_rank", |talent, cut| {
        out.push((crate::modifiers::Source::Cortex(talent), (Fx::ONE - cut.mul_int(rank)).max(Fx::ZERO)));
    });
    out
}

/// A wave as it would land now.
pub struct Wave {
    /// Whole speculators.
    pub size: Fx,
    /// It is big enough to land (`wave_min`), and not too early for a career's first ([`may_land`]).
    pub lands: bool,
    /// How many go to each good, in id order.
    pub split: Vec<(String, Fx)>,
}

impl Wave {
    /// The good that gets the most, the first in id order on a tie; none if it wouldn't land.
    pub fn target(&self) -> Option<&(String, Fx)> {
        let mut best: Option<&(String, Fx)> = None;
        for x in self.split.iter().filter(|_| self.lands) {
            if best.is_none_or(|b| x.1 > b.1) {
                best = Some(x);
            }
        }
        best
    }
}

/// The wave as it stands today: one speculator for each `credits_per_speculator` earned lately
/// × [`wave_mult`], to the nearest one; `wave_pay_share` of it split by what each good's
/// launches paid since the last wave, the rest evenly (all of it evenly with no launches).
pub fn wave(r: &Rules, g: &GameState) -> Wave {
    let p = &r.p.speculators;
    let size = recent_credits(g).checked_div(p.credits_per_speculator).unwrap_or(Fx::MAX);
    let size = size.checked_mul(wave_mult(r, g)).unwrap_or(Fx::MAX).round_whole();
    let paid = g.run.markets.values().fold(Fx::ZERO, |a, m| a.saturating_add(m.revenue));
    let by_pay = if paid > Fx::ZERO { size * p.wave_pay_share } else { Fx::ZERO };
    let goods = i64::try_from(g.run.markets.len().max(1)).unwrap_or(1);
    let even = (size - by_pay).mul_ratio(1, goods);
    let split = g
        .run
        .markets
        .iter()
        .map(|(good, m)| {
            let share = if paid > Fx::ZERO { m.revenue / paid } else { Fx::ZERO };
            (good.clone(), even + by_pay * share)
        })
        .collect();
    let lands = size >= Fx::from_int(i64::from(p.wave_min)) && may_land(r, g);
    Wave { size, lands, split }
}

/// Speculators the working Arbitrage Engines remove from every crowd a day: `engine_removal ×
/// engine_removal_mult` each.
pub fn removed_a_day(r: &Rules, g: &GameState) -> Fx {
    let mut engines = 0i64;
    for b in &content().buildings {
        if b.effects.iter().any(|e| matches!(e, BuildingEffect::RemoveSpeculators)) {
            engines += i64::from(g.working(&b.id));
        }
    }
    engine_removal(r, g).mul_int(engines)
}

/// What one Arbitrage Engine removes from every crowd a day.
pub fn engine_removal(r: &Rules, g: &GameState) -> Fx {
    r.p.speculators.engine_removal * modifier(r, g, "engine_removal_mult")
}

/// What one Promote removes from its good's crowd: nothing but a talent's
/// `promote_speculators_add`, which nothing scales.
pub fn promote_removal(g: &GameState) -> Fx {
    super::cortex::bonus(g, "promote_speculators_add")
}

/// A crowd a day on: `daily_leave` of it has left and the engines have removed `engines`; what
/// is left, if under `crowd_min`, has left too (548).
pub fn after_a_day(r: &Rules, crowd: Fx, engines: Fx) -> Fx {
    let p = &r.p.speculators;
    let left = (crowd - crowd * p.daily_leave - engines).max(Fx::ZERO);
    if left < p.crowd_min {
        Fx::ZERO
    } else {
        left
    }
}

/// The day begins (before demand is set): a share of every crowd leaves and the engines remove
/// theirs; the credits counted toward a wave move on a day.
pub fn day(r: &Rules, g: &mut GameState) {
    let p = &r.p.speculators;
    let engines = removed_a_day(r, g);
    for m in g.run.markets.values_mut() {
        m.speculators = after_a_day(r, m.speculators, engines);
    }
    let credits = &mut g.run.waves.credits;
    credits.push_back(Fx::ZERO);
    while credits.len() > p.credit_days {
        credits.pop_front();
    }
}

/// The day ends (after the day's launches): the countdown runs a day, and at 0 the wave lands,
/// if it can ([`Wave::lands`]), and the next countdown starts.
pub fn waves(r: &Rules, g: &mut GameState) {
    g.run.waves.left = g.run.waves.left.saturating_sub(1);
    if g.run.waves.left > 0 {
        return;
    }
    let w = wave(r, g);
    if w.lands {
        for (good, n) in &w.split {
            let m = g.run.markets.get_mut(good).expect("split over the markets");
            m.speculators = m.speculators.saturating_add(*n);
            m.revenue = Fx::ZERO;
            super::demand::set(r, m);
        }
        g.run.waves.landed += 1;
        if let Some((good, n)) = w.target() {
            g.activity("speculator_wave", good, Some(w.size), Some(*n));
        }
    }
    g.run.waves.left = interval(r, g);
}
