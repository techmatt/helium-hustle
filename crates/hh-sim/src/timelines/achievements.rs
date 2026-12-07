//! 282's achievements read inside `hh-sim timelines` (split out of `timelines.rs` in 285):
//! each entry as the career earned it, and each entry's best standing by timeline, for
//! calibrating the grid. A per-tick reader the career's `Watch` calls after each tick.

use std::collections::BTreeMap;

use hh_core::content::AchievementCondition as C;
use hh_core::modules::achievements as ach;
use hh_core::{Fx, GameState, Rules};
use serde::Serialize;

/// An achievement entry earned (282's calibration read): when, by tick, timeline (0 before
/// the reveal: Act 1), run and the run's day, and the calendar year (none in Act 1).
#[derive(Debug, Clone, Serialize)]
pub struct Earned {
    pub id: String,
    pub tick: u64,
    pub timeline: u32,
    pub run: u32,
    pub day: u64,
    pub year: Option<i64>,
}

#[derive(Default)]
pub(super) struct AchievementRead {
    /// Each achievement entry as the career earned it.
    pub earned: Vec<Earned>,
    /// Each entry's best standing by timeline (0: Act 1).
    pub bests: BTreeMap<(String, u32), Fx>,
}

impl AchievementRead {
    /// Reads `g` at a tick's end.
    pub(super) fn read(&mut self, r: &Rules, g: &GameState) {
        // Each entry's best standing by timeline (0: Act 1), its scope's count at the tick's
        // end; a launch's pay is the run's best launch.
        let tl = g.saga.timeline.as_ref().map_or(0, |t| t.number);
        for a in &hh_core::content::content().achievements {
            let v = match &a.condition {
                C::ShipmentRevenue { .. } => Some(g.run.stats.best_launch),
                // A good shipped today: its demand is the day's (set at step 4), the launches'.
                C::ShipmentDemand { .. } => {
                    g.run.today.shipped.keys().filter_map(|k| g.run.markets.get(k).map(|m| m.demand)).max()
                }
                // The cost of the fleet that met wave 1, once it has.
                C::WaveWonUnderCost { .. } => g
                    .saga
                    .timeline
                    .as_ref()
                    .and_then(|t| t.battle.fights.first())
                    .map(|f| ach::fleet_cost(&f.start.ships)),
                c => ach::standing(r, g, c).filter(|_| ach::window_open(r, g, c)).map(|s| s.0),
            };
            if let Some(v) = v {
                let best = self.bests.entry((a.id.clone(), tl)).or_insert(v);
                *best = (*best).max(v);
                // A fixed program challenge's own count: only in a run still fixed.
                if a.fixed_program && ach::program_fixed(g) {
                    let best = self.bests.entry((format!("{}(fixed)", a.id), tl)).or_insert(v);
                    *best = (*best).max(v);
                }
            }
        }
        for id in &g.career.achievements {
            if !self.earned.iter().any(|e| &e.id == id) {
                self.earned.push(Earned {
                    id: id.clone(),
                    tick: g.tick,
                    timeline: g.saga.timeline.as_ref().map_or(0, |t| t.number),
                    run: g.career.run_number,
                    day: g.run.day,
                    year: hh_core::modules::timeline::year(r, g),
                });
            }
        }
    }

    /// The entries earned, and the bests as rows: (entry, timeline, best).
    pub(super) fn into_parts(self) -> (Vec<Earned>, Vec<(String, u32, Fx)>) {
        (self.earned, self.bests.into_iter().map(|((id, t), v)| (id, t, v)).collect())
    }
}
