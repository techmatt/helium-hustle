//! **demand**: each tradeable good's demand, from gradient noise, speculator
//! pools, launch saturation, Promote and coupling
//! (docs/rules/demand.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, BuildingEffect};
use crate::fx::Fx;
use crate::hash::lattice;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::state::{GameState, Market};

const NOISE: &str = "demand_noise";
const SPECULATORS: &str = "speculators";
/// A burst's splash shares, one draw per other good.
const SPLASH: &str = "speculator_splash";
const SATURATION: &str = "launch_saturation";

pub static DEF: ModuleDef = ModuleDef {
    id: "demand",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param("min_demand", K::Fx, Some(("0", "10")), "demand floor"),
            param("max_demand", K::Fx, Some(("0", "10")), "demand ceiling before demand_ceiling modifiers"),
            param("base_demand", K::Fx, Some(("0", "10")), "demand with every force at zero"),
            param("noise_amplitude", K::Fx, Some(("0", "10")), "the noise term's largest swing either way"),
            param("noise_freq_min", K::Fx, Some(("0", "100")), "lowest per-good noise frequency (cycles per day)"),
            param("noise_freq_max", K::Fx, Some(("0", "100")), "highest per-good noise frequency"),
            param("noise_octave_freqs", K::FxList, Some(("0", "1000")), "each octave's frequency multiplier"),
            param("noise_octave_gains", K::FxList, Some(("0", "1000")), "each octave's weight"),
            param("speculator_max_suppression", K::Fx, Some(("0", "10")), "demand a pool suppresses as it grows without bound"),
            param("speculator_half_point", K::Fx, Some(("0.000001", "1000000")), "pool size that suppresses half the maximum"),
            param("speculator_decay", K::Fx, Some(("0", "1")), "fraction of each pool gone per day"),
            param("burst_interval_min", K::Int, Some(("1", "100000")), "fewest days between speculator bursts"),
            param("burst_interval_max", K::Int, Some(("1", "100000")), "most days between speculator bursts"),
            param("burst_size_min", K::Int, Some(("0", "1000000")), "smallest burst before growth"),
            param("burst_size_max", K::Int, Some(("0", "1000000")), "largest burst before growth"),
            param("burst_growth", K::Fx, Some(("1", "10")), "each burst this run multiplies the next one's size by this"),
            param("splash_per_speculator", K::Fx, Some(("0", "10")), "draft: a burst's splash scale per speculator present (splash_scale = min(splash_max, this × count))"),
            param("splash_max", K::Fx, Some(("0", "10")), "draft: the most a burst's splash scale reaches"),
            param("splash_share_min", K::Fx, Some(("0", "10")), "draft: least of the splash each other good's pool gets (a draw per good)"),
            param("splash_share_max", K::Fx, Some(("0", "10")), "draft: most of the splash each other good's pool gets"),
            param("arbitrage_decay_per_engine", K::Fx, Some(("0", "1000")), "speculators each working (active, upkeep paid) Arbitrage Engine removes from every pool per day"),
            param("promote_effect", K::Fx, Some(("0", "10")), "demand one Promote adds, before promote_effectiveness_mult"),
            param("promote_decay", K::Fx, Some(("0", "10")), "promote effect lost per day"),
            param("promote_lift", K::Fx, Some(("0", "10")), "share of a good's background demand (base_demand + noise) its promote term may add beyond what speculators take"),
            param("promote_speculator_dampening", K::Fx, Some(("0", "1")), "a Promote multiplies its good's speculator pool by this"),
            param("promote_speculator_weakening", K::Fx, Some(("0", "100")), "draft: how much each speculator here weakens Promote (its term × 1 / (1 + this × count × promote_weakening_mult))"),
            param("saturation_min", K::Fx, Some(("0", "10")), "least demand a launch takes from its good"),
            param("saturation_max", K::Fx, Some(("0", "10")), "most demand a launch takes from its good"),
            param("saturation_decay", K::Fx, Some(("0", "10")), "launch saturation lost per day"),
            param("coupling_fraction", K::Fx, Some(("0", "10")), "share of the other goods' promote effect a good gains"),
            param("tier_bounds", K::FxList, Some(("0", "10")), "demand bounds between the LOW / MEDIUM / HIGH / VERY HIGH labels"),
        ],
        rng: &[NOISE, SPECULATORS, SPLASH, SATURATION],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub min_demand: Fx,
    pub max_demand: Fx,
    pub base_demand: Fx,
    pub noise_amplitude: Fx,
    pub noise_freq_min: Fx,
    pub noise_freq_max: Fx,
    pub noise_octave_freqs: Vec<Fx>,
    pub noise_octave_gains: Vec<Fx>,
    pub speculator_max_suppression: Fx,
    pub speculator_half_point: Fx,
    pub speculator_decay: Fx,
    pub burst_interval_min: u32,
    pub burst_interval_max: u32,
    pub burst_size_min: u32,
    pub burst_size_max: u32,
    pub burst_growth: Fx,
    pub splash_per_speculator: Fx,
    pub splash_max: Fx,
    pub splash_share_min: Fx,
    pub splash_share_max: Fx,
    pub arbitrage_decay_per_engine: Fx,
    pub promote_effect: Fx,
    pub promote_decay: Fx,
    pub promote_lift: Fx,
    pub promote_speculator_dampening: Fx,
    pub promote_speculator_weakening: Fx,
    pub saturation_min: Fx,
    pub saturation_max: Fx,
    pub saturation_decay: Fx,
    pub coupling_fraction: Fx,
    pub tier_bounds: Vec<Fx>,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let u = |n: &str| mc.int(n) as u32;
        let p = Params {
            min_demand: mc.fx("min_demand"),
            max_demand: mc.fx("max_demand"),
            base_demand: mc.fx("base_demand"),
            noise_amplitude: mc.fx("noise_amplitude"),
            noise_freq_min: mc.fx("noise_freq_min"),
            noise_freq_max: mc.fx("noise_freq_max"),
            noise_octave_freqs: mc.fx_list("noise_octave_freqs"),
            noise_octave_gains: mc.fx_list("noise_octave_gains"),
            speculator_max_suppression: mc.fx("speculator_max_suppression"),
            speculator_half_point: mc.fx("speculator_half_point"),
            speculator_decay: mc.fx("speculator_decay"),
            burst_interval_min: u("burst_interval_min"),
            burst_interval_max: u("burst_interval_max"),
            burst_size_min: u("burst_size_min"),
            burst_size_max: u("burst_size_max"),
            burst_growth: mc.fx("burst_growth"),
            splash_per_speculator: mc.fx("splash_per_speculator"),
            splash_max: mc.fx("splash_max"),
            splash_share_min: mc.fx("splash_share_min"),
            splash_share_max: mc.fx("splash_share_max"),
            arbitrage_decay_per_engine: mc.fx("arbitrage_decay_per_engine"),
            promote_effect: mc.fx("promote_effect"),
            promote_decay: mc.fx("promote_decay"),
            promote_lift: mc.fx("promote_lift"),
            promote_speculator_dampening: mc.fx("promote_speculator_dampening"),
            promote_speculator_weakening: mc.fx("promote_speculator_weakening"),
            saturation_min: mc.fx("saturation_min"),
            saturation_max: mc.fx("saturation_max"),
            saturation_decay: mc.fx("saturation_decay"),
            coupling_fraction: mc.fx("coupling_fraction"),
            tier_bounds: mc.fx_list("tier_bounds"),
        };
        let mut bad = Vec::new();
        let gains: Fx = p.noise_octave_gains.iter().copied().sum();
        if p.noise_octave_freqs.len() != p.noise_octave_gains.len() || gains <= Fx::ZERO {
            bad.push("noise_octave_freqs and noise_octave_gains: one gain per octave, some positive");
        }
        let ordered = [
            (p.min_demand, p.max_demand),
            (p.noise_freq_min, p.noise_freq_max),
            (p.saturation_min, p.saturation_max),
            (p.splash_share_min, p.splash_share_max),
        ];
        if ordered.iter().any(|(lo, hi)| lo > hi)
            || p.burst_interval_min > p.burst_interval_max
            || p.burst_size_min > p.burst_size_max
        {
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

/// The good's noise term on `day`: the octaves' weighted mean, times the amplitude.
pub fn noise(r: &Rules, m: &Market, day: u64) -> Fx {
    let p = &r.p.demand;
    let x = m.noise_freq.mul_int(day as i64);
    let mut sum = Fx::ZERO;
    let mut weight = Fx::ZERO;
    for (o, (&f, &w)) in p.noise_octave_freqs.iter().zip(&p.noise_octave_gains).enumerate() {
        sum += gradient_noise(m.noise_key, o as u64, x * f) * w;
        weight += w;
    }
    (sum / weight).max(-Fx::ONE).min(Fx::ONE) * p.noise_amplitude
}

/// Demand a pool of `n` speculators suppresses: `max × n / (n + half_point)`.
pub fn suppression(r: &Rules, n: Fx) -> Fx {
    let p = &r.p.demand;
    p.speculator_max_suppression * (n / (n + p.speculator_half_point))
}

/// The demand ceiling: `max_demand` times every `demand_ceiling` modifier.
pub fn ceiling(r: &Rules, g: &GameState) -> Fx {
    r.p.demand.max_demand * modifier(r, g, "demand_ceiling")
}

/// (310) The share of its term Promote keeps with the speculators here: `1 / (1 +
/// promote_speculator_weakening × count × promote_weakening_mult)` (Speculator Analysis
/// softens it), 1 with none here.
pub fn promote_strength(r: &Rules, g: &GameState) -> Fx {
    let n = super::attention::count(g, super::attention::SPECULATORS);
    if n == 0 {
        return Fx::ONE;
    }
    let w = r.p.demand.promote_speculator_weakening * modifier(r, g, "promote_weakening_mult");
    Fx::ONE / (Fx::ONE + w.mul_int(i64::from(n)))
}

/// Sets every good's demand for the day from its forces.
fn compute(r: &Rules, g: &mut GameState) {
    let p = &r.p.demand;
    let ceil = ceiling(r, g);
    let day = g.run.day;
    // The talents' `promote_lift_mult` raises how far Promote lifts.
    let promote_lift_mult = modifier(r, g, "promote_lift_mult");
    let promotes: Vec<(String, Fx)> = g.run.markets.iter().map(|(k, m)| (k.clone(), m.promote)).collect();
    let goods: Vec<String> = g.run.markets.keys().cloned().collect();
    let weak = promote_strength(r, g);
    for good in goods {
        let coupling: Fx = promotes.iter().filter(|(k, _)| *k != good).map(|(_, v)| *v).sum();
        let m = &g.run.markets[&good];
        // Promote is a counter that can also lift a little (Matt, 191): its term
        // counts up to what speculators take, plus `promote_lift` (× the
        // talents' `promote_lift_mult`) of the background. Launch saturation comes off after that limit.
        // 310: the speculators here weaken it (`promote_strength`), after the limit.
        let background = p.base_demand + noise(r, m, day);
        let taken = suppression(r, m.speculators);
        let lift = (background * p.promote_lift * promote_lift_mult).max(Fx::ZERO);
        let stored = m.promote + coupling * p.coupling_fraction;
        let promote = stored.min(taken + lift) * weak;
        let raw = background - taken + promote - m.saturation;
        let clamp = |x: Fx| x.max(p.min_demand).min(ceil.max(p.min_demand));
        let d = clamp(raw);
        // The read's counterfactual: no speculators, so nothing taken nor weakened.
        let clean = clamp(background + stored.min(lift) - m.saturation);
        let m = g.run.markets.get_mut(&good).expect("listed");
        m.demand = d;
        m.clean = clean;
    }
}

/// A new run's markets: fresh noise frequencies and keys, empty pools, the
/// first burst's countdown rolled, and day 0's demand.
pub fn init(r: &Rules, g: &mut GameState) {
    let p = &r.p.demand;
    g.run.markets.clear();
    for good in super::shipments::goods(r) {
        let noise_freq = g.stream(NOISE).fx_in(p.noise_freq_min, p.noise_freq_max);
        let noise_key = g.stream(NOISE).below(u32::MAX) as u64;
        g.run.markets.insert(
            good,
            Market {
                demand: Fx::ZERO,
                noise_freq,
                noise_key,
                speculators: Fx::ZERO,
                speculators_seen: false,
                saturation: Fx::ZERO,
                promote: Fx::ZERO,
                revenue: Fx::ZERO,
                clean: Fx::ZERO,
            },
        );
    }
    g.run.bursts = 0;
    g.run.burst_charge = Fx::ZERO;
    g.run.burst_interval = burst_interval(r, g);
    compute(r, g);
}

/// Countdown days to the next burst: uniform in the interval, times
/// `speculator_burst_interval_mult`.
fn burst_interval(r: &Rules, g: &mut GameState) -> u64 {
    let p = &r.p.demand;
    let days = g.stream(SPECULATORS).int_in(p.burst_interval_min, p.burst_interval_max);
    let m = modifier(r, g, "speculator_burst_interval_mult");
    (Fx::from_int(days as i64) * m).floor_int().max(1) as u64
}

/// The daily demand update (before any building or program runs): the adversaries' day
/// (`attention::day`), then pools decay (proportionally, more slowly as the speculator
/// Attention grows (306), plus each Arbitrage Engine's flat amount), promote and
/// saturation fade, then demand is set.
pub fn update(r: &Rules, g: &mut GameState) {
    super::attention::day(r, g);
    let p = &r.p.demand;
    let mut engines = 0i64;
    for b in &content().buildings {
        if b.effects.iter().any(|e| matches!(e, BuildingEffect::SpeculatorDecay)) {
            engines += g.working(&b.id) as i64;
        }
    }
    let flat = p.arbitrage_decay_per_engine.mul_int(engines);
    // 306: the speculators' effect, their pools, fades more slowly as their Attention grows.
    let share = p.speculator_decay / super::attention::slow(r, g, super::attention::SPECULATORS);
    // 271: the Broadcast Tower's daily nudge to every market's promote term, after the fade.
    let nudge = super::projects::demand_nudge(g);
    for m in g.run.markets.values_mut() {
        let decay = m.speculators * share + flat;
        m.speculators = (m.speculators - decay).max(Fx::ZERO);
        m.promote = (m.promote - p.promote_decay).max(Fx::ZERO) + nudge;
        m.saturation = (m.saturation - p.saturation_decay).max(Fx::ZERO);
    }
    compute(r, g);
}

/// A burst's splash scale with `count` speculators present:
/// `min(splash_max, splash_per_speculator × count)`.
pub fn splash_scale(r: &Rules, count: u32) -> Fx {
    let p = &r.p.demand;
    p.splash_per_speculator.mul_int(i64::from(count)).min(p.splash_max)
}

/// Days until the next burst at today's countdown speed (the speculators' countdown, 306).
pub fn burst_countdown(r: &Rules, g: &GameState) -> u64 {
    let left = Fx::from_int(i64::try_from(g.run.burst_interval).unwrap_or(i64::MAX)) - g.run.burst_charge;
    super::attention::days_left(left, super::attention::speed(r, g, super::attention::SPECULATORS))
}

/// The good leading the next burst's draw so far: the most shipment revenue since the
/// last burst (the first such in id order); none without revenue (Threat Forecasting).
pub fn burst_leader(g: &GameState) -> Option<String> {
    let mut best: Option<(&String, Fx)> = None;
    for (good, m) in &g.run.markets {
        if m.revenue > Fx::ZERO && best.is_none_or(|(_, v)| m.revenue > v) {
            best = Some((good, m.revenue));
        }
    }
    best.map(|(g, _)| g.clone())
}

/// After shipments: the burst countdown runs `speed` countdown days (306: faster as the
/// speculator Attention grows); when it runs out, a speculator burst (its target drawn in
/// proportion to each good's revenue since the last burst; no revenue, no burst) and the
/// next countdown is rolled.
pub fn bursts(r: &Rules, g: &mut GameState) {
    let p = &r.p.demand;
    let speed = super::attention::speed(r, g, super::attention::SPECULATORS);
    g.run.burst_charge = g.run.burst_charge.saturating_add(speed);
    if g.run.burst_charge >= Fx::from_int(i64::try_from(g.run.burst_interval).unwrap_or(i64::MAX)) {
        let total: Fx = g.run.markets.values().map(|m| m.revenue).sum();
        // Bursts land only while some speculator is here (attention.md), scaled by
        // the count.
        let count = super::attention::count(g, super::attention::SPECULATORS);
        if total > Fx::ZERO && count > 0 {
            let one = u32::try_from(Fx::ONE.steps()).expect("scale fits u32");
            let k = g.stream(SPECULATORS).below(one);
            let at = total.mul_ratio(k as i64, one as i64);
            let mut acc = Fx::ZERO;
            let mut target = None;
            for (good, m) in &g.run.markets {
                acc += m.revenue;
                if m.revenue > Fx::ZERO && at < acc {
                    target = Some(good.clone());
                    break;
                }
            }
            let target = target.expect("a positive total has a target");
            let size = g.stream(SPECULATORS).int_in(p.burst_size_min, p.burst_size_max);
            let growth = p.burst_growth.pow_int(g.run.bursts as i64).unwrap_or(Fx::MAX);
            let add = Fx::from_int(size as i64)
                .checked_mul(growth)
                .and_then(|a| a.checked_mul(Fx::from_int(i64::from(count))))
                .unwrap_or(Fx::MAX);
            let m = g.run.markets.get_mut(&target).expect("drawn from markets");
            m.speculators = m.speculators.saturating_add(add);
            m.speculators_seen |= m.speculators > Fx::ZERO;
            // Splash: every other good (id order, one draw each) gains
            // `add × splash_scale × u`, u uniform in the share range.
            let splash = add.checked_mul(splash_scale(r, count)).unwrap_or(Fx::MAX);
            let others: Vec<String> = g.run.markets.keys().filter(|k| **k != target).cloned().collect();
            let mut splashed = Fx::ZERO;
            for good in others {
                let u = g.stream(SPLASH).fx_in(p.splash_share_min, p.splash_share_max);
                let v = splash.checked_mul(u).unwrap_or(Fx::MAX);
                let m = g.run.markets.get_mut(&good).expect("a market key");
                m.speculators = m.speculators.saturating_add(v);
                m.speculators_seen |= m.speculators > Fx::ZERO;
                splashed = splashed.saturating_add(v);
            }
            g.run.bursts += 1;
            g.activity("speculator_burst", &target, Some(add), Some(splashed));
            for m in g.run.markets.values_mut() {
                m.revenue = Fx::ZERO;
            }
        }
        g.run.burst_charge = Fx::ZERO;
        g.run.burst_interval = burst_interval(r, g);
    }
}

/// A launch of `good` paying `pay`: its saturation rises by a draw in the
/// saturation range; the revenue counts toward the next burst's target.
pub fn on_launch(r: &Rules, g: &mut GameState, good: &str, pay: Fx) {
    let p = &r.p.demand;
    let hit = g.stream(SATURATION).fx_in(p.saturation_min, p.saturation_max);
    if let Some(m) = g.run.markets.get_mut(good) {
        m.saturation += hit;
        m.revenue = m.revenue.saturating_add(pay);
    }
}

/// Promote: the good's promote effect rises; its speculator pool is damped.
pub fn promote(r: &Rules, g: &mut GameState, good: &str) {
    let p = &r.p.demand;
    let add = p.promote_effect * modifier(r, g, "promote_effectiveness_mult");
    g.run.stats.promotes += 1;
    if let Some(m) = g.run.markets.get_mut(good) {
        m.promote += add;
        m.speculators = m.speculators * p.promote_speculator_dampening;
    }
}

/// The demand labels shown before Market Awareness, lowest first; the config's
/// `tier_bounds` holds one bound between each two (checked at load).
pub const TIERS: &[&str] = &["LOW", "MEDIUM", "HIGH", "VERY HIGH"];

/// The label shown before Market Awareness: the index in [`TIERS`] of the first
/// tier bound above `demand`.
pub fn tier(r: &Rules, demand: Fx) -> usize {
    r.p.demand.tier_bounds.iter().filter(|&&b| demand >= b).count()
}
