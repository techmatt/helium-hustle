//! The fleet from the two factors (209): a pure function of industry a day, combat
//! strength, days of build-up and the unlocked ship types. Humanity builds automatically.
//!
//! - **Points.** Industry `I` a day accrues `I × d` points by day `d`.
//! - **Yards.** Each config yard whose `industry` threshold `I` reaches (and whose size an
//!   unlocked type in the mix needs) is bought first, in config order, its cost from the
//!   points; the shipped config's first small yard is free. Yard `j` is ready on day
//!   `⌈Y_j / I⌉`, `Y_j` the yards' cost so far.
//! - **Ships.** The stage's mix (ships of each type per round) is dealt out by smooth
//!   weighted round robin into one interleaved build order. Ship `k`, with `C_k` the cost of
//!   ships 1..=k and `Y` all the yards' cost, can start once its points are in, on day
//!   `⌈(Y + C_k) / I⌉`, and when a yard of its size is free (each yard builds one ship at a
//!   time, `yard_days` of its size), never before the ship of its size ahead of it (a big
//!   ship waiting for its yard holds up no small one); it joins the fleet
//!   when finished. While yards keep up, ship `k` joins on day `⌈(Y + C_k)/I⌉ + t`, so a
//!   round of `n` ships costing `B` gives `N(D) ≈ n · (I · (D − t) − Y) / B` ships by day `D`.

use serde::{Deserialize, Serialize};

use super::config::{BattleConfig, Size, Stage};
use super::BattleStart;
use crate::fx::Fx;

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
pub struct BoughtYard {
    pub size: Size,
    pub day: u32,
    pub cost: Fx,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    /// The unlock stage whose mix built it (none: no stage's types are all unlocked).
    pub stage: Option<String>,
    pub combat_strength: Fx,
    /// In the order they join the fleet.
    pub ships: Vec<BuiltShip>,
    pub yards: Vec<BoughtYard>,
    /// Points accrued over the build-up, and spent on yards and ships.
    pub points: Fx,
    pub spent: Fx,
}

impl Fleet {
    /// The fleet as it stands on `day`, ready for battle.
    pub fn start_on(&self, day: u32, seed: u64) -> BattleStart {
        BattleStart {
            ships: self.ships.iter().filter(|s| s.day <= day).map(|s| s.ship.clone()).collect(),
            combat_strength: self.combat_strength,
            seed,
        }
    }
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

/// The last stage whose types are all unlocked.
pub fn stage_for<'a>(cfg: &'a BattleConfig, unlocked: &[String]) -> Option<&'a Stage> {
    cfg.fleet.stages.iter().rev().find(|s| s.types.iter().all(|t| unlocked.contains(t)))
}

/// The build order: the mix's weights dealt out by smooth weighted round robin (each round,
/// every type gains its weight, the type with the most goes and pays back the total; ties
/// to the earlier type in the config), in config order of the ship types.
struct BuildOrder<'a> {
    weights: Vec<(&'a str, i64)>,
    current: Vec<i64>,
    total: i64,
}

impl<'a> BuildOrder<'a> {
    fn new(weights: Vec<(&'a str, i64)>) -> Self {
        let total = weights.iter().map(|w| w.1).sum();
        let current = vec![0; weights.len()];
        BuildOrder { weights, current, total }
    }
}

impl<'a> Iterator for BuildOrder<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if self.total <= 0 {
            return None;
        }
        for (c, w) in self.current.iter_mut().zip(&self.weights) {
            *c += w.1;
        }
        let mut best = 0;
        for k in 1..self.weights.len() {
            if self.current[k] > self.current[best] {
                best = k;
            }
        }
        self.current[best] -= self.total;
        Some(self.weights[best].0)
    }
}

/// The stage's mix as weights, in config order of the ship types (weight > 0 only).
fn mix_weights<'a>(cfg: &'a BattleConfig, stage: &Stage) -> Vec<(&'a str, i64, Size)> {
    cfg.ships
        .iter()
        .filter_map(|s| {
            let w = stage.mix.get(&s.id).copied().unwrap_or(0);
            (w > 0).then_some((s.id.as_str(), i64::from(w), s.size))
        })
        .collect()
}

