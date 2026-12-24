//! **attention**: the adversaries (docs/rules/attention.md, draft). Each adversary has its
//! Attention, kept in the career. The speculators' rises with credits earned and falls by a
//! fraction each day (more slowly through the retirement gap: `gap_fade_slow`); ATLAS's follows the
//! land owned once he has noticed the player (307, [`atlas`]). Every adversary acts on a countdown. Higher speculator
//! Attention runs theirs faster and slows how fast its effect fades, each up to a cap (306);
//! ATLAS's cycle is fixed (477).
//!
//! The speculators are also a count of entities: each day one may arrive, with odds rising
//! as the Attention passes the next one's mark, or one may drift away, with odds rising as
//! the Attention falls below the last one's. Their action is the burst (demand.md).
//! ATLAS, Act 2's rival AI, has no count: [`atlas`] holds his actions and his appeasement.

pub mod atlas;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{Adversary, GameState};

/// The adversaries, fixed ids (like the ideology axes).
pub const SPECULATORS: &str = "speculators";
pub const ATLAS: &str = "atlas";
/// Every adversary.
pub const ADVERSARIES: &[&str] = &[SPECULATORS, ATLAS];
/// The adversaries that are counts of entities with a stored Attention: arrivals, drifts,
/// decay, the gap and Low profile walk this.
pub const ENTITIES: &[&str] = &[SPECULATORS];

/// The random stream for arrivals and departures.
const ARRIVALS: &str = "adversaries";

pub static DEF: ModuleDef = ModuleDef {
    id: "attention",
    variants: &[VariantDef {
        name: "entities",
        params: &[
            param("speculator_per_credit", K::Fx, Some(("0", "1000")), "draft: speculator Attention per credit earned"),
            param("speculator_decay", K::Fx, Some(("0", "1")), "draft: fraction of the speculator Attention gone per day"),
            param("speculator_first", K::Fx, Some(("1", "100000000")), "draft: speculator Attention the first speculator needs (its mark)"),
            param("speculator_mark_power", K::Fx, Some(("0.1", "10")), "draft: the n-th speculator's mark is first × n^this (310: 1 makes the count grow in step with the Attention)"),
            param("speculator_arrive", K::Fx, Some(("0", "1000")), "draft: daily odds of a new speculator per unit of Attention past its mark, as a fraction of the mark"),
            param("speculator_drift", K::Fx, Some(("0", "1000")), "draft: daily odds a speculator drifts away per unit of Attention below the last one's mark, as a fraction of the mark"),
            param("speculator_gap_attention", K::Fx, Some(("1", "100000000")), "draft: speculator Attention that runs the burst countdown one day faster per day (speed = min(gap_cap, 1 + Attention / this))"),
            param("speculator_gap_cap", K::Fx, Some(("1", "100")), "draft: the most the speculator Attention speeds the burst countdown"),
            param("speculator_fade_attention", K::Fx, Some(("1", "100000000")), "draft: speculator Attention that halves how fast pools fade, then a third... (slow = min(fade_cap, 1 + Attention / this))"),
            param("speculator_fade_cap", K::Fx, Some(("1", "100")), "draft: the most the speculator Attention slows the pools' fade"),
            param("gap_fade_slow", K::Fx, Some(("1", "100")), "how many times more slowly the speculators' Attention fades on a retirement gap's day than on a played day (358: 1.6, so an 8-year gap fades what a 5-year one did)"),
            param("atlas_notice_land", K::Fx, Some(("1", "100000000")), "placeholder: land owned past which ATLAS notices the player (the first time each timeline)"),
            param("atlas_stir_land", K::Fx, Some(("0", "100000000")), "placeholder: land owned at which ATLAS's strength starts (0); an action announced with less has no price and no effect"),
            param("atlas_full_land", K::Fx, Some(("1", "100000000")), "placeholder: land owned from which ATLAS is at full strength (1)"),
            param("atlas_interval_days", K::Int, Some(("1", "100000")), "days between ATLAS's actions (Matt: six months)"),
            param("atlas_price_min", K::Fx, Some(("0", "1000000")), "Insight ATLAS asks per day of the interval at strength 0 (Matt)"),
            param("atlas_price_max", K::Fx, Some(("0", "1000000")), "Insight ATLAS asks per day of the interval at strength 1 (Matt)"),
            param("atlas_duration_min", K::Fx, Some(("1", "100000")), "placeholder: days an action's effect lasts at strength 0 (four months)"),
            param("atlas_duration_max", K::Fx, Some(("1", "100000")), "placeholder: days an action's effect lasts at strength 1 (nine months; at most one round of his cycle)"),
            param("atlas_land_rush_min", K::Fx, Some(("0", "1000")), "placeholder: Land rush's peak at strength 0, a share added to the land price"),
            param("atlas_land_rush_max", K::Fx, Some(("0", "1000")), "placeholder: Land rush's peak at strength 1"),
            param("atlas_grid_min", K::Fx, Some(("0", "1")), "placeholder: Grid disruption's peak at strength 0, the share of each day's energy output taken (every energy building's, 377)"),
            param("atlas_grid_max", K::Fx, Some(("0", "1")), "placeholder: Grid disruption's peak at strength 1"),
            param("atlas_frack_min", K::Fx, Some(("0", "1")), "placeholder: Lunar fracking's peak at strength 0, the share of regolith production cut"),
            param("atlas_frack_max", K::Fx, Some(("0", "1")), "placeholder: Lunar fracking's peak at strength 1"),
            param("atlas_pay_cut", K::Fx, Some(("0", "1")), "how much weaker an action is once its price is paid in full (Matt; paid in part, in proportion)"),
        ],
        rng: &[ARRIVALS],
    }],
};

