//! The adversaries: the speculators (their countdown, crowds and next wave) and ATLAS (his
//! countdown, effects, price and timeline).

use serde::Serialize;

use super::Text;
use crate::content::{content, Condition};
use crate::fx::Fx;
use crate::modules::adversaries::SPECULATORS;
use crate::modules::{atlas, research, shipments, speculators as waves};
use crate::rules::Rules;
use crate::state::GameState;

/// The speculators (483, speculators.md), once a wave has landed in the career.
#[derive(Debug, Clone, Serialize)]
pub struct SpeculatorsView {
    /// A wave has landed this run.
    pub landed: bool,
    /// Days until the next wave, and from one to the next.
    pub countdown: u64,
    pub every: u64,
    /// Each tradeable good's crowd and the share of its demand they take now, in the markets'
    /// order.
    pub markets: Vec<CrowdView>,
    /// The share of every crowd that leaves each day, and what the working Arbitrage Engines
    /// remove from each.
    pub leave: Fx,
    pub removed: Fx,
    /// A crowd under this after a morning's leaving is gone (548).
    pub crowd_min: Fx,
    /// What each Promote removes from its good's (0 without the talent).
    pub promote_removed: Fx,
    /// The next wave as it stands today, with Threat Forecasting this run.
    pub forecast: Option<WaveView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrowdView {
    pub good: String,
    pub speculators: Fx,
    /// Share of the good's demand they take (0 with none).
    pub taken: Fx,
}

/// (483) The next wave as it would land today.
#[derive(Debug, Clone, Serialize)]
pub struct WaveView {
    pub size: Fx,
    /// Big enough to land, and the fewest that are.
    pub lands: bool,
    pub min: u32,
    /// The credits earned that size it, over how many days, and how many bring one speculator.
    pub credits: Fx,
    pub credit_days: u64,
    pub per_speculator: Fx,
    /// What the talents leave of it (1: all).
    pub mult: Fx,
    /// How many go to each good, in the markets' order.
    pub split: Vec<WaveShareView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveShareView {
    pub good: String,
    pub speculators: Fx,
}

/// ATLAS, Act 2's rival AI (306, 477, atlas.md), once met in the career.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasView {
    /// His strength at the land owned now, as a percent (0 until he has noticed the player this
    /// timeline).
    pub strength: Fx,
    /// (307) He has noticed the player this timeline; the land owned at which he does, the
    /// land where his strength starts and where it is full, and the land owned now.
    pub noticed: bool,
    pub notice_land: Fx,
    pub stir_land: Fx,
    pub full_land: Fx,
    pub land_owned: Fx,
    /// Days until his next action.
    pub countdown: Option<u64>,
    /// His actions landed with an effect this timeline.
    pub acted: u32,
    /// Each of his actions, in his cycle's order, with its effect now.
    pub effects: Vec<AtlasEffectView>,
    /// The Insight he wants before his next action (0: he asks nothing), what he has been paid
    /// of it, what is left, and what a day would cover that in time (none: he acts before
    /// any more comes in).
    pub price: Fx,
    pub paid: Fx,
    pub owed: Fx,
    pub a_day: Option<Fx>,
    /// How much weaker his next action is for what has been paid, and paid in full (shares).
    pub cut: Fx,
    pub full_cut: Fx,
    /// The percent of new Insight that goes to him until his price is met, and why the player
    /// can't set it now ("Complete Artificial Cognition ..."), if so.
    pub share: u32,
    pub share_blocked: Option<Text>,
    /// With Threat Forecasting done this run, his next action (`land_tax`,
    /// `grid_disruption`, `lunar_fracking`) and his timeline.
    pub next_action: Option<Text>,
    pub timeline: Option<AtlasTimelineView>,
}

/// One of ATLAS's actions: the size of its effect now (a share; 0 when none is under way), the
/// days until it is gone, and (609) what it took over the last full day, in Credits, Energy or
/// Regolith (`None` with none under way, or before the run's first day is played).
#[derive(Debug, Clone, Serialize)]
pub struct AtlasEffectView {
    pub action: Text,
    pub size: Fx,
    pub days: u64,
    pub taken: Option<Fx>,
}

/// What `action`'s effect took of the last day's income, read from that day's flows: the Land tax's
/// and Grid disruption's own, and for Lunar fracking what the buildings' regolith would have been
/// more without it.
fn taken(g: &GameState, action: &str, size: Fx) -> Option<Fx> {
    if size <= Fx::ZERO || g.run.day == 0 {
        return None;
    }
    let flow = |resource: &str, source: &str| {
        g.run.today.flows.get(resource).and_then(|by| by.get(source)).map_or(Fx::ZERO, |f| f.consumed)
    };
    Some(match action {
        atlas::LAND_TAX => flow(crate::modules::economy::CREDITS, atlas::TAX_SOURCE),
        atlas::GRID_DISRUPTION => flow(crate::modules::economy::ENERGY, crate::modules::adversaries::ATLAS),
        _ => {
            let made = g.run.today.flows.get(atlas::REGOLITH).map_or(Fx::ZERO, |by| {
                by.iter()
                    .filter(|(source, _)| crate::content::content().building(source).is_some())
                    .fold(Fx::ZERO, |sum, (_, f)| sum + f.produced)
            });
            let left = Fx::ONE - size;
            if left <= Fx::ZERO {
                return None;
            }
            made * size / left
        }
    })
}

/// (477) ATLAS's effects and actions over the `days` ahead, soonest first
/// (`atlas::timeline`).
#[derive(Debug, Clone, Serialize)]
pub struct AtlasTimelineView {
    pub days: u64,
    pub spikes: Vec<AtlasSpikeView>,
}

/// One spike: it lands `from` days from now (0: under way) at `size` and falls evenly to 0 at
/// `to`; `full`, its size with nothing paid. The heights are both as a share of the most the
/// action can be.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasSpikeView {
    pub action: Text,
    pub from: u64,
    pub to: u64,
    pub size: Fx,
    pub full: Fx,
    pub height: Fx,
    pub full_height: Fx,
}

