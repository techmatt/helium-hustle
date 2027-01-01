//! **demand**: what Earth pays for each tradeable good. Each good's market has one number of
//! its own, its demand level: a launch lowers it, a Promote closes part of its gap to `promote_level_max`, and it
//! drifts back to its resting level. Demand is that level × the day's market swing, divided
//! among the speculators on the market (docs/rules/demand.md; the crowds: `speculators`).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::hash::lattice;
use crate::modifiers::modifier;
use crate::rng::Stream;
use crate::rules::Rules;
use crate::state::{GameState, Market};

/// The swings' draws (`rng.rs`): one stream for each timeline, run and good.
const NOISE: &str = "demand_noise";

pub static DEF: ModuleDef = ModuleDef {
    id: "demand",
    variants: &[VariantDef {
        name: "level",
        params: &[
            param("min_demand", K::Fx, Some(("0", "10")), "demand floor"),
            param("max_demand", K::Fx, Some(("0", "10")), "the demand ceiling"),
            param(
                "rest_level",
                K::Fx,
                Some(("0", "1")),
                "the demand level a market starts a run at and drifts back to",
            ),
            param("level_drift", K::Fx, Some(("0", "1")), "share of its gap to rest_level a level closes each day"),
            param(
                "launch_level_mult",
                K::Fx,
                Some(("0", "1")),
                "each launch of a good multiplies its level by this, after paying",
            ),
            param(
                "promote_gap_share",
                K::Fx,
                Some(("0", "1")),
                "share of its gap to promote_level_max a level closes with each Promote, before promote_effectiveness_mult",
            ),
            param(
                "promote_level_max",
                K::Fx,
                Some(("1", "10")),
                "the level a Promote pulls toward; nothing else takes a level past 1",
            ),
            param(
                "swing_amplitude",
                K::Fx,
                Some(("0", "1")),
                "the market swing's largest move either way, as a share of demand",
            ),
            param("noise_freq_min", K::Fx, Some(("0", "100")), "lowest per-good swing frequency (cycles per day)"),
            param("noise_freq_max", K::Fx, Some(("0", "100")), "highest per-good swing frequency"),
            param("noise_octave_freqs", K::FxList, Some(("0", "1000")), "each octave's frequency multiplier"),
            param("noise_octave_gains", K::FxList, Some(("0", "1000")), "each octave's weight"),
            param(
                "tier_bounds",
                K::FxList,
                Some(("0", "10")),
                "demand bounds between the LOW / MEDIUM / HIGH / VERY HIGH labels",
            ),
            param(
                "history_days",
                K::Int,
                Some(("2", "1000")),
                "days a good's demand chart covers, today included (display only)",
            ),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub min_demand: Fx,
    pub max_demand: Fx,
    pub rest_level: Fx,
    pub level_drift: Fx,
    pub launch_level_mult: Fx,
    pub promote_gap_share: Fx,
    pub promote_level_max: Fx,
    pub swing_amplitude: Fx,
    pub noise_freq_min: Fx,
    pub noise_freq_max: Fx,
    pub noise_octave_freqs: Vec<Fx>,
    pub noise_octave_gains: Vec<Fx>,
    pub tier_bounds: Vec<Fx>,
    pub history_days: usize,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let p = Params {
            min_demand: mc.fx("min_demand"),
            max_demand: mc.fx("max_demand"),
            rest_level: mc.fx("rest_level"),
            level_drift: mc.fx("level_drift"),
            launch_level_mult: mc.fx("launch_level_mult"),
            promote_gap_share: mc.fx("promote_gap_share"),
            promote_level_max: mc.fx("promote_level_max"),
            swing_amplitude: mc.fx("swing_amplitude"),
            noise_freq_min: mc.fx("noise_freq_min"),
            noise_freq_max: mc.fx("noise_freq_max"),
            noise_octave_freqs: mc.fx_list("noise_octave_freqs"),
            noise_octave_gains: mc.fx_list("noise_octave_gains"),
            tier_bounds: mc.fx_list("tier_bounds"),
            history_days: mc.int("history_days") as usize,
        };
        let mut bad = Vec::new();
        let gains: Fx = p.noise_octave_gains.iter().copied().sum();
        if p.noise_octave_freqs.len() != p.noise_octave_gains.len() || gains <= Fx::ZERO {
            bad.push("noise_octave_freqs and noise_octave_gains: one gain per octave, some positive");
        }
        if p.min_demand > p.max_demand || p.noise_freq_min > p.noise_freq_max {
            bad.push("each *_min must not exceed its *_max");
        }
        if !p.tier_bounds.windows(2).all(|w| w[0] < w[1]) {
            bad.push("tier_bounds must rise");
        }
        if p.tier_bounds.len() != TIERS.len() - 1 {
            bad.push("tier_bounds needs one bound between each two of the four tier labels (3)");
        }
        if bad.is_empty() {
            Ok(p)
        } else {
            Err(format!("config: modules.demand.params: {}", bad.join("; ")))
        }
    }
}

/// 1D gradient noise with quintic fade for one octave at position `x`
/// (fixed point throughout): about -1..=1.
fn gradient_noise(key: u64, octave: u64, x: Fx) -> Fx {
    let i = x.floor_int();
    let t = x - Fx::from_int(i);
    // Lattice gradients in -2..=2, which makes one octave span about -1..=1.
    let grad = |j: i64| {
        let span = Fx::from_int(4).steps() as u64 + 1;
        Fx::from_int(-2).plus_steps((lattice(key, octave, j) % span) as i64)
    };
    let v0 = grad(i) * t;
    let v1 = grad(i + 1) * (t - Fx::ONE);
    // Quintic fade: t^3 (t (6t - 15) + 10).
    let fade = t * t * t * (t * (t.mul_int(6) - Fx::from_int(15)) + Fx::from_int(10));
    v0 + fade * (v1 - v0)
}

/// The good's market swing on `day`, a factor around 1: 1 + the octaves' weighted mean ×
/// `swing_amplitude`.
pub fn swing(r: &Rules, m: &Market, day: u64) -> Fx {
    let p = &r.p.demand;
    let x = m.noise_freq.mul_int(day as i64);
    let mut sum = Fx::ZERO;
    let mut weight = Fx::ZERO;
    for (o, (&f, &w)) in p.noise_octave_freqs.iter().zip(&p.noise_octave_gains).enumerate() {
        sum += gradient_noise(m.noise_key, o as u64, x * f) * w;
        weight += w;
    }
    Fx::ONE + (sum / weight).max(-Fx::ONE).min(Fx::ONE) * p.swing_amplitude
}

/// Demand at `raw`, between the floor and the ceiling.
fn clamp(r: &Rules, raw: Fx) -> Fx {
    let p = &r.p.demand;
    raw.max(p.min_demand).min(p.max_demand)
}

/// The good's demand with no speculators on its market: `level × swing`, clamped (what a
/// launch would pay without the crowd: `speculator_take`, the Arbitrageur achievement).
pub fn without_speculators(r: &Rules, m: &Market) -> Fx {
    clamp(r, m.level * m.swing)
}

/// Sets the good's demand from its level, swing and crowd: `level × swing ÷ (1 + crowd ÷
/// crowd_half)`, clamped. Called whenever one of them changes, so a launch pays at the level
/// the launch before it left.
pub(crate) fn set(r: &Rules, m: &mut Market) {
    m.demand = clamp(r, m.level * m.swing * super::speculators::kept(r, m.speculators));
}

/// A new run's markets: a fresh swing for each good, the resting level, no speculators. A
/// swing is drawn from the game's seed, the timeline, the run's number in it and the good (634,
/// Matt), so an extra run changes no later timeline's. `run_number` starts over at 1 with a
/// timeline; Act 1's runs, before the calendar, count as timeline 1's.
pub fn init(r: &Rules, g: &mut GameState) {
    let p = &r.p.demand;
    let (timeline, run) = (g.saga.timeline.as_ref().map_or(1, |t| t.number), g.career.run_number);
    g.run.markets.clear();
    g.run.demand_history.clear();
    g.run.level_history.clear();
    for good in super::shipments::goods(r) {
        let mut draws = Stream::new(g.seed, &format!("{NOISE}:{timeline}:{run}:{good}"));
        let noise_freq = draws.fx_in(p.noise_freq_min, p.noise_freq_max);
        let noise_key = draws.below(u32::MAX) as u64;
        let mut m = Market {
            demand: Fx::ZERO,
            noise_freq,
            noise_key,
            swing: Fx::ONE,
            level: p.rest_level,
            speculators: Fx::ZERO,
            revenue: Fx::ZERO,
        };
        m.swing = swing(r, &m, g.run.day);
        set(r, &mut m);
        g.run.markets.insert(good, m);
    }
}

/// Keeps each good's demand and its level (650) as the day before ended, hand launches since in, for its chart
/// (644; display only): the last `history_days` less today, which the market itself holds.
fn note_history(r: &Rules, g: &mut GameState) {
    let run = &mut g.run;
    for (good, m) in &run.markets {
        for (history, now) in [(&mut run.demand_history, m.demand), (&mut run.level_history, m.level)] {
            let days = history.entry(good.clone()).or_default();
            days.push_back(now);
            while days.len() >= r.p.demand.history_days {
                days.pop_front();
            }
        }
    }
}

/// The day's demand (before any building or program runs, after the crowds thin): each level
/// drifts toward `rest_level` and gains completed projects' `demand_nudge` (the Broadcast
/// Tower's: never lifted past 1, never lowered), the swing moves on, and demand is set.
pub fn update(r: &Rules, g: &mut GameState) {
    note_history(r, g);
    let p = &r.p.demand;
    let nudge = super::projects::demand_nudge(g);
    let day = g.run.day;
    for m in g.run.markets.values_mut() {
        m.level += (p.rest_level - m.level) * p.level_drift;
        m.level = m.level.max((m.level + nudge).min(Fx::ONE));
        m.swing = swing(r, m, day);
        set(r, m);
    }
}

/// (513, Matt) The level a market comes back to with no launch or Promote, before and with a
/// `demand_nudge` of `amount` a day: a level that closes `level_drift` of its gap to
/// `rest_level` and then gains `amount` moves exactly as one drifting to `rest_level + amount ÷
/// level_drift` does (both at most 1).
pub fn nudged_rest(r: &Rules, amount: Fx) -> (Fx, Fx) {
    let p = &r.p.demand;
    let up = amount.checked_div(p.level_drift).unwrap_or(Fx::ZERO);
    (p.rest_level, (p.rest_level + up).min(Fx::ONE))
}

/// A launch of `good` that paid `pay`: its level is multiplied by `launch_level_mult`, and
/// the pay counts toward the next wave's split.
pub fn on_launch(r: &Rules, g: &mut GameState, good: &str, pay: Fx) {
    if let Some(m) = g.run.markets.get_mut(good) {
        g.run.today.sold_at.0.push((m.level, m.demand));
        m.level = m.level * r.p.demand.launch_level_mult;
        m.revenue = m.revenue.saturating_add(pay);
        set(r, m);
    }
}

/// The share of its gap to `promote_level_max` a level closes with one Promote: `promote_gap_share ×
/// promote_effectiveness_mult`, at most all of it.
pub fn promote_share(r: &Rules, g: &GameState) -> Fx {
    (r.p.demand.promote_gap_share * modifier(r, g, "promote_effectiveness_mult")).min(Fx::ONE)
}

/// Promote: the good's level closes a share of its gap to `promote_level_max` ([`promote_share`]). Its
/// speculators stay, but for what a talent removes (`speculators::promote_removal`).
pub fn promote(r: &Rules, g: &mut GameState, good: &str) {
    g.run.stats.promotes += 1;
    if let Some(m) = g.run.markets.get(good).cloned() {
        let m = promoted(r, g, m);
        g.run.markets.insert(good.to_string(), m);
    }
}

/// Market `m` after one Promote of its good ([`promote`]; the command card's gain).
pub fn promoted(r: &Rules, g: &GameState, mut m: Market) -> Market {
    m.level += (r.p.demand.promote_level_max - m.level) * promote_share(r, g);
    m.speculators = (m.speculators - super::speculators::promote_removal(g)).max(Fx::ZERO);
    set(r, &mut m);
    m
}

/// The demand labels, lowest first, shown before Market Awareness and always a pay's color (644); the config's
/// `tier_bounds` holds one bound between each two (checked at load).
pub const TIERS: &[&str] = &["LOW", "MEDIUM", "HIGH", "VERY HIGH"];

/// A demand's label: the index in [`TIERS`] of the first
/// tier bound above `demand`.
pub fn tier(r: &Rules, demand: Fx) -> usize {
    r.p.demand.tier_bounds.iter().filter(|&&b| demand >= b).count()
}
