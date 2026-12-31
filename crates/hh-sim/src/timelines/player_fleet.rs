//! 307's reads for `hh-sim timelines`: the fleet by who made it, each run's land
//! owned, and ATLAS's timeline (his notice, the Insight paid and asked, each action's choice).
//!
//! **The fleet in three parts** (601), which sum to its strength:
//! - **the player's own ships** (Ships-group projects and AEGIS), as strong as they stand in the fleet: at the
//!   combat strength (the battle config's base × ship tech, the Aerospace rows) and the whole fleet's mix (542);
//! - **Earth's yards**, had the player done nothing: their ships' unit strengths × (the points the calendar
//!   curve alone gave ÷ the points made with every multiplier), at the base combat strength and their own mix.
//!   Earth Tech's ship types (a row opening one) are counted here;
//! - **what the player added to the yards**: the rest. Launches' and Orbital Drydocks' factor on their output,
//!   Earth Tech's rows on it, ship tech on their ships, and what the player's ships fill of their mix.

use crate::short_days::ShortDays;
use hh_core::state::GameState;
use hh_core::{Fx, Rules};
use serde::Serialize;
use std::collections::BTreeMap;

use crate::agents::generalist::Weighed;

/// The fleet at the arrival's day, split by who made it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FleetRead {
    /// The strength of the fleet that met wave 1 (`end.fleet_strength`): what `own_strength`, `yards_strength`
    /// and `added_strength` split. The rest here, but `ships`, is read on the last day played before the arrival.
    pub strength: Fx,
    pub ship_tech: Fx,
    /// Unit strengths summed, before the mix: the player's own ships, and the yards'.
    pub units_player: Fx,
    pub units_yard: Fx,
    /// (542) What the mix leaves of the fleet's strength, and of the yards' ships alone; and the
    /// launches' factor on the yards' output.
    pub mix: Fx,
    pub mix_yard: Fx,
    pub launch_bonus: Fx,
    /// Yard points made over the timeline: in all, and from the calendar curve alone.
    pub points: Fx,
    pub points_base: Fx,
    /// (601) The strength's three parts: the player's own ships, Earth's yards alone, and what launches,
    /// Drydocks and the like added to the yards.
    pub own_strength: Fx,
    pub yards_strength: Fx,
    pub added_strength: Fx,
    /// (337) Ships in the fleet that met wave 1, and the player's own on the last day played.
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
    /// (601) Days Introspect was open: its runs (`MarketRead::command_runs`) over them are the processors on it.
    pub introspect_days: u32,
    /// (601) His actions that asked for Insight and could be paid, by kind: those paid anything, then those not.
    pub choices: BTreeMap<String, [Choices; 2]>,
}

/// ATLAS's actions of one kind, paid or not: how many, and sums over them.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Choices {
    pub actions: u32,
    pub asked: Fx,
    pub paid: Fx,
    /// What the player reckoned each would cost and its price, in credits, at the last look that settled it:
    /// for one paid, the last that chose to pay. 0 for a player that weighs none.
    pub cost: Fx,
    pub price: Fx,
    /// Those paying in full would have saved more on than their price.
    pub worth: u32,
}

/// His next action while it stands.
#[derive(Default)]
struct Standing {
    key: (u32, String),
    price: Fx,
    paid: Fx,
    weighed: Option<Weighed>,
}

#[derive(Default)]
pub struct Reads {
    fleet: FleetRead,
    run: Vec<Fx>,
    runs: Vec<RunLand>,
    retirements: u32,
    atlas: AtlasRead,
    insight: Fx,
    next: Standing,
    short: ShortDays,
}

impl Reads {
    /// After a look: how the player weighed his next action.
    pub fn weighed(&mut self, g: &GameState, w: Option<&Weighed>) {
        // (Closes the last action first, if this is the first look since it landed.)
        self.choice(g);
        // (One being paid for keeps the last look that chose to pay.)
        if let Some(w) = w.filter(|w| w.pays || self.next.paid <= Fx::ZERO || self.next.weighed.is_none()) {
            self.next.weighed = Some(w.clone());
        }
    }

    /// His next action at a tick's start; the last one's choice closed once it is another.
    fn choice(&mut self, g: &GameState) {
        let a = &g.career.atlas;
        let Some(m) = a.next.as_ref() else { return };
        if (a.landed, &m.action) != (self.next.key.0, &self.next.key.1) {
            self.close_choice();
            self.next.key = (a.landed, m.action.clone());
        }
        (self.next.price, self.next.paid) = (m.price, m.paid);
    }

    fn close_choice(&mut self) {
        let x = std::mem::take(&mut self.next);
        let Some(w) = x.weighed.filter(|_| x.price > Fx::ZERO) else { return };
        let c = &mut self.atlas.choices.entry(x.key.1).or_default()[usize::from(x.paid <= Fx::ZERO)];
        c.actions += 1;
        c.asked += x.price;
        c.paid += x.paid;
        c.cost += w.cost;
        c.price += w.price;
        c.worth += u32::from(w.worth);
    }