/// The speculators' entity numbers.
#[derive(Clone)]
pub struct Kind {
    pub per_unit: Fx,
    pub decay: Fx,
    pub first: Fx,
    pub mark_power: Fx,
    pub arrive: Fx,
    pub drift: Fx,
}

/// The speculators' countdown and fade numbers (306): the countdown runs `speed` days a
/// day, `min(gap_cap, 1 + Attention / gap_attention)`; their pools fade `slow` times more
/// slowly, `min(fade_cap, 1 + Attention / fade_attention)`.
#[derive(Clone)]
pub struct Timing {
    pub gap_attention: Fx,
    pub gap_cap: Fx,
    pub fade_attention: Fx,
    pub fade_cap: Fx,
}

impl Timing {
    fn new(mc: &ModuleConfig, prefix: &str) -> Timing {
        let k = |s: &str| mc.fx(&format!("{prefix}_{s}"));
        Timing {
            gap_attention: k("gap_attention"),
            gap_cap: k("gap_cap"),
            fade_attention: k("fade_attention"),
            fade_cap: k("fade_cap"),
        }
    }
}

#[derive(Clone)]
pub struct Params {
    pub speculators: Kind,
    pub speculator_timing: Timing,
    /// A retirement gap's day fades this many times more slowly than a played day (358).
    pub gap_fade_slow: Fx,
    pub atlas: atlas::Params,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let k = |s: &str| mc.fx(&format!("speculator_{s}"));
        Ok(Params {
            speculators: Kind {
                per_unit: k("per_credit"),
                decay: k("decay"),
                first: k("first"),
                mark_power: k("mark_power"),
                arrive: k("arrive"),
                drift: k("drift"),
            },
            speculator_timing: Timing::new(mc, "speculator"),
            gap_fade_slow: mc.fx("gap_fade_slow"),
            atlas: atlas::Params::new(mc)?,
        })
    }
}

fn get(g: &GameState, who: &str) -> Adversary {
    g.career.adversaries.get(who).cloned().unwrap_or_default()
}

fn entry<'a>(g: &'a mut GameState, who: &str) -> &'a mut Adversary {
    crate::state::slot(&mut g.career.adversaries, who)
}

/// The adversary's stored Attention now (ATLAS stores none: [`atlas::strength`]).
pub fn attention(g: &GameState, who: &str) -> Fx {
    get(g, who).attention
}

/// How many of the adversary's entities are here now (ATLAS: always 0).
pub fn count(g: &GameState, who: &str) -> u32 {
    get(g, who).count
}

/// `min(cap, 1 + attention / per)`: a countdown's speed or a fade's slowing.
fn factor(attention: Fx, per: Fx, cap: Fx) -> Fx {
    // `per` is at least 1 (its range), so the quotient fits.
    (Fx::ONE + attention.max(Fx::ZERO) / per).min(cap)
}

/// Countdown days the speculators' countdown runs today: `min(gap_cap, 1 + Attention /
/// gap_attention)`.
pub fn speed(r: &Rules, g: &GameState) -> Fx {
    let t = &r.p.attention.speculator_timing;
    factor(attention(g, SPECULATORS), t.gap_attention, t.gap_cap)
}

/// How many times more slowly the speculators' pools fade today: `min(fade_cap, 1 +
/// Attention / fade_attention)`.
pub fn slow(r: &Rules, g: &GameState) -> Fx {
    let t = &r.p.attention.speculator_timing;
    factor(attention(g, SPECULATORS), t.fade_attention, t.fade_cap)
}

