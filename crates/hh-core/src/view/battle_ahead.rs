//! The battle ahead (555; docs/ui/space.md, *The battle ahead*): Earth's fleet as it stands today,
//! by color, against each arrival wave the player has met. Display only: the strengths are the
//! rules' own estimates (`scouts::fleet_strength`, `scouts::wave_strength`), what each wave leaves
//! `arrival::strength_left`, and nothing here decides a fight.

use serde::Serialize;

use super::fleet_mix::{color_strengths, ColorStrength};
use crate::fx::Fx;
use crate::modules::arrival::{self, Looks};
use crate::modules::scouts;
use crate::rules::Rules;
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct BattleAhead {
    /// The ships at Earth now, their strength in each color and the one it combines to.
    pub ships: u32,
    pub colors: Vec<ColorStrength>,
    pub strength: Fx,
    /// Ships under construction: not counted.
    pub building: u32,
    /// Every wave of the arrival, the first first.
    pub waves: Vec<WaveAhead>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveAhead {
    pub wave: u32,
    /// `unknown` (never fought in any timeline: nothing else is given), `beaten` (in this
    /// timeline), or `ahead`.
    pub state: &'static str,
    /// Its strength at today's intel, for a wave ahead.
    pub strength: Option<Fx>,
    /// How much of that is the swarm's intel's: its rank's strength and its extra ships.
    pub intel: Option<Fx>,
    /// The fleet's strength as it would meet the wave: today's for the next one, then what the
    /// wave before left, the gap's repair in it. None where it wouldn't get this far.
    pub fleet: Option<Fx>,
    /// What it would have left after it, and how the fight looks.
    pub left: Option<Fx>,
    pub looks: Option<Looks>,
}

/// From the second timeline on (timeline 1's wave can't be won, so it is never shown as if it
/// could be); none before.
pub fn build(r: &Rules, g: &GameState) -> Option<BattleAhead> {
    let t = g.saga.timeline.as_ref().filter(|t| t.number > 1)?;
    let mix = scouts::ships_mix(&t.swarm.ships);
    let strength = scouts::fleet_strength(r, g);
    let mut fleet = Some(strength);
    let beaten = t.battle.fights.iter().filter(|f| f.won()).count();
    let waves = (1..=crate::battle::shipped().cfg.waves.list.len())
        .map(|n| {
            let wave = n as u32;
            let blank =
                WaveAhead { wave, state: "beaten", strength: None, intel: None, fleet: None, left: None, looks: None };
            if n <= beaten {
                return blank;
            }
            if !arrival::met(g, wave) {
                fleet = None;
                return WaveAhead { state: "unknown", ..blank };
            }
            let theirs = scouts::wave_strength(r, g, n);
            let ours = fleet;
            let left = ours.map(|f| arrival::strength_left(r, f, theirs));
            fleet = ours.zip(left).filter(|(_, l)| *l > Fx::ZERO).map(|(f, l)| arrival::strength_mended(r, l, f));
            WaveAhead {
                state: "ahead",
                strength: Some(theirs),
                intel: Some(theirs - scouts::wave_strength_at(r, n, 0)),
                fleet: ours,
                left,
                looks: ours.map(|f| arrival::looks(r, f, theirs)),
                ..blank
            }
        })
        .collect();
    Some(BattleAhead {
        ships: t.swarm.ships.len() as u32,
        colors: color_strengths(&mix, scouts::combat_strength(r, g)),
        strength,
        building: t.swarm.building.len() as u32,
        waves,
    })
}
