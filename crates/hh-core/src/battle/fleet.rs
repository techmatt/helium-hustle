//! What Earth's yards build (542) and a fleet from the two factors (209, `build_fleet`).
//!
//! - **What is built.** Each new keel is of the open type the yards have spent the fewest ship
//!   points on ([`next_type`]), so every open type gets an equal part of the points. A type a
//!   track opens joins level with the others. The player never chooses.
//!
//! - **The yards** (250, `Yard::day`): each ship takes its class's `build_days`
//!   (255) to build, drawing its cost over that time a day from the points made. No yard count: a keel is
//!   laid whenever the points not yet drawn cover the next ship's day's draw, so more
//!   production builds more ships at once. The game's production (`modules::scouts`) and
//!   `build_fleet` run this one rule.
//!
//! `build_fleet` (for `hh-sim battle`'s fleets and the tests): a pure function of industry a day, combat strength,
//! days of build-up and the unlocked ship types: industry `I` a day goes to the
//! yards each day from day 1, and each ship joins the fleet the day it is finished.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::config::BattleConfig;
use crate::fx::Fx;
use crate::state::Keel;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetInput {
    /// Industry points a day.
    pub industry: Fx,
    pub combat_strength: Fx,
    pub days: u32,
    /// The ship types unlocked so far.
    pub unlocked: Vec<String>,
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

/// Type `kind`'s build time in days (255: one per class; 0 for an unknown type).
pub fn build_days(cfg: &BattleConfig, kind: &str) -> u32 {
    cfg.ship(kind).map_or(0, |s| s.class.build_days)
}

/// A ship's draw a day while it builds: its cost over its class's `build_days`,
/// rounded up to the next step so a ship fed that share takes exactly its build days (297:
/// rounded down, one took a day more); 0 for an unknown type, so it is never laid down and a
/// keel of one draws nothing.
pub fn keel_rate(cfg: &BattleConfig, kind: &str) -> Fx {
    match (cfg.ship(kind), build_days(cfg, kind)) {
        (Some(s), d) if d > 0 => s.class.cost.split_up(i64::from(d)),
        _ => Fx::ZERO,
    }
}

fn cost_of(cfg: &BattleConfig, kind: &str) -> Fx {
    cfg.ship(kind).map_or(Fx::MAX, |s| s.class.cost)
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
    /// Ship points spent on each type: its cost, as its keel is laid. A type joins at the
    /// least of the others ([`next_type`]).
    pub spent: BTreeMap<String, Fx>,
}

/// The type the yards build next: of `open`, the one with the fewest points `spent` (the first
/// in `open` on a tie). One not in `spent` yet stands level with the least of the others, so a
/// newly opened type catches nothing up. None with no type open.
pub fn next_type<'a>(open: &'a [String], spent: &BTreeMap<String, Fx>) -> Option<&'a String> {
    let level = joins_at(open, spent);
    open.iter().min_by_key(|t| spent.get(*t).copied().unwrap_or(level))
}

/// The points a newly opened type starts from: the least spent on any other of `open`.
fn joins_at(open: &[String], spent: &BTreeMap<String, Fx>) -> Fx {
    open.iter().filter_map(|t| spent.get(t)).min().copied().unwrap_or(Fx::ZERO)
}

