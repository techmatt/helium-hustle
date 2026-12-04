//! Earth's production draw (236) and the battle mock's fleet from the two factors (209).
//!
//! - **The draw.** Each new ship is drawn from the types open, type `t` with weight
//!   `warships.draw.weight[t] × m_t / cost[t]`: cheap ships come more often than dear ones,
//!   and `m_t` (the game's `1 + track_boost × the points of the Earth Tech track that opens
//!   t`; 1 for a start type and in the mock) favors an advancing track's own ships, so each
//!   unlock means fewer of the start's ships. Draws come from the `warships` stream of the
//!   game's seed. The player never chooses.
//!
//! The mock's fleet (`build_fleet`), a pure function of industry a day, combat strength,
//! days of build-up, the unlocked ship types and a seed:
//!
//! - **Points.** Industry `I` a day accrues `I × d` points by day `d`.
//! - **Yards.** Each config yard whose `industry` threshold `I` reaches (and whose size an
//!   unlocked type with a weight needs) is bought first, in config order, its cost from the
//!   points; the shipped config's first small yard is free. Yard `j` is ready on day
//!   `⌈Y_j / I⌉`, `Y_j` the yards' cost so far.
//! - **Ships.** Drawn one after another (above). Ship `k`, with `C_k` the cost of ships
//!   1..=k and `Y` all the yards' cost, can start once its points are in, on day
//!   `⌈(Y + C_k) / I⌉`, and when a yard of its size is free (each yard builds one ship at a
//!   time, `yard_days` of its size), never before the ship of its size ahead of it (a big
//!   ship waiting for its yard holds up no small one); it joins the fleet when finished.

use serde::{Deserialize, Serialize};

use super::config::{BattleConfig, Size};
use crate::fx::Fx;
use crate::rng::Stream;

/// The stream every production draw comes from (the game's, the mock's and the sweeps').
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
pub struct BoughtYard {
    pub size: Size,
    pub day: u32,
    pub cost: Fx,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    pub combat_strength: Fx,
    /// In the order they join the fleet.
    pub ships: Vec<BuiltShip>,
    pub yards: Vec<BoughtYard>,
    /// Points accrued over the build-up, and spent on yards and ships.
    pub points: Fx,
    pub spent: Fx,
}

/// The day `cost` points are in at `industry` a day: `⌈cost / industry⌉`.
fn day_paid(cost: Fx, industry: Fx) -> i64 {
    let q = (cost / industry).floor_int();
    if Fx::from_int(q) * industry < cost {
        q + 1
    } else {
        q
    }
}

/// Type `id`'s draw weight at multiplier `mult`: `weight × mult / cost`, per thousand
/// points of cost (0 for an unknown type).
pub fn draw_weight(cfg: &BattleConfig, id: &str, mult: Fx) -> Fx {
    let (Some(ship), Some(w)) = (cfg.ship(id), cfg.warships.draw.weight.get(id)) else {
        return Fx::ZERO;
    };
    // Capped well inside the range: a weight past a billion is drawn every time anyway.
    let cap = Fx::from_int(1_000_000_000);
    w.checked_mul(mult).unwrap_or(cap).min(cap).mul_int(1000) / ship.cost
}

/// The multiplier of a type whose Earth Tech track has `points`: `1 + track_boost × points`.
pub fn track_mult(cfg: &BattleConfig, points: Fx) -> Fx {
    let boost = cfg.warships.draw.track_boost.checked_mul(points.max(Fx::ZERO)).unwrap_or(Fx::MAX);
    Fx::ONE.saturating_add(boost)
}

/// Draws the next ship from `open` (each type with its multiplier) by their draw weights.
/// None when no open type has a weight.
pub fn draw(cfg: &BattleConfig, open: &[(String, Fx)], stream: &mut Stream) -> Option<String> {
    // In steps of `Fx`, each at most 2^40, so the sum of any list fits a u64.
    let weights: Vec<u64> =
        open.iter().map(|(t, m)| u64::try_from(draw_weight(cfg, t, *m).steps().clamp(0, 1 << 40)).expect("clamped")).collect();
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let mut roll = stream.below_u64(total);
    for ((t, _), w) in open.iter().zip(&weights) {
        if roll < *w {
            return Some(t.clone());
        }
        roll -= w;
    }
    unreachable!("the roll is below the total")
}

