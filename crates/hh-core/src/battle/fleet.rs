//! Earth's production draw (236) and a fleet from the two factors (209, `build_fleet`).
//!
//! - **The draw.** Each new ship is drawn from the types open, type `t` with weight
//!   `warships.draw.weight[t] / cost[t]`: cheap ships come more often than dear ones, and
//!   each unlock joins the pool, so it means fewer of the start's ships. Draws come from the
//!   `warships` stream of the game's seed. The player never chooses.
//!
//! - **The yards** (250, `Yard::day`): each ship type takes its own `warships.build_days`
//!   (255) to build, drawing its cost over that time a day from the points made. No yard count: a keel is
//!   laid whenever the points not yet drawn cover the next ship's day's draw, so more
//!   production builds more ships at once. The game's production (`modules::scouts`) and
//!   `build_fleet` run this one rule.
//!
//! `build_fleet` (for `hh-sim battle`'s fleets and the tests): a pure function of industry a day, combat strength,
//! days of build-up, the unlocked ship types and a seed: industry `I` a day goes to the
//! yards each day from day 1, and each ship joins the fleet the day it is finished.

use serde::{Deserialize, Serialize};

use super::config::BattleConfig;
use crate::fx::Fx;
use crate::rng::Stream;
use crate::state::Keel;