/// Days until a countdown of `left` countdown days runs out at `speed`: `ceil(left /
/// speed)`, at least 0.
pub fn days_left(left: Fx, speed: Fx) -> u64 {
    if left <= Fx::ZERO || speed <= Fx::ZERO {
        return 0;
    }
    u64::try_from((left / speed).ceil_int()).unwrap_or(0)
}

/// The Attention the `n`-th speculator needs (`n >= 1`): `first × n^mark_power` (310; a
/// power, not 155's geometric step, so the count keeps growing with credits).
pub fn mark(r: &Rules, n: u32) -> Fx {
    let k = &r.p.attention.speculators;
    let up = crate::math::pow_frac(Fx::from_int(i64::from(n.max(1))), k.mark_power).unwrap_or(Fx::MAX);
    k.first.checked_mul(up).unwrap_or(Fx::MAX)
}

/// The adversary is present: a speculator is here, or ATLAS has been met in the career.
pub fn present(g: &GameState, who: &str) -> bool {
    if who == ATLAS {
        atlas::met(g)
    } else {
        count(g, who) > 0
    }
}

/// `rate × gap / mark`, capped at 1: a day's odds (0 when the gap is not positive).
fn odds(rate: Fx, gap: Fx, mark: Fx) -> Fx {
    if gap <= Fx::ZERO || mark <= Fx::ZERO {
        return Fx::ZERO;
    }
    // A mark is at least 1 (its range), so the quotient fits.
    let share = gap / mark;
    share.checked_mul(rate).unwrap_or(Fx::MAX).min(Fx::ONE)
}

/// Today's odds that one more speculator arrives: rising as the Attention passes the
/// next one's mark (0 for ATLAS).
pub fn arrival_odds(r: &Rules, g: &GameState, who: &str) -> Fx {
    if !ENTITIES.contains(&who) {
        return Fx::ZERO;
    }
    let a = get(g, who);
    let m = mark(r, a.count.saturating_add(1));
    odds(r.p.attention.speculators.arrive, a.attention - m, m)
}

/// Today's odds that one speculator drifts away: rising as the Attention falls below
/// the last one's mark (0 with none here, and for ATLAS).
pub fn drift_odds(r: &Rules, g: &GameState, who: &str) -> Fx {
    let a = get(g, who);
    if a.count == 0 || !ENTITIES.contains(&who) {
        return Fx::ZERO;
    }
    let m = mark(r, a.count);
    odds(r.p.attention.speculators.drift, m - a.attention, m)
}

pub(crate) fn add(g: &mut GameState, who: &str, v: Fx) {
    let a = entry(g, who);
    a.attention = a.attention.saturating_add(v).max(Fx::ZERO);
}

/// What [`produce`] multiplies every credit by: the timeline credit record's multiplier
/// times `credit_income_mult`. Also what a view's credit preview (a pad's payout) multiplies by.
pub fn credit_factor(r: &Rules, g: &GameState) -> Fx {
    super::timeline::credit_mult(r, g) * crate::modifiers::modifier(r, g, "credit_income_mult")
}

/// The production path for buildings, commands and launches, into
/// [`GameState::produce`] (a one-off grant such as a Cortex talent's is added to the stock,
/// [`GameState::add`], and is no production). Credits earned also raise the
/// speculator Attention; science first passes Earth Tech's funnel
/// ([`super::earth_tech::funnel`]); new Insight first pays ATLAS's price ([`atlas::pay`]).
/// Every credit the rules pay out passes here; the debug boost on it counts, the debug
/// cheat building's flat credits (`produce_unboosted`) don't.
pub fn produce(r: &Rules, g: &mut GameState, source: &str, resource: &str, v: Fx) {
    let before = g.amount(resource);
    // The timeline credit record multiplies every credit paid (timeline.md), and so does
    // `credit_income_mult` (248: Fringe's income branch).
    let v = if resource == super::economy::CREDITS { v * credit_factor(r, g) } else { v };
    // The Earth Tech funnel takes its share of science income first (earth_tech.md).
    let v = if resource == super::economy::SCIENCE { super::earth_tech::funnel(g, source, v) } else { v };
    // 306: ATLAS's share of new Insight is sent before it reaches the stock.
    let v = if resource == super::cortex::INSIGHT { atlas::pay(g, source, v) } else { v };
    g.produce(source, resource, v);
    if resource == super::economy::CREDITS {
        // What was actually added (the debug boost included), never below 0.
        let earned = (g.amount(resource) - before).max(Fx::ZERO);
        let v = earned * r.p.attention.speculators.per_unit * growth_mult(r, g);
        add(g, SPECULATORS, v);
    }
}

