//! 307's reads for `hh-sim timelines`: the fleet the player directly makes, each run's land
//! owned, and ATLAS's timeline (his notice, the Insight paid and asked).
//!
//! **The player's fleet.** Earth's fleet at the arrival is its yards' ships plus the player's
//! own (Ships-group projects and AEGIS), all at the combat strength (the battle config's
//! base × ship tech, the Aerospace rows). Earth on its own would have its yards' ships built
//! from its calendar curve alone, at shipyard multiplier 1 and ship tech 1. So the yards'
//! own part is their ships' unit strengths × (the points the curve alone gave ÷ the points
//! made with every multiplier: the launches' factor and Earth Tech's rows), at the base
//! combat strength; the player's part is the rest. Earth Tech's ship types (a row opening a
//! class) are counted as Earth's: no counterfactual draw is played. A Ship of Your Own's
//! bonus ship counts as Earth's (once a career, in an early timeline).

use hh_core::state::GameState;
use hh_core::{Fx, Rules};
use serde::Serialize;

/// The fleet at the arrival's day, split by who made it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FleetRead {
    /// Earth's fleet strength estimate (`production::fleet_strength`).
    pub strength: Fx,
    pub ship_tech: Fx,
    /// Unit strengths summed: the player's own ships, and the yards'.
    pub units_player: Fx,
    pub units_yard: Fx,
    /// Yard points made over the timeline: in all, and from the calendar curve alone.
    pub points: Fx,
    pub points_base: Fx,
    /// What Earth would have made alone, and the rest (the player's).
    pub earth_own: Fx,
    pub player_made: Fx,
    /// (337) Ships in the fleet, and the player's own among them (Ships-group completions).
    pub ships: u32,
    pub own_ships: u32,
}

/// One run's land owned (307's notice threshold read).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RunLand {
    pub ticks: u32,
    pub at_three_quarters: Fx,
    pub peak: Fx,
}

/// ATLAS over a timeline (307).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AtlasRead {
    /// The timeline day he noticed the player, if he did.
    pub noticed: Option<u64>,
    pub acted: u32,
    pub asked: Fx,
    pub paid: Fx,
    /// Insight the player gained over the timeline (every rise in the stock, plus what he
    /// was paid).
    pub insight_gained: Fx,
}

#[derive(Default)]
pub struct Reads {
    fleet: FleetRead,
    run: Vec<Fx>,
    runs: Vec<RunLand>,
    retirements: u32,
    atlas: AtlasRead,
    insight: Fx,
}

fn units<'a>(kinds: impl IntoIterator<Item = &'a str>) -> Fx {
    let rules = hh_core::battle::shipped();
    kinds.into_iter().fold(Fx::ZERO, |s, k| s + hh_core::battle::unit_strength(rules, k))
}

impl Reads {
    /// At a tick's start (the agent has acted): the run's land, Insight's rises and ATLAS.
    pub fn start(&mut self, g: &GameState) {
        if g.career.retirements != self.retirements {
            self.close_run();
            self.retirements = g.career.retirements;
        }
        self.run.push(hh_core::modules::economy::land_owned(g));
        let ins = g.amount(hh_core::modules::cortex::INSIGHT);
        if ins > self.insight {
            self.atlas.insight_gained += ins - self.insight;
        }
        self.insight = ins;
        let a = &g.career.atlas;
        self.atlas.noticed = a.noticed;
        self.atlas.acted = a.landed;
        self.atlas.asked = a.asked_total;
        self.atlas.paid = a.paid_total;
    }

    /// Each tick up to the arrival's day (its start): the yard points and the fleet now.
    pub fn before_arrival(&mut self, r: &Rules, g: &GameState) {
        use hh_core::modules::scouts as sc;
        let Some(t) = g.saga.timeline.as_ref() else { return };
        let k = sc::output_per_year(r, g);
        let m = hh_core::modifiers::modifier(r, g, sc::LAUNCH_KEY);
        let f = &mut self.fleet;
        f.points += k;
        if m > Fx::ZERO {
            f.points_base += k / m;
        }
        let c = hh_core::content::content();
        // The player's ships: each project's ship rewards, once per completion (the names
        // borrowed: this runs every tick).
        let player = || {
            c.projects
                .iter()
                .filter(|p| p.rewards.iter().any(|rw| matches!(rw, hh_core::content::ProjectReward::Ship { .. })))
                .flat_map(|p| {
                    let n = hh_core::modules::projects::completions(g, p) as usize;
                    p.rewards
                        .iter()
                        .filter_map(|rw| match rw {
                            hh_core::content::ProjectReward::Ship { ship } => Some(ship.as_str()),
                            _ => None,
                        })
                        .flat_map(move |s| std::iter::repeat_n(s, n))
                })
        };
        f.ships = t.swarm.ships.len() as u32;
        f.own_ships = player().count() as u32;
        f.units_player = units(player());
        f.units_yard = units(t.swarm.ships.iter().map(|w| w.kind.as_str())) - f.units_player;
        f.strength = sc::fleet_strength(r, g);
        f.ship_tech = sc::ship_tech(r, g);
        let base_cs = if f.ship_tech > Fx::ZERO { sc::combat_strength(r, g) / f.ship_tech } else { Fx::ZERO };
        let share = if f.points > Fx::ZERO { (f.points_base / f.points).min(Fx::ONE) } else { Fx::ONE };
        f.earth_own = f.units_yard.max(Fx::ZERO) * share * base_cs;
        f.player_made = f.strength - f.earth_own;
    }

    fn close_run(&mut self) {
        if self.run.is_empty() {
            return;
        }
        let i = (self.run.len() * 3 / 4).min(self.run.len() - 1);
        let peak = self.run.iter().copied().fold(Fx::ZERO, Fx::max);
        self.runs.push(RunLand { ticks: self.run.len() as u32, at_three_quarters: self.run[i], peak });
        self.run.clear();
    }

    /// At the reveal, where timeline 1 starts: Act 1's run is no part of its reads.
    pub fn clear(&mut self, g: &GameState) {
        *self = Reads::default();
        self.retirements = g.career.retirements;
        self.insight = g.amount(hh_core::modules::cortex::INSIGHT);
    }

    /// At a fall: the timeline's reads, cleared for the next.
    pub fn take(&mut self, g: &GameState) -> (FleetRead, Vec<RunLand>, AtlasRead) {
        self.close_run();
        self.retirements = g.career.retirements;
        self.insight = g.amount(hh_core::modules::cortex::INSIGHT);
        let mut atlas = std::mem::take(&mut self.atlas);
        // What he was paid never reached the stock.
        atlas.insight_gained += atlas.paid;
        (std::mem::take(&mut self.fleet), std::mem::take(&mut self.runs), atlas)
    }
}