/// The first `n` ships of the unlocked stage's build order, points and yards aside: a fleet
/// of a given size in the automatic mix (for sweeps and the bars, which count ships).
pub fn first_ships(cfg: &BattleConfig, unlocked: &[String], n: usize) -> Vec<String> {
    let Some(stage) = stage_for(cfg, unlocked) else {
        return Vec::new();
    };
    let weights = mix_weights(cfg, stage).into_iter().map(|w| (w.0, w.1)).collect();
    BuildOrder::new(weights).take(n).map(String::from).collect()
}

/// The fleet input of the battle at Act 2's arrival (216): the config's `arrival`
/// placeholders, built up from its opening year to `arrival_year` at `days_per_year`.
pub fn arrival_input(cfg: &BattleConfig, arrival_year: i64, days_per_year: i64) -> Result<FleetInput, String> {
    let a = &cfg.arrival;
    let stage = cfg.fleet.stages.iter().find(|s| s.name == a.stage).ok_or("battle: no arrival stage")?;
    let days = ((arrival_year - a.opening_year).max(0) * days_per_year) as u32;
    Ok(FleetInput { industry: a.industry, combat_strength: a.combat_strength, days, unlocked: stage.types.clone() })
}

/// The battle at Act 2's arrival: the arrival fleet on its last day, with the
/// timeline's battle seed (`TimelineEnd::battle_seed`).
pub fn arrival_start(cfg: &BattleConfig, arrival_year: i64, days_per_year: i64, seed: u64) -> Result<BattleStart, String> {
    let input = arrival_input(cfg, arrival_year, days_per_year)?;
    Ok(build_fleet(cfg, &input)?.start_on(input.days, seed))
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
        stage: None,
        combat_strength: input.combat_strength,
        ships: Vec::new(),
        yards: Vec::new(),
        points: i.mul_int(days),
        spent: Fx::ZERO,
    };
    let Some(stage) = stage_for(cfg, &input.unlocked) else {
        return Ok(fleet);
    };
    fleet.stage = Some(stage.name.clone());
    if i <= Fx::ZERO {
        return Ok(fleet);
    }
    // The mix's types in config order, weight > 0.
    let in_mix = mix_weights(cfg, stage);
    // Yards: those industry reaches, for a size the mix builds, bought first in order.
    let mut free_at: Vec<(Size, i64)> = Vec::new(); // each yard's next free day
    let mut paid = Fx::ZERO;
    for y in &cfg.fleet.yards {
        if i < y.industry || !in_mix.iter().any(|m| m.2 == y.size) {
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
    let weights: Vec<(&str, i64)> = in_mix
        .iter()
        .filter(|m| free_at.iter().any(|y| y.0 == m.2))
        .map(|m| (m.0, m.1))
        .collect();
    let mut cost = paid;
    // The last start of each size: (small, big).
    let mut prev_start = (0i64, 0i64);
    // A size closes at its first ship not done by the last day (every ship takes at least
    // a day in a yard); the build ends when every size in the mix has closed.
    let sizes: Vec<Size> = in_mix.iter().filter(|m| free_at.iter().any(|y| y.0 == m.2)).map(|m| m.2).collect();
    let mut closed: Vec<Size> = Vec::new();
    for id in BuildOrder::new(weights) {
        if sizes.iter().all(|s| closed.contains(s)) {
            break;
        }
        let ship = cfg.ship(id).expect("in the config");
        if closed.contains(&ship.size) {
            continue;
        }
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
            closed.push(ship.size);
            continue;
        }
        cost += ship.cost;
        if ship.size == Size::Big {
            prev_start.1 = start;
        } else {
            prev_start.0 = start;
        }
        free_at[k].1 = done;
        fleet.ships.push(BuiltShip { ship: id.to_string(), day: u32::try_from(done).expect("<= days") });
    }
    // Listed in the order they join (a big ship takes longer than the small ones after it),
    // so the fleet on any day is a prefix: a ship's place, and so its id and slot in the
    // formation, never changes as the fleet grows.
    fleet.ships.sort_by_key(|s| s.day);
    fleet.spent = cost;
    Ok(fleet)
}
