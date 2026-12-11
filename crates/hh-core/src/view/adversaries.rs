//! The adversaries: the speculators (who is around, how many, how close the next is, and
//! their burst countdown) and ATLAS (his countdown, forecast, effects and appeasement).

use super::{AdversaryView, AtlasDayView, AtlasView, FrackView};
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
                next_mark: attention::mark(r, id, count.saturating_add(1)),
                arrival_odds,
                drift_odds: attention::drift_odds(r, g, id),
                present: count > 0,
                building: count > 0 || arrival_odds > Fx::ZERO,
                seen: adversary_seen(r, g, id),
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
    let next = a.next.as_ref().filter(|_| forecasting);
    let s = &a.settled;
    // 329: a run's first day shows the numbers his day will set from its land.
    let (attention_now, ask_now, strength_now) = atlas::card_numbers(r, g);
    Some(AtlasView {
        attention: attention_now,
        countdown: atlas::countdown_at(r, g, attention_now),
        forecasting,
        next_action: next.and_then(|m| atlas::ACTIONS.iter().copied().find(|x| *x == m.action)),
        next_target: next.and_then(|m| m.target.clone()),
        acted: a.acted,
        land_rush: a.land_rush,
        grid_drain: a.grid_drain,
        fracks: {
            // The copies each holds off now (322): a building's holding is at most its active
            // copies (`atlas::sync_fracked`), shared out in the order they landed, so a new run
            // with fewer copies shows fewer held.
            let mut left: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
            a.fracks
                .iter()
                .map(|f| {
                    let room = left
                        .entry(f.building.as_str())
                        .or_insert_with(|| g.run.buildings.get(&f.building).map_or(0, |h| h.active));
                    let copies = f.copies.min(*room);
                    *room -= copies;
                    FrackView {
                        building: f.building.clone(),
                        copies,
                        days: attention::days_left(
                            f.days,
                            Fx::ONE / attention::slow_at(r, attention::ATLAS, attention_now),
                        ),
                    }
                })
                .collect()
        },
        ask: ask_now,
        rate: atlas::rate(r, g),
        rate_set: a.rate,
        max_rate: atlas::max_rate(r, g),
        paid: a.paid,
        owed: atlas::owed(r, g),
        settled: AtlasDayView { days: s.days, ask: s.ask, paid: s.paid, calm: s.calm },
        tally: AtlasDayView { days: a.tally.days, ask: a.tally.ask, paid: a.tally.paid, calm: a.tally.calm },
        noticed: atlas::noticed(g),
        notice_land: atlas::notice_land(r),
        wake_land: atlas::wake_land(r),
        land_owned: crate::modules::economy::land_owned(g),
        strength: strength_now,
        calm: a.calm,
        rate_blocked: atlas::rate_blocker(g),
    })
}

/// Present now, or a seen event's condition was its presence.
fn adversary_seen(r: &Rules, g: &GameState, id: &str) -> bool {
    attention::present(r, g, id)
        || content().events.iter().any(|e| {
            matches!(&e.condition, Condition::AdversaryPresent { adversary } if adversary == id)
                && (g.career.seen_events.contains(&e.id) || g.career.completed_quests.contains(&e.id))
        })
}
