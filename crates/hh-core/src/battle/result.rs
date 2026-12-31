//! A battle's outputs (split from `mod.rs`): the result a sim player reads, a whole
//! battle played out without the view, and the per-tick frame the view draws.

use serde::{Deserialize, Serialize};

use super::{len_u32, new_battle, step, Battle, BattleStart, Outcome, Rules};
use crate::fx::Fx;
use crate::hash::{fnv1a64, hex};

/// A battle's result: what a sim player reads, and what the web view and `hh-sim battle`
/// must agree on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleResult {
    /// `won`, `lost` or `unfinished` (past `max_ticks`).
    pub outcome: String,
    /// The wave reached, and how much of it was destroyed.
    pub wave: u32,
    pub wave_size: u32,
    pub wave_killed: u32,
    pub ticks: u64,
    pub ships_start: u32,
    pub ships_left: u32,
    /// The battle's final state, hashed: two runs agree only if every tick did.
    pub fingerprint: String,
}

/// A whole battle without the view, to its end or `max_ticks`: its last state.
pub fn play_out(rules: &Rules, start: &BattleStart) -> Result<Battle, String> {
    let mut b = new_battle(rules, start)?;
    while b.outcome.is_none() && b.tick < rules.cfg.max_ticks {
        step(rules, &mut b);
    }
    Ok(b)
}

/// A whole battle without the view, to its end or `max_ticks`.
pub fn play(rules: &Rules, start: &BattleStart) -> Result<BattleResult, String> {
    play_out(rules, start).map(|b| b.result())
}

/// A unit as the view draws it: `[id, def, x, y, hp, max_hp, wave, awake]`.
pub type UnitRow = (u32, u32, Fx, Fx, Fx, Fx, u32, bool);

/// A tick as the view draws it: compact rows, quantities as `Fx` strings.
#[derive(Debug, Clone, Serialize)]
pub struct Frame<'a> {
    pub tick: u64,
    pub wave: u32,
    pub waves: u32,
    pub wave_arrived_at: u64,
    pub wave_size: u32,
    pub wave_killed: u32,
    pub next_wave_at: Option<u64>,
    pub cleared: bool,
    pub outcome: Option<Outcome>,
    pub ended_at: Option<u64>,
    pub units: Vec<UnitRow>,
    /// `[from, to, ability]`.
    pub shots: Vec<(u32, u32, u32)>,
    /// `[id, def, x, y]`.
    pub deaths: Vec<(u32, u32, Fx, Fx)>,
    pub dealt_human: Fx,
    pub dealt_enemy: Fx,
    pub repaired: Fx,
    pub ships_start: u32,
    pub lost: &'a [u32],
}

impl Battle {
    pub fn result(&self) -> BattleResult {
        BattleResult {
            outcome: match self.outcome {
                Some(Outcome::Won) => "won",
                Some(Outcome::Lost) => "lost",
                None => "unfinished",
            }
            .into(),
            wave: self.wave,
            wave_size: self.wave_size,
            wave_killed: self.wave_killed,
            ticks: self.tick,
            ships_start: self.humans_start,
            ships_left: len_u32(self.units.iter().filter(|u| u.human).count()),
            fingerprint: hex(fnv1a64(serde_json::to_string(self).expect("serializable").as_bytes())),
        }
    }

    /// Each of humanity's ships left, by its place in `start.ships`, with its hull.
    pub fn survivors(&self) -> Vec<(usize, Fx)> {
        // Ships take ids 1..=n in the start's order, before any enemy.
        self.units.iter().filter(|u| u.human).map(|u| (u.id as usize - 1, u.hp)).collect()
    }

    /// How many times a one-wave battle's wave came again (`BattleStart::endless`): the swarm's
    /// units so far, destroyed or on the field, in whole waves, less the first.
    pub fn came_again(&self, rules: &Rules) -> u32 {
        let destroyed: u32 = self.lost.iter().zip(&rules.defs).filter(|(_, d)| !d.human).map(|(n, _)| n).sum();
        let here = len_u32(self.units.iter().filter(|u| !u.human).count());
        (destroyed + here).checked_div(self.wave_size).unwrap_or(0).saturating_sub(1)
    }

    pub fn frame(&self, rules: &Rules) -> Frame<'_> {
        Frame {
            tick: self.tick,
            wave: self.wave,
            waves: len_u32(rules.cfg.waves.list.len()),
            wave_arrived_at: self.wave_arrived_at,
            wave_size: self.wave_size,
            wave_killed: self.wave_killed,
            next_wave_at: self.next_wave_at,
            cleared: self.cleared,
            outcome: self.outcome,
            ended_at: self.ended_at,
            units: self
                .units
                .iter()
                .map(|u| (u.id, u.def, u.x, u.y, u.hp, u.max_hp, u.wave, u.human || self.tick >= u.wake))
                .collect(),
            shots: self.shots.iter().map(|s| (s.from, s.to, s.ability)).collect(),
            deaths: self.deaths.iter().map(|d| (d.id, d.def, d.x, d.y)).collect(),
            dealt_human: self.dealt_human,
            dealt_enemy: self.dealt_enemy,
            repaired: self.repaired,
            ships_start: self.humans_start,
            lost: &self.lost,
        }
    }
}
