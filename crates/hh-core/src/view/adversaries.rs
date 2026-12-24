//! The adversaries: the speculators (who is around, how many, how close the next is, and
//! their burst countdown) and ATLAS (his countdown, effects, price and timeline).

use super::{AdversaryView, AtlasEffectView, AtlasSpikeView, AtlasTimelineView, AtlasView};
use crate::content::{content, Condition};
use crate::fx::Fx;
use crate::modules::attention::{self, atlas};
use crate::modules::{demand, research};
use crate::rules::Rules;
use crate::state::GameState;

/// Every entity adversary (the speculators), in `ENTITIES` order.
pub(super) fn adversaries(r: &Rules, g: &GameState) -> Vec<AdversaryView> {
    let forecasting = research::reveals_forecast(g);
    attention::ENTITIES
        .iter()
        .map(|&id| {
            let count = attention::count(g, id);
            let arrival_odds = attention::arrival_odds(r, g, id);
            AdversaryView {
                id,
                count,
                attention: attention::attention(g, id),
                next_mark: attention::mark(r, count.saturating_add(1)),
                arrival_odds,
                drift_odds: attention::drift_odds(r, g, id),
                present: count > 0,
                building: count > 0 || arrival_odds > Fx::ZERO,
                seen: adversary_seen(g, id),
                countdown: demand::burst_countdown(r, g),
                forecasting,
                forecast: if forecasting { demand::burst_leader(g) } else { None },
            }
        })
        .collect()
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
        attention: atlas::strength(r, g).mul_int(100),
        noticed: atlas::noticed(g),
        notice_land: r.p.attention.atlas.notice_land,
        stir_land: r.p.attention.atlas.stir_land,
        full_land: r.p.attention.atlas.full_land,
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
        full_cut: r.p.attention.atlas.pay_cut,
        share: atlas::share(g),
        share_blocked: atlas::share_blocker(g),
        forecasting,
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

/// Present now, or a seen event's condition was its presence.
fn adversary_seen(g: &GameState, id: &str) -> bool {
    attention::present(g, id)
        || content().events.iter().any(|e| {
            matches!(&e.condition, Condition::AdversaryPresent { adversary } if adversary == id)
                && (g.career.seen_events.contains(&e.id) || g.career.completed_quests.contains(&e.id))
        })
}