/// The speculators, once a wave has landed in the career: this run, or its event seen.
pub(super) fn speculators(r: &Rules, g: &GameState) -> Option<SpeculatorsView> {
    if !speculators_met(g) {
        return None;
    }
    let p = &r.p.speculators;
    let goods = shipments::goods(r);
    let forecast = research::reveals_forecast(g).then(|| {
        let w = waves::wave(r, g);
        WaveView {
            size: w.size,
            lands: w.lands,
            min: p.wave_min,
            credits: waves::recent_credits(g),
            credit_days: p.credit_days as u64,
            per_speculator: p.credits_per_speculator,
            mult: waves::wave_mult(r, g),
            split: goods
                .iter()
                .filter_map(|good| w.split.iter().find(|(x, _)| x == good))
                .map(|(good, n)| WaveShareView { good: good.clone(), speculators: *n })
                .collect(),
        }
    });
    Some(SpeculatorsView {
        landed: waves::landed(g),
        countdown: g.run.waves.left,
        every: waves::interval(r, g),
        markets: goods
            .iter()
            .filter_map(|good| {
                let m = g.run.markets.get(good)?;
                let free = crate::modules::demand::without_speculators(r, m);
                let taken = if m.demand < free { Fx::ONE - m.demand / free } else { Fx::ZERO };
                Some(CrowdView { good: good.clone(), speculators: m.speculators, taken })
            })
            .collect(),
        leave: p.daily_leave,
        crowd_min: p.crowd_min,
        removed: waves::removed_a_day(r, g),
        promote_removed: waves::promote_removal(g),
        forecast,
    })
}

/// ATLAS once met in the career (306).
pub(super) fn atlas(r: &Rules, g: &GameState) -> Option<AtlasView> {
    if !atlas::met(g) {
        return None;
    }
    let a = &g.career.atlas;
    let forecasting = research::reveals_forecast(g);
    let next = a.next.as_ref();
    Some(AtlasView {
        strength: atlas::strength(r, g).mul_int(100),
        noticed: atlas::noticed(g),
        notice_land: r.p.atlas.notice_land,
        stir_land: r.p.atlas.stir_land,
        full_land: r.p.atlas.full_land,
        land_owned: crate::modules::economy::land_owned(g),
        countdown: atlas::countdown(g),
        acted: a.landed,
        effects: atlas::ACTIONS
            .iter()
            .map(|&action| {
                let size = atlas::effect(g, action);
                let days = a.effects.get(action).map_or(0, |e| e.left);
                AtlasEffectView { action, size, days, taken: taken(g, action, size) }
            })
            .collect(),
        price: next.map_or(Fx::ZERO, |m| m.price),
        paid: next.map_or(Fx::ZERO, |m| m.paid),
        owed: atlas::owed(g),
        a_day: atlas::a_day(g),
        cut: atlas::cut_now(r, g),
        full_cut: r.p.atlas.pay_cut,
        share: atlas::share(g),
        share_blocked: atlas::share_blocker(g),
        next_action: next.filter(|_| forecasting).and_then(|m| atlas::ACTIONS.iter().copied().find(|x| *x == m.action)),
        timeline: forecasting.then(|| AtlasTimelineView {
            days: atlas::timeline_days(r),
            spikes: atlas::timeline(r, g)
                .into_iter()
                .map(|s| AtlasSpikeView {
                    action: s.action,
                    from: s.from,
                    to: s.to,
                    size: s.size,
                    full: s.full,
                    height: s.height,
                    full_height: s.full_height,
                })
                .collect(),
        }),
    })
}

/// A wave has landed this run, or an event that waits on one has happened in the career.
pub(crate) fn speculators_met(g: &GameState) -> bool {
    if waves::landed(g) {
        return true;
    }
    content().events.iter().any(|e| {
        matches!(&e.condition, Condition::AdversaryPresent { adversary } if adversary == SPECULATORS)
            && (g.career.seen_events.contains(&e.id) || g.career.completed_quests.contains(&e.id))
    })
}
