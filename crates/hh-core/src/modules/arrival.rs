//! **arrival** (variant `waves`): the battle at the swarm's arrival (232;
//! docs/rules/arrival.md). On the arrival's day the battle config's first wave comes; each
//! wave is a tick battle of that one wave (`battle::play_out`) against Earth's warships as
//! they are (the `scouts` module's fleet, each ship's hull), the swarm made stronger by its
//! intel (hull and fire by its rank's strength, a few extra units a rank, up to a cap). A
//! wave ends when one side is wiped out (or the mothership falls). Earth's fleet wiped out:
//! Earth falls (`timeline` ends it, `fell`). A wave beaten: the calendar runs on
//! (production, and repair: every ship mends a share of its hull a day) and the next comes
//! a gap of half a full repair later. The last wave carries the mothership: beating it ends
//! the timeline `won` (`battle_won`; Matt, message 7409: a temporal reset,
//! the next timeline in Act 3). From the arrival no retirement is possible
//! (`career::retire_blocker`); a forced one brings the AI back online with no gap. Every
//! number is a placeholder.

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::battle::{self, config::WaveUnits, BattleStart, Outcome};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, WaveFight};

/// The career flag the swarm's arrival sets (kept through falls; no quest reads it since 258),
/// met whether Earth falls that day or holds.
pub const ARRIVED_FLAG: &str = "swarm_arrived";

pub static DEF: ModuleDef = ModuleDef {
    id: "arrival",
    variants: &[VariantDef {
        name: "waves",
        params: &[
            param("repair_days", K::Int, Some(("1", "100000")), "calendar days a warship takes to mend from no hull to full after an arrival wave (every ship at once)"),
            param("wave_gap_repairs", K::Fx, Some(("0", "100")), "the gap from one arrival wave to the next, in full repairs (repair_days): 0.5 is half a full repair, at least a day"),
            param("intel_extra", K::IntMap, Some(("0", "1000")), "units of each named enemy type each intel rank adds to every arrival wave"),
            param("intel_extra_cap", K::Int, Some(("0", "100000")), "the most units intel adds to one arrival wave"),
            param("ratio_for_90", K::Fx, Some(("1.01", "10")), "the strength ratio (the battle summary's, Earth's over the wave's) an arrival wave is won at about 9 times in 10; ratio 1 is a coin flip, and each wave's fortune is drawn so the odds follow"),
            param("battle_steepness", K::Fx, Some(("1", "1000")), "the steepness k of the battle's own win curve against the strength ratio (P = 1 / (1 + ratio^-k), measured: 278's read): its error against the estimate, which the fortune tops up to ratio_for_90's spread"),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub repair_days: i64,
    pub wave_gap_repairs: Fx,
    pub intel_extra: BTreeMap<String, i64>,
    pub intel_extra_cap: i64,
    pub ratio_for_90: Fx,
    pub battle_steepness: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let p = Params {
            repair_days: mc.int("repair_days"),
            wave_gap_repairs: mc.fx("wave_gap_repairs"),
            intel_extra: mc.int_map("intel_extra"),
            intel_extra_cap: mc.int("intel_extra_cap"),
            ratio_for_90: mc.fx("ratio_for_90"),
            battle_steepness: mc.fx("battle_steepness"),
        };
        if p.ratio_for_90 <= Fx::ONE {
            return Err("config: arrival: ratio_for_90 must be above 1".into());
        }
        let cfg = &battle::shipped().cfg;
        if p.intel_extra.keys().any(|k| !cfg.enemy(k).is_some_and(|e| !e.boss)) {
            return Err(
                "config: arrival: intel_extra must name enemy rows of configs/battle.json, not the mothership".into()
            );
        }
        Ok(p)
    }
}

/// The swarm has arrived in this timeline: its waves are due or fought.
pub fn arrived(g: &GameState) -> bool {
    g.saga.timeline.as_ref().is_some_and(|t| t.battle.begun)
}

/// Calendar days from one wave to the next: `wave_gap_repairs × repair_days`, rounded,
/// at least one.
pub fn gap_days(r: &Rules) -> u64 {
    let p = &r.p.arrival;
    (p.wave_gap_repairs.mul_int(p.repair_days)).round_whole().floor_int().max(1) as u64
}

/// The units intel adds to a wave at `rank`: `rank × per_rank` of each named type (in
/// name order) until `intel_extra_cap` is used up.
pub fn extra(r: &Rules, rank: u32) -> Vec<WaveUnits> {
    let p = &r.p.arrival;
    let mut left = p.intel_extra_cap.max(0);
    let mut v = Vec::new();
    for (unit, per) in &p.intel_extra {
        let n = per.saturating_mul(i64::from(rank)).min(left);
        if n > 0 {
            left -= n;
            v.push(WaveUnits { unit: unit.clone(), count: n as u32 });
        }
    }
    v
}

/// A warship's full hull: its row's, at the warships' combat strength.
pub fn full_hull(kind: &str) -> Fx {
    let rules = battle::shipped();
    battle::full_hull(rules, kind, rules.cfg.warships.combat_strength)
}

/// A warship's hull after `days` calendar days of repair: each day it mends
/// `1 / repair_days` of its full hull (the same share every day), up to full.
pub fn mended(r: &Rules, kind: &str, hull: Fx, days: u64) -> Fx {
    mend(r, full_hull(kind), hull, days)
}

/// [`mended`] for a ship whose full hull is `full` (`hh-sim battle arrival` under a trial
/// battle config).
pub fn mend(r: &Rules, full: Fx, hull: Fx, days: u64) -> Fx {
    let day = full.mul_ratio(1, r.p.arrival.repair_days);
    hull.saturating_add(day.mul_int(i64::try_from(days).unwrap_or(i64::MAX))).min(full)
}

/// The tick battle's seed for wave `wave` of timeline `timeline` in the game seeded `seed`.
pub fn wave_seed(seed: u64, timeline: u32, wave: u32) -> u64 {
    u64::from(crate::hash::fnv1a64(format!("{seed}:battle:{timeline}:{wave}").as_bytes()) as u32)
}

/// The fortune of the wave seeded `seed` (278, arrival.md *Odds*): a draw from its own
/// stream, `crate::math::fortune` at `ratio_for_90` and `battle_steepness`, so with the
/// battle's own error a wave is won with about the odds [`win_odds`] gives its ratio.
pub fn fortune(r: &Rules, seed: u64) -> Fx {
    let lo = Fx::ONE.mul_ratio(1, 1000);
    let u = crate::rng::Stream::new(seed, "arrival_fortune").fx_in(lo, Fx::ONE - lo);
    crate::math::fortune(u, r.p.arrival.ratio_for_90, r.p.arrival.battle_steepness)
}

/// The odds of winning a wave at strength ratio `ratio` (the battle summary's, 278).
pub fn win_odds(r: &Rules, ratio: Fx) -> Fx {
    crate::math::win_odds(ratio, r.p.arrival.ratio_for_90)
}

/// The swarm arrives today (`timeline::arrive`, when no draft victory or repel takes the
/// day): its first wave is due at once, and the career learns it came.
pub fn begin(g: &mut GameState) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    t.battle.begun = true;
    t.battle.next = Some(t.day);
    g.career.flags.insert(ARRIVED_FLAG.to_string());
    g.note("battle", "arrived");
}

/// How the timeline stands after an arrival day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    /// It goes on (no wave today, or one beaten with more to come).
    Holds,
    /// Earth's fleet was wiped out: Earth falls.
    Fell,
    /// The last wave was beaten: the mothership destroyed.
    Won,
}