impl Yard {
    /// One day of the yards (250), after the day's points went into `bank`: each ship under
    /// construction, oldest first, draws its day's share (`keel_rate`, never past its cost, never
    /// more than the bank holds); then, while the bank covers the next ship's day's draw, a keel
    /// is laid for it ([`next_type`] of the `open` types) and draws that share at once;
    /// then the ships paid in full leave `building`, returned in keel order. So production is
    /// never left idle past a day's draw, and at most the newest keel is short of its share.
    ///
    /// Ships under construction draw production's part of `bank` first and `sent` only for what
    /// their day's shares are still short of (528), so it finishes the ships being built. It lays
    /// no keel and frees no production to lay one.
    ///
    /// `open` is asked only when the bank could lay some ship (305: most days it can't).
    pub fn day(&mut self, cfg: &BattleConfig, day: u64, open: impl FnOnce() -> Vec<String>) -> Vec<String> {
        for k in &mut self.building {
            let take = keel_rate(cfg, &k.kind).min(cost_of(cfg, &k.kind) - k.done).min(self.bank).max(Fx::ZERO);
            k.done += take;
            self.bank -= take;
        }
        // Production's part went first: `sent` gave only what the draws took past it.
        self.sent = self.sent.min(self.bank);
        let least = cfg.ships.iter().map(|s| keel_rate(cfg, &s.id)).min().unwrap_or(Fx::MAX);
        if self.bank - self.sent >= least {
            let open = open();
            // Every open type is on the books from here on, so one opened now joins level.
            let level = joins_at(&open, &self.spent);
            for t in &open {
                self.spent.entry(t.clone()).or_insert(level);
            }
            while let Some(id) = next_type(&open, &self.spent) {
                let rate = keel_rate(cfg, id);
                if rate <= Fx::ZERO || self.bank - self.sent < rate {
                    break;
                }
                let cost = cost_of(cfg, id);
                let take = rate.min(cost);
                self.bank -= take;
                self.building.push(Keel { kind: id.clone(), laid: day, done: take });
                *self.spent.get_mut(id).expect("on the books") += cost;
            }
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
    let limit = 10 * u64::from(longest_build(cfg));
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

/// (596) A keel's days to finish at its full draw a day; one whose [`keel_etas`] says more is
/// slowed by output short of the draws. None for an unknown type.
pub fn full_draw_days(cfg: &BattleConfig, keel: &Keel) -> Option<u64> {
    let (left, rate) = ((cost_of(cfg, &keel.kind) - keel.done).steps(), keel_rate(cfg, &keel.kind).steps());
    (rate > 0).then(|| u64::try_from((left + rate - 1) / rate).unwrap_or(0))
}

/// The longest build time of any type.
fn longest_build(cfg: &BattleConfig) -> u32 {
    cfg.ships.iter().map(|s| s.class.build_days).max().unwrap_or(1)
}

/// [`keel_etas`] played a day at a time, as it was before 262: the test's reference.
#[cfg(test)]
pub(crate) fn keel_etas_daily(cfg: &BattleConfig, building: &[Keel], bank: Fx, per_day: Fx) -> Vec<(Fx, Option<u64>)> {
    let per_day = per_day.max(Fx::ZERO);
    let mut bank = bank.max(Fx::ZERO);
    let mut done: Vec<Fx> = building.iter().map(|k| k.done).collect();
    let mut out: Vec<(Fx, Option<u64>)> = vec![(Fx::ZERO, None); building.len()];
    let limit = 10 * u64::from(longest_build(cfg));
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

/// The first `n` ships the yards build from `open`, points and yards aside: a fleet of a given
/// size as production builds it (the warships cheat's, and the tests').
pub fn first_ships(cfg: &BattleConfig, open: &[String], n: usize) -> Vec<String> {
    let mut spent: BTreeMap<String, Fx> = open.iter().map(|t| (t.clone(), Fx::ZERO)).collect();
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let Some(t) = next_type(open, &spent) else { break };
        out.push(t.clone());
        *spent.entry(t.clone()).or_insert(Fx::ZERO) += cost_of(cfg, t);
    }
    out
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
    let mut yard = Yard::default();
    // Ships are listed in the order they finish (a short-funded keel can finish after a
    // younger one), so the fleet on any day is a prefix of the next day's.
    for day in 1..=input.days {
        yard.bank += i;
        for ship in yard.day(cfg, u64::from(day), || input.unlocked.clone()) {
            fleet.ships.push(BuiltShip { ship, day });
        }
    }
    fleet.spent = fleet.points - yard.bank;
    fleet.building = yard.building;
    Ok(fleet)
}
