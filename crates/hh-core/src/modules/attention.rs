//! **attention**: adversaries as counts of concrete entities (docs/rules/attention.md,
//! draft). Each adversary has its Attention and a count of entities
//! (speculators, rival crews), both kept in the career. Its driver raises the
//! Attention (speculators: credits earned; rivals: land claimed), which falls by a
//! fraction each day (and through the retirement gap). Each day one entity may
//! arrive, with odds rising as the Attention passes the next entity's mark, or one
//! may drift away, with odds rising as the Attention falls below the last one's. An
//! adversary is present while its count is above zero. Counters remove entities.

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{Adversary, GameState};

/// The adversaries, fixed ids (like the ideology axes).
pub const SPECULATORS: &str = "speculators";
pub const RIVALS: &str = "rivals";
pub const ADVERSARIES: &[&str] = &[SPECULATORS, RIVALS];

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
            param("speculator_step", K::Fx, Some(("1", "100")), "draft: each next speculator's mark is the last one's times this"),
            param("speculator_arrive", K::Fx, Some(("0", "1000")), "draft: daily odds of a new speculator per unit of Attention past its mark, as a fraction of the mark"),
            param("speculator_drift", K::Fx, Some(("0", "1000")), "draft: daily odds a speculator drifts away per unit of Attention below the last one's mark, as a fraction of the mark"),
            param("rival_per_land", K::Fx, Some(("0", "1000")), "draft: rival Attention per unit of land claimed"),
            param("rival_decay", K::Fx, Some(("0", "1")), "draft: fraction of the rival Attention gone per day"),
            param("rival_first", K::Fx, Some(("1", "100000000")), "draft: rival Attention the first crew needs (its mark)"),
            param("rival_step", K::Fx, Some(("1", "100")), "draft: each next crew's mark is the last one's times this"),
            param("rival_arrive", K::Fx, Some(("0", "1000")), "draft: daily odds of a new crew per unit of Attention past its mark, as a fraction of the mark"),
            param("rival_drift", K::Fx, Some(("0", "1000")), "draft: daily odds a crew drifts away per unit of Attention below the last crew's mark, as a fraction of the mark"),
            param("rival_land_price_mult", K::Fx, Some(("1", "1000")), "draft: land price multiplier while any rival crew is present"),
        ],
        rng: &[ARRIVALS],
    }],
};

/// One adversary's numbers.
#[derive(Clone)]
pub struct Kind {
    pub per_unit: Fx,
    pub decay: Fx,
    pub first: Fx,
    pub step: Fx,
    pub arrive: Fx,
    pub drift: Fx,
}

impl Kind {
    fn new(mc: &ModuleConfig, prefix: &str, unit: &str) -> Kind {
        let k = |s: &str| mc.fx(&format!("{prefix}_{s}"));
        Kind {
            per_unit: k(unit),
            decay: k("decay"),
            first: k("first"),
            step: k("step"),
            arrive: k("arrive"),
            drift: k("drift"),
        }
    }
}

#[derive(Clone)]
pub struct Params {
    pub speculators: Kind,
    pub rivals: Kind,
    pub rival_land_price_mult: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            speculators: Kind::new(mc, "speculator", "per_credit"),
            rivals: Kind::new(mc, "rival", "per_land"),
            rival_land_price_mult: mc.fx("rival_land_price_mult"),
        })
    }
}

fn kind<'a>(r: &'a Rules, who: &str) -> &'a Kind {
    if who == SPECULATORS {
        &r.p.attention.speculators
    } else {
        &r.p.attention.rivals
    }
}

fn get(g: &GameState, who: &str) -> Adversary {
    g.career.adversaries.get(who).cloned().unwrap_or_default()
}

fn entry<'a>(g: &'a mut GameState, who: &str) -> &'a mut Adversary {
    g.career.adversaries.entry(who.to_string()).or_default()
}

/// The adversary's Attention now.
pub fn attention(g: &GameState, who: &str) -> Fx {
    get(g, who).attention
}

/// How many of the adversary's entities are here now.
pub fn count(g: &GameState, who: &str) -> u32 {
    get(g, who).count
}

/// The Attention the `n`-th entity needs (`n >= 1`): `first × step^(n−1)`.
pub fn mark(r: &Rules, who: &str, n: u32) -> Fx {
    let k = kind(r, who);
    let up = k.step.pow_int(i64::from(n.saturating_sub(1))).unwrap_or(Fx::MAX);
    k.first.checked_mul(up).unwrap_or(Fx::MAX)
}

