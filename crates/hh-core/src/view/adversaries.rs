//! The adversaries: the speculators (their countdown, crowds and next wave) and ATLAS (his
//! countdown, effects, price and timeline).

use super::{
    AtlasEffectView, AtlasSpikeView, AtlasTimelineView, AtlasView, CrowdView, SpeculatorsView, WaveShareView, WaveView,
};
use crate::content::{content, Condition};
use crate::fx::Fx;
use crate::modules::adversaries::SPECULATORS;
use crate::modules::{atlas, research, shipments, speculators as waves};
use crate::rules::Rules;
use crate::state::GameState;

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
            .map(|&action| AtlasEffectView {
                action,
                size: atlas::effect(g, action),
                days: a.effects.get(action).map_or(0, |e| e.left),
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