/// The career flag that opens Act 2, where ATLAS comes in: before it, land owned
/// draws no notice (atlas.md).
pub const ATLAS_FROM_FLAG: &str = super::timeline::REVEAL_FLAG;

/// The talents' factor on every Attention gain (and on ATLAS's strength): `attention_growth_mult`, × (1 −
/// `attention_cut_per_nationalist_rank` × the positive Nationalist rank), never below 0.
pub fn growth_mult(r: &Rules, g: &GameState) -> Fx {
    let m = crate::modifiers::modifier(r, g, "attention_growth_mult");
    let cut = super::cortex::bonus(g, "attention_cut_per_nationalist_rank");
    if cut == Fx::ZERO {
        return m;
    }
    let rank = super::ideology::rank(r, g, crate::content::NATIONALIST).max(0);
    m * (Fx::ONE - cut.mul_int(rank)).max(Fx::ZERO)
}

/// A day's share of the speculators' Attention that fades: their `decay` × the talents'
/// `attention_decay_mult`, at most all of it.
fn decay_share(r: &Rules, g: &GameState) -> Fx {
    (r.p.attention.speculators.decay * crate::modifiers::modifier(r, g, "attention_decay_mult")).min(Fx::ONE)
}

/// One entity leaves (if any is here), with its activity line.
fn leave(g: &mut GameState, who: &str, kind: &str) {
    let a = entry(g, who);
    if a.count > 0 {
        a.count -= 1;
        let n = a.count;
        g.activity(kind, who, None, Some(Fx::from_int(i64::from(n))));
    }
}

/// One played day's Attention decay for every entity adversary: it loses its `*_decay`
/// fraction (a retirement gap's day keeps more: [`gap_days`]).
pub(crate) fn decay_day(r: &Rules, g: &mut GameState) {
    for &who in ENTITIES {
        let d = decay_share(r, g);
        let a = entry(g, who);
        a.attention = (a.attention - a.attention * d).max(Fx::ZERO);
    }
}

/// The day's adversary update (before demand is set): the speculators' Attention decays,
/// then each entity adversary, in `ENTITIES` order,
/// may gain one entity or lose one (one draw each a day whether or not anything can
/// happen, so the stream's place never hangs on the state); then ATLAS's day: his effects
/// fall and his countdown runs, his action landing when it runs out.
pub fn day(r: &Rules, g: &mut GameState) {
    decay_day(r, g);
    for &who in ENTITIES {
        // Uniform in [0, 1).
        let roll = g.stream(ARRIVALS).fx_in(Fx::ZERO, Fx::ONE - Fx::EPSILON);
        let (arrive, drift) = (arrival_odds(r, g, who), drift_odds(r, g, who));
        if roll < arrive {
            let a = entry(g, who);
            a.count += 1;
            let n = a.count;
            g.activity("adversary_arrived", who, None, Some(Fx::from_int(i64::from(n))));
        } else if roll < drift {
            leave(g, who, "adversary_left");
        }
    }
    atlas::day(r, g);
}

/// `days` of the retirement gap: each Attention decays day by day (stopping once a
/// day leaves it as it was), keeping `(1 − share) ^ (1 / gap_fade_slow)` of itself a day
/// (358: a played day's share, `gap_fade_slow` times more slowly), then each count drops
/// to the entities its Attention still reaches the marks of (no draws in the gap); ATLAS's
/// cycle runs the `calendar` days the retirement moves the date, fewer when the arrival cuts
/// the gap short ([`atlas::gap_days`]).
pub fn gap_days(r: &Rules, g: &mut GameState, days: u64, calendar: u64) {
    let slow = r.p.attention.gap_fade_slow;
    for &who in ENTITIES {
        let d = decay_share(r, g);
        let keep = crate::math::pow_frac((Fx::ONE - d).max(Fx::ZERO), Fx::ONE / slow).unwrap_or(Fx::ZERO).min(Fx::ONE);
        let a = entry(g, who);
        for _ in 0..days {
            let next = (a.attention * keep).max(Fx::ZERO);
            if next == a.attention {
                break;
            }
            a.attention = next;
        }
        while a.count > 0 && a.attention < mark(r, a.count) {
            a.count -= 1;
        }
    }
    atlas::gap_days(r, g, calendar);
}

/// Clears an adversary's Attention and count (both to zero).
pub fn clear(g: &mut GameState, who: &str) {
    g.career.adversaries.insert(who.to_string(), Adversary::default());
}