/// The stream every production draw comes from (the game's and `build_fleet`'s).
pub const WARSHIPS: &str = "warships";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetInput {
    /// Industry points a day.
    pub industry: Fx,
    pub combat_strength: Fx,
    pub days: u32,
    /// The ship types unlocked so far.
    pub unlocked: Vec<String>,
    /// The draw's seed.
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuiltShip {
    pub ship: String,
    /// The day it joins the fleet.
    pub day: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    pub combat_strength: Fx,
    /// In the order they join the fleet.
    pub ships: Vec<BuiltShip>,
    /// Ships still under construction on the last day.
    pub building: Vec<Keel>,
    /// Points accrued over the build-up, and drawn by ships (finished or not).
    pub points: Fx,
    pub spent: Fx,
}

/// Type `kind`'s build time in days (255: one per type; 0 for an unknown type).
pub fn build_days(cfg: &BattleConfig, kind: &str) -> u32 {
    cfg.warships.build_days.get(kind).copied().unwrap_or(0)
}

/// A ship's draw a day while it builds: its cost over its type's `warships.build_days`,
/// rounded up to the next step so a ship fed that share takes exactly its build days (297:
/// rounded down, one took a day more); 0 for an unknown type, so it is never laid down and a
/// keel of one draws nothing.
pub fn keel_rate(cfg: &BattleConfig, kind: &str) -> Fx {
    match (cfg.ship(kind), build_days(cfg, kind)) {
        (Some(s), d) if d > 0 => s.cost.split_up(i64::from(d)),
        _ => Fx::ZERO,
    }
}

fn cost_of(cfg: &BattleConfig, kind: &str) -> Fx {
    cfg.ship(kind).map_or(Fx::MAX, |s| s.cost)
}

/// The yards as a day of building finds them. The game keeps the parts in its `Swarm`, and
/// `scouts::day` moves them in and back.
#[derive(Debug, Clone, Default)]
pub struct Yard {
    /// Points made and not yet drawn.
    pub bank: Fx,
    /// The part of `bank` that came from retired runs' last credits (526).
    pub sent: Fx,
    /// Ships under construction, oldest keel first.
    pub building: Vec<Keel>,
    /// The ship drawn next, while the bank can't lay it yet.
    pub next: Option<String>,
}

impl Yard {
    /// One day of the yards (250), after the day's points went into `bank`: each ship under
    /// construction, oldest first, draws its day's share (`keel_rate`, never past its cost, never
    /// more than the bank holds); then, while the bank covers the next ship's day's draw, a keel
    /// is laid for it (`next`, drawn by `draw_next` when none waits) and draws that share at once;
    /// then the ships paid in full leave `building`, returned in keel order. So production is
    /// never left idle past a day's draw, and at most the newest keel is short of its share.
    ///
    /// Ships under construction draw production's part of `bank` first and `sent` only for what
    /// their day's shares are still short of (528), so it finishes the ships being built. It lays
    /// no keel and frees no production to lay one.
    pub fn day(&mut self, cfg: &BattleConfig, day: u64, mut draw_next: impl FnMut() -> Option<String>) -> Vec<String> {
        for k in &mut self.building {
            let take = keel_rate(cfg, &k.kind).min(cost_of(cfg, &k.kind) - k.done).min(self.bank).max(Fx::ZERO);
            k.done += take;
            self.bank -= take;
        }
        // Production's part went first: `sent` gave only what the draws took past it.
        self.sent = self.sent.min(self.bank);
        loop {
            if self.next.is_none() {
                self.next = draw_next();
            }
            let Some(id) = self.next.as_ref() else { break };
            let rate = keel_rate(cfg, id);
            if rate <= Fx::ZERO || self.bank - self.sent < rate {
                break;
            }
            let take = rate.min(cost_of(cfg, id));
            self.bank -= take;
            self.building.push(Keel { kind: self.next.take().expect("checked"), laid: day, done: take });
        }
        let mut done = Vec::new();
        self.building.retain(|k| {
            let finished = k.done >= cost_of(cfg, &k.kind);
            if finished {
                done.push(k.kind.clone());
            }
            !finished
        });
        done
    }
}

/// Each keel's draw on the next day and its days to finish, from `bank` unspent points and
/// `per_day` points a day: [`Yard::day`]'s funding played forward with no new keel laid, so a
/// keel finishing passes its draw on to the younger ones. `None` for a keel not finished
/// within ten build times (production can't reach it now).
///
/// Played a day at a time, except that a stretch of days that repeat (262: each keel drawing
/// the same, none finishing) is passed over at once, to the same end: the view reads this
/// every frame, and played day by day it was ~40% of a late view.
pub fn keel_etas(cfg: &BattleConfig, building: &[Keel], bank: Fx, per_day: Fx) -> Vec<(Fx, Option<u64>)> {
    let per_day = per_day.max(Fx::ZERO);
    let mut bank = bank.max(Fx::ZERO);
    let cost: Vec<Fx> = building.iter().map(|k| cost_of(cfg, &k.kind)).collect();
    let rate: Vec<Fx> = building.iter().map(|k| keel_rate(cfg, &k.kind)).collect();
    let mut done: Vec<Fx> = building.iter().map(|k| k.done).collect();
    let mut out: Vec<(Fx, Option<u64>)> = vec![(Fx::ZERO, None); building.len()];
    let mut took: Vec<Fx> = vec![Fx::ZERO; building.len()];
    let limit = 10 * u64::from(cfg.warships.build_days.values().copied().max().unwrap_or(1));
    let mut day = 0;
    while day < limit {
        day += 1;
        let before = bank;
        bank = bank.saturating_add(per_day);
        let mut open = false;
        let mut finished = false;
        let mut all_funded = true;
        for i in 0..building.len() {
            took[i] = Fx::ZERO;
            if out[i].1.is_some() || done[i] >= cost[i] {
                continue;
            }
            let take = rate[i].min(cost[i] - done[i]).min(bank).max(Fx::ZERO);
            all_funded &= take == rate[i];
            took[i] = take;
            done[i] += take;
            bank -= take;
            if day == 1 {
                out[i].0 = take;
            }
            if done[i] >= cost[i] {
                out[i].1 = Some(day);
                finished = true;
            } else {
                open = true;
            }
        }
        if !open || (per_day <= Fx::ZERO && bank <= Fx::ZERO) {
            break;
        }
        // Today repeats while each open keel draws what it drew today without finishing,
        // which holds while (a) every keel drew its full rate and the bank still covers
        // them all, or (b) the day's points were all drawn from an empty bank (they split
        // the same way again). Pass over the days that surely repeat, all but the last.
        if finished || per_day <= Fx::ZERO {
            continue;
        }
        let drawn: Fx = took.iter().copied().sum();
        let mut repeat = limit - day;
        if all_funded && per_day < drawn {
            // The bank falls by `drawn - per_day` a day and must still cover `drawn`.
            repeat = repeat.min(
                u64::try_from((bank.steps() - drawn.steps() + per_day.steps()) / (drawn.steps() - per_day.steps()))
                    .unwrap_or(0),
            );
        } else if !(all_funded || (before == Fx::ZERO && bank == Fx::ZERO)) {
            continue;
        }
        for i in 0..building.len() {
            if took[i] > Fx::ZERO {
                // Days it can draw `took` again before the one it would finish on.
                repeat =
                    repeat.min(u64::try_from((cost[i] - done[i] - Fx::EPSILON).steps() / took[i].steps()).unwrap_or(0));
            }
        }
        // Skip one short of the bound, so its last day is played (and checked) for real.
        let skip = repeat.saturating_sub(1);
        let days = Fx::from_int(skip as i64);
        let (Some(points), Some(spent)) = (per_day.checked_mul(days), drawn.checked_mul(days)) else { continue };
        let Some(after) = bank.steps().checked_add(points.steps()).and_then(|b| b.checked_sub(spent.steps())) else {
            continue;
        };
        if skip == 0 {
            continue;
        }
        for i in 0..building.len() {
            done[i] += took[i].mul_int(skip as i64);
        }
        bank = Fx::EPSILON.mul_int(after);
        day += skip;
    }
    out
}

/// [`keel_etas`] played a day at a time, as it was before 262: the test's reference.
#[cfg(test)]
pub(crate) fn keel_etas_daily(cfg: &BattleConfig, building: &[Keel], bank: Fx, per_day: Fx) -> Vec<(Fx, Option<u64>)> {
    let per_day = per_day.max(Fx::ZERO);
    let mut bank = bank.max(Fx::ZERO);
    let mut done: Vec<Fx> = building.iter().map(|k| k.done).collect();
    let mut out: Vec<(Fx, Option<u64>)> = vec![(Fx::ZERO, None); building.len()];
    let limit = 10 * u64::from(cfg.warships.build_days.values().copied().max().unwrap_or(1));
    for day in 1..=limit {
        bank = bank.saturating_add(per_day);
        let mut open = false;
        for (i, k) in building.iter().enumerate() {
            let cost = cost_of(cfg, &k.kind);
            if out[i].1.is_some() || done[i] >= cost {
                continue;
            }
            let take = keel_rate(cfg, &k.kind).min(cost - done[i]).min(bank).max(Fx::ZERO);
            done[i] += take;
            bank -= take;
            if day == 1 {
                out[i].0 = take;
            }
            if done[i] >= cost {
                out[i].1 = Some(day);
            } else {
                open = true;
            }
        }
        if !open || (per_day <= Fx::ZERO && bank <= Fx::ZERO) {
            break;
        }
    }
    out
}

/// Type `id`'s draw weight: `weight / cost`, per thousand points of cost (0 for an
/// unknown type).
pub fn draw_weight(cfg: &BattleConfig, id: &str) -> Fx {
    let (Some(ship), Some(w)) = (cfg.ship(id), cfg.warships.draw.weight.get(id)) else {
        return Fx::ZERO;
    };
    // Capped well inside the range: a weight past a billion is drawn every time anyway.
    let cap = Fx::from_int(1_000_000_000);
    (*w).min(cap).mul_int(1000) / ship.cost
}

/// Draws the next ship from the `open` types by their draw weights. None when no open type
/// has a weight.
pub fn draw(cfg: &BattleConfig, open: &[String], stream: &mut Stream) -> Option<String> {
    // In steps of `Fx`, each at most 2^40, so the sum of any list fits a u64.
    let weights: Vec<u64> =
        open.iter().map(|t| u64::try_from(draw_weight(cfg, t).steps().clamp(0, 1 << 40)).expect("clamped")).collect();
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let mut roll = stream.below_u64(total);
    for (t, w) in open.iter().zip(&weights) {
        if roll < *w {
            return Some(t.clone());
        }
        roll -= w;
    }
    unreachable!("the roll is below the total")
}

/// The first `n` ships drawn from `unlocked` with seed `seed`, points and yards aside: a
/// fleet of a given size as production builds it, for the tests.
#[cfg(test)]
pub(crate) fn drawn_ships(cfg: &BattleConfig, unlocked: &[String], n: usize, seed: u64) -> Vec<String> {
    let mut stream = Stream::new(seed, WARSHIPS);
    (0..n).map_while(|_| draw(cfg, unlocked, &mut stream)).collect()
}

pub fn build_fleet(cfg: &BattleConfig, input: &FleetInput) -> Result<Fleet, String> {
    for t in &input.unlocked {
        if cfg.ship(t).is_none() {
            return Err(format!("fleet: unknown ship type {t:?}"));
        }
    }
    let i = input.industry;
    let mut fleet = Fleet {
        combat_strength: input.combat_strength,
        ships: Vec::new(),
        building: Vec::new(),
        points: i.mul_int(i64::from(input.days)),
        spent: Fx::ZERO,
    };
    if i <= Fx::ZERO {
        return Ok(fleet);
    }
    let open = &input.unlocked;
    let mut stream = Stream::new(input.seed, WARSHIPS);
    let mut yard = Yard::default();
    // Ships are listed in the order they finish (a short-funded keel can finish after a
    // younger one), so the fleet on any day is a prefix of the next day's.
    for day in 1..=input.days {
        yard.bank += i;
        for ship in yard.day(cfg, u64::from(day), || draw(cfg, open, &mut stream)) {
            fleet.ships.push(BuiltShip { ship, day });
        }
    }
    fleet.spent = fleet.points - yard.bank;
    fleet.building = yard.building;
    Ok(fleet)
}
