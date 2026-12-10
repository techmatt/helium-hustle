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
    /// (321) The run-year's start: ((timeline, run number), the run's speculator take and
    /// launch pay then), for the speculator share's read.
    year_start: ((u32, u32), Fx, Fx),
    /// (321) Fights read so far in a timeline: (timeline, count).
    fights_read: (u32, usize),
}

impl AchievementRead {
    fn best(&mut self, id: String, tl: u32, v: Fx) {
        let best = self.bests.entry((id, tl)).or_insert(v);
        *best = (*best).max(v);
    }

    /// (321) The event-settled entries' own reads: each run-year's speculator share
    /// (`<id>(pay)` the year's launch pay; `<id>` 1 less the share in a year paying at least
    /// the entry's floor), and each won wave's ships kept (its own wave's, if the entry names
    /// one) and strength ratio.
    fn read_events(&mut self, r: &Rules, g: &GameState, tl: u32) {
        let s = &g.run.stats;
        // A run is its timeline's and its number: run numbers restart each timeline.
        let run = (tl, g.career.run_number);
        if self.year_start.0 != run {
            self.year_start = (run, s.speculator_take, s.trade_credits);
        } else if g.run.day > 0 && g.run.day.is_multiple_of(ach::run_year_days(r)) {
            let (take, pay) = (s.speculator_take - self.year_start.1, s.trade_credits - self.year_start.2);
            self.year_start = (run, s.speculator_take, s.trade_credits);
            for a in &hh_core::content::content().achievements {
                if let C::SpeculatorShareInYear { pay_at_least, .. } = &a.condition {
                    self.best(format!("{}(pay)", a.id), tl, pay);
                    if pay >= *pay_at_least && pay > Fx::ZERO {
                        self.best(a.id.clone(), tl, Fx::ONE - take / (pay + take));
                    }
                }
            }
        }
        // A timeline read so far but no longer running ended this tick (a last wave won ends
        // it in the same tick): its last fights are in its history record.
        let (was, read) = self.fights_read;
        if was != 0 && g.saga.timeline.as_ref().is_none_or(|t| t.number != was) {
            if let Some(h) = g.saga.history.iter().rev().find(|h| h.number == was) {
                let rest: Vec<_> = h.battles.iter().skip(read).cloned().collect();
                self.read_fights(r, &rest, was);
            }
            self.fights_read = (0, 0);
        }
        let Some(t) = g.saga.timeline.as_ref() else { return };
        if self.fights_read.0 != t.number {
            self.fights_read = (t.number, 0);
        }
        let new: Vec<_> = t.battle.fights[self.fights_read.1..].to_vec();
        self.fights_read.1 = t.battle.fights.len();
        self.read_fights(r, &new, tl);
    }

    /// Each won fight's ships kept (an entry naming a wave: that wave's) and strength ratio.
    fn read_fights(&mut self, r: &Rules, fights: &[hh_core::state::WaveFight], tl: u32) {
        for f in fights.iter().filter(|f| f.outcome == "won") {
            let (kept, ratio) = (ach::ships_kept(f), ach::wave_ratio(r, f));
            for a in &hh_core::content::content().achievements {
                match &a.condition {
                    C::WaveWonKeepingShips { wave, .. } if wave.is_none_or(|w| w == f.wave) => {
                        self.best(a.id.clone(), tl, kept)
                    }
                    C::WaveWonAtRatio { .. } => self.best(a.id.clone(), tl, ratio),
                    _ => {}
                }
            }
        }
    }
}

impl AchievementRead {
    /// Reads `g` at a tick's end.
    pub(super) fn read(&mut self, r: &Rules, g: &GameState) {
        // Each entry's best standing by timeline (0: Act 1), its scope's count at the tick's
        // end; a launch's pay is the run's best launch.
        let tl = g.saga.timeline.as_ref().map_or(0, |t| t.number);
        self.read_events(r, g, tl);
        for a in &hh_core::content::content().achievements {
            let v = match &a.condition {
                C::ShipmentRevenue { good: None, .. } => Some(g.run.stats.best_launch),
                // One good's: its launches in the run's activity feed (trimmed, read each tick).
                C::ShipmentRevenue { good: Some(good), .. } => g
                    .run
                    .activity
                    .iter()
                    .filter(|x| x.kind == "shipment" && &x.id == good)
                    .filter_map(|x| x.amount)
                    .max(),
                // Read by `read_events`.
                C::SpeculatorShareInYear { .. } | C::WaveWonKeepingShips { .. } | C::WaveWonAtRatio { .. } => None,
                C::ShipClassesBuilt { .. } => {
                    self.best(format!("{}(open)", a.id), tl, Fx::from_int(i64::from(ach::ship_classes(g).1)));
                    Some(Fx::from_int(i64::from(ach::ship_classes(g).0)))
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
                self.best(a.id.clone(), tl, v);
                // A fixed program challenge's own count: only in a run still fixed.
                if a.fixed_program && ach::program_fixed(g) {
                    self.best(format!("{}(fixed)", a.id), tl, v);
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
