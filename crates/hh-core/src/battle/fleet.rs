//! Earth's production draw (236) and the battle mock's fleet from the two factors (209).
//!
//! - **The draw.** Each new ship is drawn from the types open, type `t` with weight
//!   `warships.draw.weight[t] × m_t / cost[t]`: cheap ships come more often than dear ones,
//!   and `m_t` (the game's `1 + track_boost × the points of the Earth Tech track that opens
//!   t`; 1 for a start type and in the mock) favors an advancing track's own ships, so each
//!   unlock means fewer of the start's ships. Draws come from the `warships` stream of the
//!   game's seed. The player never chooses.
//!
//! - **The yards** (250, `yard_day`): every ship takes `warships.build_days` to build,
//!   drawing its cost over that time a day from the points made. No yard count: a keel is
//!   laid whenever the points not yet drawn cover the next ship's day's draw, so more
//!   production builds more ships at once. The game's production (`modules::scouts`) and
//!   the mock's fleet run this one rule.
//!
//! The mock's fleet (`build_fleet`), a pure function of industry a day, combat strength,
//! days of build-up, the unlocked ship types and a seed: industry `I` a day goes to the
//! yards each day from day 1, and each ship joins the fleet the day it is finished.

use serde::{Deserialize, Serialize};

use super::config::BattleConfig;
use crate::fx::Fx;
use crate::rng::Stream;
use crate::state::Keel;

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

/// A ship's draw a day while it builds: its cost over `warships.build_days` (0 for an
/// unknown type, so it is never laid down and a keel of one draws nothing).
pub fn keel_rate(cfg: &BattleConfig, kind: &str) -> Fx {
    cfg.ship(kind).map_or(Fx::ZERO, |s| s.cost.mul_ratio(1, i64::from(cfg.warships.build_days)))
}

fn cost_of(cfg: &BattleConfig, kind: &str) -> Fx {
    cfg.ship(kind).map_or(Fx::MAX, |s| s.cost)
}

/// One day of the yards (250), after the day's points went into `bank`: each ship under
/// construction, oldest first, draws its day's share (`keel_rate`, never past its cost, never
/// more than the bank holds); then, while the bank covers the next ship's day's draw, a keel
/// is laid for it (`next`, drawn by `draw_next` when none waits) and draws that share at once;
/// then the ships paid in full leave `building`, returned in keel order. So production is
/// never left idle past a day's draw, and at most the newest keel is short of its share.
pub fn yard_day(
    cfg: &BattleConfig,
    bank: &mut Fx,
    building: &mut Vec<Keel>,
    next: &mut Option<String>,
    day: u64,
    mut draw_next: impl FnMut() -> Option<String>,
) -> Vec<String> {
    for k in building.iter_mut() {
        let take = keel_rate(cfg, &k.kind).min(cost_of(cfg, &k.kind) - k.done).min(*bank).max(Fx::ZERO);
        k.done += take;
        *bank -= take;
    }
    loop {
        if next.is_none() {
            *next = draw_next();
        }
        let Some(id) = next.as_ref() else { break };
        let rate = keel_rate(cfg, id);
        if rate <= Fx::ZERO || *bank < rate {
            break;
        }
        let take = rate.min(cost_of(cfg, id));
        *bank -= take;
        building.push(Keel { kind: next.take().expect("checked"), laid: day, done: take });
    }
    let mut done = Vec::new();
    building.retain(|k| {
        let finished = k.done >= cost_of(cfg, &k.kind);
        if finished {
            done.push(k.kind.clone());
        }
        !finished
    });
    done
}

/// Each keel's draw on the next day and its days to finish, from `bank` unspent points and
/// `per_day` points a day: `yard_day`'s funding played forward with no new keel laid, so a
/// keel finishing passes its draw on to the younger ones. `None` for a keel not finished
/// within ten build times (production can't reach it now).
pub fn keel_etas(cfg: &BattleConfig, building: &[Keel], bank: Fx, per_day: Fx) -> Vec<(Fx, Option<u64>)> {
    let per_day = per_day.max(Fx::ZERO);
    let mut bank = bank.max(Fx::ZERO);
    let mut done: Vec<Fx> = building.iter().map(|k| k.done).collect();
    let mut out: Vec<(Fx, Option<u64>)> = vec![(Fx::ZERO, None); building.len()];
    let limit = 10 * u64::from(cfg.warships.build_days);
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
    let open = flat(&input.unlocked);
    let mut stream = Stream::new(input.seed, WARSHIPS);
    let (mut bank, mut next) = (Fx::ZERO, None);
    // Ships are listed in the order they finish (a short-funded keel can finish after a
    // younger one), so the fleet on any day is a prefix of the next day's.
    for day in 1..=input.days {
        bank += i;
        for ship in yard_day(cfg, &mut bank, &mut fleet.building, &mut next, u64::from(day), || draw(cfg, &open, &mut stream)) {
            fleet.ships.push(BuiltShip { ship, day });
        }
    }
    fleet.spent = fleet.points - bank;
    Ok(fleet)
}
