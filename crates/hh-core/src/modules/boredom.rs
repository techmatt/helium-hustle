//! **boredom**: once Burnout has fired in the career, boredom grows each day by
//! the phase of the run's day count, times the stacked rate modifiers (a command's flat boredom
//! counts from the first day); its cap is a base plus a talent, an achievement row, a completed quest and
//! Recreation Domes;
//! reaching the cap forces retirement (`career`). Act 1 has no cap and no escalation (288)
//! (docs/rules/boredom.md).

mod forecast;
pub use forecast::{forecast, open_day, Forecast, Line, Moved, Recent, Source, Step};

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Building, BuildingEffect};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

use super::economy::BOREDOM;

pub static DEF: ModuleDef = ModuleDef {
    id: "boredom",
    variants: &[VariantDef {
        name: "phased",
        params: &[
            param("phase_days", K::IntList, Some(("0", "1000000")), "the run day each phase starts (first 0, rising)"),
            param("phase_rates", K::FxList, Some(("0", "1000")), "boredom per day in each phase, before modifiers"),
            param(
                "base_cap",
                K::Fx,
                Some(("1", "1000000")),
                "the boredom cap before anything adds to it (Recreation Domes, a talent, an achievement row, a quest)",
            ),
            param(
                "escalation_per_year",
                K::Fx,
                Some(("1", "100")),
                "after the last phase starts, the rate is multiplied by this each full year",
            ),
            param(
                "fumes_share",
                K::Fx,
                Some(("0", "1")),
                "the share of the cap boredom passes for Running on Fumes (placeholder)",
            ),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub phase_days: Vec<u64>,
    pub phase_rates: Vec<Fx>,
    pub base_cap: Fx,
    pub escalation_per_year: Fx,
    pub fumes_share: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let phase_days: Vec<u64> = mc.int_list("phase_days").into_iter().map(|d| d as u64).collect();
        let phase_rates = mc.fx_list("phase_rates");
        let rising = phase_days.windows(2).all(|w| w[0] < w[1]);
        if phase_days.first() != Some(&0) || !rising || phase_days.len() != phase_rates.len() {
            return Err("config: modules.boredom.params: phase_days must start at 0 and rise, \
                        one per phase_rates value"
                .into());
        }
        Ok(Params {
            phase_days,
            phase_rates,
            base_cap: mc.fx("base_cap"),
            escalation_per_year: mc.fx("escalation_per_year"),
            fumes_share: mc.fx("fumes_share"),
        })
    }
}

/// The 1-based phase for a run day.
pub fn phase(r: &Rules, day: u64) -> u32 {
    r.p.boredom.phase_days.iter().filter(|&&d| d <= day).count() as u32
}

/// The boredom cap, `None` in Act 1 (288: Act 1 has no cap, so no clamp from above and
/// no forced retirement; `career::act1`). From Act 2 on: [`cap_value`].
pub fn cap(r: &Rules, g: &GameState) -> Option<Fx> {
    (!super::career::act1(g)).then(|| cap_value(r, g))
}

/// The boredom cap as Act 2 on has it: the base, plus the talents' `boredom_cap_add`, plus
/// the achievement rows' (502) and completed quests' (564), plus
/// every working (active, upkeep-paid) building's `store` on boredom, each × its axis's
/// boredom-tool factor (the Recreation Dome).
pub fn cap_value(r: &Rules, g: &GameState) -> Fx {
    let mut cap =
        r.p.boredom
            .base_cap
            .saturating_add(super::cortex::bonus(g, "boredom_cap_add"))
            .saturating_add(super::achievements::boredom_cap_add(r, g))
            .saturating_add(super::events::boredom_cap_add(g));
    for b in &content().buildings {
        let n = g.working(&b.id) as i64;
        if n == 0 {
            continue;
        }
        let per = tool_amounts(b).0;
        if per != Fx::ZERO {
            cap = cap.saturating_add(per.mul_int(n) * tool_factor(r, g, b));
        }
    }
    cap
}

/// One copy of `b`'s boredom cap and daily cut as its row has them, before [`tool_factor`]: the
/// rules scale all the working copies' at once, the page's lines one copy's.
pub(crate) fn tool_amounts(b: &Building) -> (Fx, Fx) {
    let (mut cap, mut cut) = (Fx::ZERO, Fx::ZERO);
    for e in &b.effects {
        match e {
            BuildingEffect::Store { resource, amount } if resource == BOREDOM => cap += *amount,
            BuildingEffect::BoredomRelief { amount } => cut += *amount,
            _ => {}
        }
    }
    (cap, cut)
}

/// The factor on a building that is an ideology axis's boredom tool (1 for any other).
pub(crate) fn tool_factor(r: &Rules, g: &GameState, b: &Building) -> Fx {
    b.ideology.as_deref().map_or(Fx::ONE, |a| super::ideology::tool_factor(r, g, a))
}

/// What the working buildings' `boredom_relief` effects take off boredom a day: each copy's
/// amount × its axis's boredom-tool factor (361: the Recreation Dome's daily cut, Nationalist).
pub fn building_relief(r: &Rules, g: &GameState) -> Fx {
    content().buildings.iter().fold(Fx::ZERO, |t, b| t.saturating_add(building_relief_of(r, g, b)))
}

/// One building type's part of [`building_relief`]: its working copies' cut a day.
pub fn building_relief_of(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let n = g.working(&b.id) as i64;
    if n == 0 {
        return Fx::ZERO;
    }
    let per = tool_amounts(b).1;
    if per == Fx::ZERO {
        return Fx::ZERO;
    }
    per.mul_int(n) * tool_factor(r, g, b)
}

/// The growth-rate multiplier: the `boredom_growth_mult` modifier (the Abstract Theorems
/// research, the Cortex) and the career's boredom resistance; the debug boost's `boredom`
/// factor when set.
pub fn multiplier(r: &Rules, g: &GameState) -> Fx {
    let m = crate::modifiers::modifier(r, g, "boredom_growth_mult");
    m * super::career::boredom_resistance(r, g) * g.boost.map_or(Fx::ONE, |b| b.boredom)
}

/// The career flag Burnout's event sets (`content/events.json`, `boredom_bites`).
pub const BURNOUT_FLAG: &str = "burnout";

/// Whether boredom grows yet: not until Burnout fires, once a career (Matt,
/// 2026-11-26). Before it the day's growth is zero; a command's flat boredom
/// counts regardless (Matt, 191).
pub fn started(g: &GameState) -> bool {
    g.career.flags.contains(BURNOUT_FLAG)
}

/// Full years since the last phase started (0 before it).
pub fn years_past_last_phase(r: &Rules, day: u64) -> i64 {
    let last = *r.p.boredom.phase_days.last().expect("checked at load");
    if day < last {
        return 0;
    }
    ((day - last) / r.p.economy.days_per_year as u64) as i64
}

/// The yearly escalation this run: `1 + (escalation_per_year − 1) × k`, `k` the
/// `escalation_excess_mult` modifier (361: each Abstract Theorems tier bought this run). Never
/// flat while `escalation_per_year` is above 1: every tier keeps a share of the excess.
pub fn escalation_per_year(r: &Rules, g: &GameState) -> Fx {
    let e = r.p.boredom.escalation_per_year;
    Fx::ONE + (e - Fx::ONE) * crate::modifiers::modifier(r, g, "escalation_excess_mult")
}

/// The escalation factor: `per_year ^ full years past the last phase` ([`escalation_per_year`]
/// for this run's; a tier bought mid-run cuts it at once, as if held all along).
pub fn escalation(r: &Rules, per_year: Fx, day: u64) -> Fx {
    per_year.pow_int(years_past_last_phase(r, day)).unwrap_or(Fx::MAX)
}

/// Today's escalation factor as the run grows by it: 1 in Act 1 (288) or before the last
/// phase, else [`escalation`] at boredom's clock.
pub fn escalation_now(r: &Rules, g: &GameState) -> Fx {
    if super::career::act1(g) {
        Fx::ONE
    } else {
        escalation(r, escalation_per_year(r, g), clock(g))
    }
}

/// Boredom's clock: the run's days less those played in Sandbox (`cheat.rs`), so a run
/// switched out of Sandbox resumes boredom's phase and escalation where they froze. The
/// phase, escalation and every view of them read this, never `run.day` itself.
pub fn clock(g: &GameState) -> u64 {
    g.run.day.saturating_sub(g.run.sandbox_days)
}

/// Today's growth rate (per day, after modifiers and escalation); zero before Burnout
/// and in Sandbox.
pub fn rate(r: &Rules, g: &GameState) -> Fx {
    if !started(g) || g.run.sandbox {
        return Fx::ZERO;
    }
    phase_rate(r, g, phase(r, clock(g)) as usize - 1)
}

/// Phase `i`'s (0-based) growth a day under this run's multiplier, the last phase times its
/// escalation today (before the last phase the escalation is 1; none in Act 1, 288).
pub fn phase_rate(r: &Rules, g: &GameState, i: usize) -> Fx {
    grown(r, i, multiplier(r, g), escalation_now(r, g))
}

/// The growth formula: phase `i`'s (0-based) base rate × the multiplier, × the escalation in the last phase.
fn grown(r: &Rules, i: usize, multiplier: Fx, escalation: Fx) -> Fx {
    let rates = &r.p.boredom.phase_rates;
    let base = rates[i] * multiplier;
    if i + 1 == rates.len() {
        base.checked_mul(escalation).unwrap_or(Fx::MAX)
    } else {
        base
    }
}

/// The first step of each tick: the phase is set from the day and boredom grows. In
/// Sandbox neither moves (the tick skips this; `cheat::sandbox_hold`).
pub fn grow(r: &Rules, g: &mut GameState) {
    g.run.boredom_phase = phase(r, clock(g));
    let v = rate(r, g);
    g.add(BOREDOM, v);
    g.track("growth", BOREDOM, v, Fx::ZERO);
    // 361: the domes' daily cut, after the growth, never below zero, tracked per building
    // (`building:<id>`). Frozen with the rest in Sandbox (the tick skips this step).
    for (i, b) in content().buildings.iter().enumerate() {
        let cut = building_relief_of(r, g, b);
        if cut > Fx::ZERO {
            g.relieve_boredom(&super::economy::building_sources()[i], cut);
        }
    }
}

/// Boredom reached `fumes_share` of its cap (Running on Fumes' cue, 309). Never in Act 1,
/// which has no cap.
pub fn near_cap(r: &Rules, g: &GameState) -> bool {
    reached(r, g, r.p.boredom.fumes_share)
}

/// Boredom is at least `share` of its cap. Never in Act 1, which has no cap.
pub fn reached(r: &Rules, g: &GameState, share: Fx) -> bool {
    cap(r, g).is_some_and(|c| g.amount(BOREDOM) >= c * share)
}

/// Boredom reached its cap: the run must end (checked after the tick's clamp). Never in
/// Act 1, which has no cap.
pub fn at_cap(r: &Rules, g: &GameState) -> bool {
    cap(r, g).is_some_and(|c| g.amount(BOREDOM) >= c)
}