/// `unlocked` at multiplier 1 each (the mock's and the sweeps' draw).
fn flat(unlocked: &[String]) -> Vec<(String, Fx)> {
    unlocked.iter().map(|t| (t.clone(), Fx::ONE)).collect()
}

/// The first `n` ships drawn from `unlocked` (multiplier 1 each) with seed `seed`, points
/// and yards aside: a fleet of a given size as production builds it (for sweeps and the
/// bars, which count ships).
pub fn drawn_ships(cfg: &BattleConfig, unlocked: &[String], n: usize, seed: u64) -> Vec<String> {
    let open = flat(unlocked);
    let mut stream = Stream::new(seed, WARSHIPS);
    (0..n).map_while(|_| draw(cfg, &open, &mut stream)).collect()
}

pub fn build_fleet(cfg: &BattleConfig, input: &FleetInput) -> Result<Fleet, String> {
    for t in &input.unlocked {
        if cfg.ship(t).is_none() {
            return Err(format!("fleet: unknown ship type {t:?}"));
        }
    }
    let days = i64::from(input.days);
    let i = input.industry;
    let mut fleet = Fleet {
        combat_strength: input.combat_strength,
        ships: Vec::new(),
        yards: Vec::new(),
        points: i.mul_int(days),
        spent: Fx::ZERO,
    };
    if i <= Fx::ZERO {
        return Ok(fleet);
    }
    // The unlocked types that can be drawn, in config order.
    let drawn: Vec<&super::config::ShipType> = cfg
        .ships
        .iter()
        .filter(|s| input.unlocked.contains(&s.id) && draw_weight(cfg, &s.id, Fx::ONE) > Fx::ZERO)
        .collect();
    // Yards: those industry reaches, for a size drawn, bought first in order.
    let mut free_at: Vec<(Size, i64)> = Vec::new(); // each yard's next free day
    let mut paid = Fx::ZERO;
    for y in &cfg.fleet.yards {
        if i < y.industry || !drawn.iter().any(|s| s.size == y.size) {
            continue;
        }
        let day = day_paid(paid + y.cost, i);
        if day > days {
            break;
        }
        paid += y.cost;
        free_at.push((y.size, day));
        fleet.yards.push(BoughtYard { size: y.size, day: u32::try_from(day).expect("<= days"), cost: y.cost });
    }
    // Only sizes with a yard are built.
    let mut open: Vec<(String, Fx)> =
        drawn.iter().filter(|s| free_at.iter().any(|y| y.0 == s.size)).map(|s| (s.id.clone(), Fx::ONE)).collect();
    let mut stream = Stream::new(input.seed, WARSHIPS);
    let mut cost = paid;
    // The last start of each size: (small, big).
    let mut prev_start = (0i64, 0i64);
    // A size closes at its first ship not done by the last day (every ship takes at least
    // a day in a yard): its types leave the draw. The build ends when none is left.
    while let Some(id) = draw(cfg, &open, &mut stream) {
        let ship = cfg.ship(&id).expect("in the config");
        let yard_days = i64::from(match ship.size {
            Size::Small => cfg.fleet.yard_days.small,
            Size::Big => cfg.fleet.yard_days.big,
        });
        let points_in = day_paid(cost + ship.cost, i);
        // The yard of its size free soonest (the first such on a tie).
        let (k, yard_free) = free_at
            .iter()
            .enumerate()
            .filter(|(_, y)| y.0 == ship.size)
            .map(|(k, y)| (k, y.1))
            .min_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)))
            .expect("a yard of its size");
        let prev = if ship.size == Size::Big { prev_start.1 } else { prev_start.0 };
        let start = points_in.max(yard_free).max(prev);
        let done = start + yard_days;
        if done > days {
            open.retain(|(t, _)| cfg.ship(t).is_some_and(|s| s.size != ship.size));
            continue;
        }
        cost += ship.cost;
        if ship.size == Size::Big {
            prev_start.1 = start;
        } else {
            prev_start.0 = start;
        }
        free_at[k].1 = done;
        fleet.ships.push(BuiltShip { ship: id, day: u32::try_from(done).expect("<= days") });
    }
    // Listed in the order they join (a big ship takes longer than the small ones after it),
    // so the fleet on any day is a prefix: a ship's place, and so its id and slot in the
    // formation, never changes as the fleet grows.
    fleet.ships.sort_by_key(|s| s.day);
    fleet.spent = cost;
    Ok(fleet)
}