/// The adversary is present: at least one of its entities is here.
pub fn present(_r: &Rules, g: &GameState, who: &str) -> bool {
    count(g, who) > 0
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

/// Today's odds that one more entity arrives: rising as the Attention passes the
/// next entity's mark.
pub fn arrival_odds(r: &Rules, g: &GameState, who: &str) -> Fx {
    let a = get(g, who);
    let m = mark(r, who, a.count.saturating_add(1));
    odds(kind(r, who).arrive, a.attention - m, m)
}

/// Today's odds that one entity drifts away: rising as the Attention falls below
/// the last entity's mark (0 with none here).
pub fn drift_odds(r: &Rules, g: &GameState, who: &str) -> Fx {
    let a = get(g, who);
    if a.count == 0 {
        return Fx::ZERO;
    }
    let m = mark(r, who, a.count);
    odds(kind(r, who).drift, m - a.attention, m)
}

fn add(g: &mut GameState, who: &str, v: Fx) {
    let a = entry(g, who);
    a.attention = a.attention.saturating_add(v).max(Fx::ZERO);
}

/// What [`produce`] multiplies every credit by: the timeline credit record's multiplier
/// times `credit_income_mult`. Also what a view's credit preview (a pad's payout) multiplies by.
pub fn credit_factor(r: &Rules, g: &GameState) -> Fx {
    super::timeline::credit_mult(r, g) * crate::modifiers::modifier(r, g, "credit_income_mult")
}

/// The production path for buildings, commands and launches, into
/// [`GameState::produce`] (one-off grants such as a Cortex talent's go there directly). Credits earned also raise the
/// speculator Attention; science first passes Earth Tech's funnel
/// ([`super::earth_tech::funnel`]). Every credit the rules pay out passes here; the debug boost on it counts, the debug
/// cheat building's flat credits (`produce_unboosted`) don't.
pub fn produce(r: &Rules, g: &mut GameState, source: &str, resource: &str, v: Fx) {
    let before = g.amount(resource);
    // The timeline credit record multiplies every credit paid (timeline.md), and so does
    // `credit_income_mult` (248: Fringe's income branch).
    let v = if resource == super::economy::CREDITS { v * credit_factor(r, g) } else { v };
    // The Earth Tech funnel takes its share of science income first (earth_tech.md).
    let v = if resource == super::economy::SCIENCE { super::earth_tech::funnel(g, source, v) } else { v };
    g.produce(source, resource, v);
    if resource == super::economy::CREDITS {
        // What was actually added (the debug boost included), never below 0.
        let earned = (g.amount(resource) - before).max(Fx::ZERO);
        let v = earned * r.p.attention.speculators.per_unit * growth_mult(r, g);
        add(g, SPECULATORS, v);
    }
}

/// The career flag that opens Act 2, where the rivals come in: before it,
/// land claimed draws no rival Attention (attention.md).
pub const RIVALS_FROM_FLAG: &str = super::timeline::REVEAL_FLAG;

/// `land` units of land were claimed.
pub fn on_land(r: &Rules, g: &mut GameState, land: Fx) {
    if g.career.flags.contains(RIVALS_FROM_FLAG) {
        let v = land * r.p.attention.rivals.per_unit * growth_mult(r, g);
        add(g, RIVALS, v);
    }
}

/// The talents' factor on every Attention gain: `attention_growth_mult`, × (1 −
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

/// A day's share of an adversary's Attention that fades: its `decay` × the talents'
/// `attention_decay_mult`, at most all of it.
fn decay_share(r: &Rules, g: &GameState, who: &str) -> Fx {
    (kind(r, who).decay * crate::modifiers::modifier(r, g, "attention_decay_mult")).min(Fx::ONE)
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

/// Disrupt Speculators ran once: one speculator is driven out.
pub fn on_disrupt(g: &mut GameState) {
    leave(g, SPECULATORS, "adversary_driven_out");
}

/// One day's Attention decay for every adversary (each day, and each day of the
/// retirement gap): the Attention loses its `*_decay` fraction.
pub(crate) fn decay_day(r: &Rules, g: &mut GameState) {
    for &who in ADVERSARIES {
        let d = decay_share(r, g, who);
        let a = entry(g, who);
        a.attention = (a.attention - a.attention * d).max(Fx::ZERO);
    }
}

/// The day's adversary update (before demand is set): every Attention decays, then
/// each adversary, in `ADVERSARIES` order, may gain one entity or lose one. One
/// draw each a day whether or not anything can happen, so the stream's place never
/// hangs on the state.
pub fn day(r: &Rules, g: &mut GameState) {
    decay_day(r, g);
    let one = u32::try_from(Fx::ONE.steps()).expect("scale fits u32");
    for &who in ADVERSARIES {
        let k = g.stream(ARRIVALS).below(one);
        let roll = Fx::ZERO.plus_steps(i64::from(k));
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
}

/// `days` of the retirement gap: each Attention decays day by day (stopping once a
/// day leaves it as it was), then each count drops to the entities its Attention
/// still reaches the marks of (no draws in the gap).
pub fn gap_days(r: &Rules, g: &mut GameState, days: u64) {
    for &who in ADVERSARIES {
        let d = decay_share(r, g, who);
        let a = entry(g, who);
        for _ in 0..days {
            let next = (a.attention - a.attention * d).max(Fx::ZERO);
            if next == a.attention {
                break;
            }
            a.attention = next;
        }
        let p = a.attention;
        let mut n = get(g, who).count;
        while n > 0 && p < mark(r, who, n) {
            n -= 1;
        }
        entry(g, who).count = n;
    }
}

/// Clears an adversary's Attention and count (both to zero).
pub fn clear(g: &mut GameState, who: &str) {
    g.career.adversaries.insert(who.to_string(), Adversary::default());
}

/// The land price factor from the adversaries (the rivals' while any crew is here).
pub fn land_price_mult(r: &Rules, g: &GameState) -> Fx {
    if present(r, g, RIVALS) {
        r.p.attention.rival_land_price_mult
    } else {
        Fx::ONE
    }
}