/// Each calendar day from the arrival (`timeline::tick`, after the scouts' day): every
/// hurt warship mends `1 / repair_days` of its full hull, then the wave due today is
/// fought.
pub fn day(r: &Rules, g: &mut GameState) -> Day {
    let Some(t) = g.saga.timeline.as_mut() else { return Day::Holds };
    if !t.battle.begun {
        return Day::Holds;
    }
    for w in &mut t.swarm.ships {
        w.hull = mended(r, &w.kind, w.hull, 1);
    }
    if t.battle.next != Some(t.day) {
        return Day::Holds;
    }
    let wave = t.battle.fights.len() as u32 + 1;
    fight(r, g, wave)
}

/// Wave `wave` is fought today: a tick battle of that wave against the fleet as it is.
/// The survivors keep their hull; the dead leave the fleet. A wave not over by the battle's
/// `max_ticks` (`unfinished`) counts as lost: Earth falls.
fn fight(r: &Rules, g: &mut GameState, wave: u32) -> Day {
    let rules = battle::shipped();
    let seed = wave_seed(g.seed, g.saga.timeline.as_ref().map_or(0, |t| t.number), wave);
    // Earth ship tech (250) multiplies hull and fire for the battle; hulls are kept before
    // it, so they go in times it and come back divided by it.
    let tech = super::scouts::ship_tech(r, g);
    let combat_strength = super::scouts::combat_strength(r, g);
    let levers = super::scouts::levers(r, g);
    let t = g.saga.timeline.as_mut().expect("arrived");
    let rank = super::scouts::rank(r, t.swarm.intel);
    let start = BattleStart {
        ships: t.swarm.ships.iter().map(|w| w.kind.clone()).collect(),
        hull: t.swarm.ships.iter().map(|w| w.hull * tech).collect(),
        combat_strength,
        swarm_strength: super::scouts::strength(r, rank),
        seed,
        wave,
        extra: extra(r, rank),
        fortune: fortune(r, seed),
    };
    let b = battle::play_out(rules, &start).expect("the game's warships are battle rows");
    let won = b.outcome == Some(Outcome::Won);
    let survivors = b.survivors();
    let ships = std::mem::take(&mut t.swarm.ships);
    t.swarm.ships = survivors
        .iter()
        .map(|&(i, hp)| {
            let mut w = ships[i].clone();
            w.hull = (hp / tech).min(full_hull(&w.kind));
            w
        })
        .collect();
    let res = b.result();
    t.battle.fights.push(WaveFight {
        wave,
        day: t.day,
        start,
        outcome: res.outcome.clone(),
        ships_left: survivors.len() as u32,
        ticks: res.ticks,
        fingerprint: res.fingerprint,
        levers,
    });
    let last = wave as usize >= rules.cfg.waves.list.len();
    t.battle.next = (won && !last).then(|| t.day + gap_days(r));
    t.battle.won = won && last;
    g.note("battle", &format!("{}_{wave}", if won { "won" } else { "lost" }));
    match (won, last) {
        (false, _) => Day::Fell,
        (true, true) => Day::Won,
        (true, false) => Day::Holds,
    }
}