    /// At a tick's start (the agent has acted): the run's land, Insight's rises and ATLAS.
    pub fn start(&mut self, g: &GameState) {
        if g.career.retirements != self.retirements {
            self.close_run();
            self.retirements = g.career.retirements;
        }
        self.run.push(hh_core::modules::economy::land_owned(g));
        self.short.note(g);
        let ins = g.amount(hh_core::modules::cortex::INSIGHT);
        if ins > self.insight {
            self.atlas.insight_gained += ins - self.insight;
        }
        self.insight = ins;
        self.choice(g);
        // (The Cortex and Introspect open together, for good.)
        self.atlas.introspect_days += u32::from(hh_core::modules::cortex::unlocked(g));
        let a = &g.career.atlas;
        self.atlas.noticed = a.noticed;
        self.atlas.acted = a.landed;
        self.atlas.asked = a.asked_total;
        self.atlas.paid = a.paid_total;
    }

    /// Each tick before the arrival's day (600: that day starts with wave 1 already fought): the yard points and the fleet now.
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
        let rules = hh_core::battle::shipped();
        let yours = sc::ships_mix(t.swarm.ships.iter().filter(|w| w.yours));
        let yards = sc::ships_mix(t.swarm.ships.iter().filter(|w| !w.yours));
        f.ships = t.swarm.ships.len() as u32;
        f.own_ships = t.swarm.ships.iter().filter(|w| w.yours).count() as u32;
        f.units_player = yours.total();
        f.units_yard = yards.total();
        f.mix = sc::ships_mix(&t.swarm.ships).factor(rules);
        f.mix_yard = yards.factor(rules);
        f.launch_bonus = sc::launch_factor(r, g);
        f.strength = sc::fleet_strength(r, g);
        f.ship_tech = sc::ship_tech(r, g);
        let base_cs = if f.ship_tech > Fx::ZERO { sc::combat_strength(r, g) / f.ship_tech } else { Fx::ZERO };
        let share = if f.points > Fx::ZERO { (f.points_base / f.points).min(Fx::ONE) } else { Fx::ONE };
        f.own_strength = yours.total() * f.mix * sc::combat_strength(r, g);
        f.yards_strength = yards.strength(rules) * share * base_cs;
        f.added_strength = f.strength - f.own_strength - f.yards_strength;
    }

    /// At a fall: `met`, the strength of the fleet that met wave 1, and its `ships`. What it has over the last day played before it (often a whole
    /// retirement's gap: 601) is ships Earth's yards finished since, split as the rest of theirs.
    pub fn met(&mut self, met: Fx, ships: u32) {
        let f = &mut self.fleet;
        f.ships = ships;
        let theirs = f.yards_strength + f.added_strength;
        if met <= Fx::ZERO || theirs <= Fx::ZERO {
            return;
        }
        f.yards_strength += (met - f.strength) * (f.yards_strength / theirs);
        f.added_strength = met - f.own_strength - f.yards_strength;
        f.strength = met;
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

    /// At the reveal, where timeline 1 starts (Act 1's run is no part of its reads), or at a
    /// saved state played on.
    pub fn clear(&mut self, g: &GameState) {
        *self = Reads::default();
        self.retirements = g.career.retirements;
        self.insight = g.amount(hh_core::modules::cortex::INSIGHT);
    }

    /// At a fall: the timeline's reads, cleared for the next.
    pub fn take(&mut self, g: &GameState) -> (FleetRead, Vec<RunLand>, AtlasRead, ShortDays) {
        self.close_run();
        self.close_choice();
        self.retirements = g.career.retirements;
        self.insight = g.amount(hh_core::modules::cortex::INSIGHT);
        let mut atlas = std::mem::take(&mut self.atlas);
        // What he was paid never reached the stock.
        atlas.insight_gained += atlas.paid;
        (std::mem::take(&mut self.fleet), std::mem::take(&mut self.runs), atlas, std::mem::take(&mut self.short))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (601) The three parts sum to the fleet that met wave 1, ships the yards finished in the last gap included.
    #[test]
    fn the_fleets_three_parts_sum_to_the_fleet_that_met_wave_one() {
        let fx = Fx::from_int;
        let fleet = FleetRead {
            strength: fx(100),
            own_strength: fx(20),
            yards_strength: fx(60),
            added_strength: fx(20),
            ..FleetRead::default()
        };
        let mut reads = Reads { fleet, ..Reads::default() };
        reads.met(fx(120), 9);
        let f = &reads.fleet;
        assert_eq!(f.own_strength + f.yards_strength + f.added_strength, fx(120));
        assert_eq!((f.strength, f.own_strength, f.yards_strength), (fx(120), fx(20), fx(75)));
        assert_eq!(f.ships, 9);
    }
}
