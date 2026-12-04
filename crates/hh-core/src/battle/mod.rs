//! The Act 2 space battle (209): a pure, seeded function of the starting fleet. The game's
//! rules play it (232): each of the arrival's waves is one battle of one wave (the
//! `arrival` module), whose start the timeline records and the view replays; the
//! cheats-only mock (through hh-wasm) and `hh-sim battle` play every wave in turn. The
//! game's rules also read its config's rows ([`shipped`]): the scouts, Earth's warships and
//! the sites of the calendar's scout fight (225, the `scouts` module, at a day's coarse
//! step: [`coarse_hit`]). Spec: docs/ui/battle.md.
//!
//! The field is a plane with Earth at the origin. Humanity's ships start splayed in rings
//! round Earth (`formation`); enemies arrive in waves at the field's edge. Each tick every
//! unit's ready abilities fire on what is in their reach (damage is instant; a missile is
//! only drawn), the dead are removed, then everyone moves: humanity's ships close together,
//! at the pace of the fleet's slowest, until an enemy is in reach (never past the leash) and
//! go home when none is left; the enemy closes on the nearest of humanity's ships, a big one
//! reckoned `screen` times nearer (235: big ships screen the small). One loss: humanity's
//! ships all gone. A win: the mothership destroyed, or (a one-wave battle) its wave wiped out.

pub mod config;
pub mod fleet;

use serde::{Deserialize, Serialize};

pub use config::{Ability, AbilityKind, BattleConfig, Size};

use crate::fx::{Fx, Sq};
use crate::hash::{fnv1a64, hex};
use crate::math;
use crate::rng::Stream;

/// A unit type at run time: humanity's ship types first, in config order, then the enemy's.
#[derive(Debug, Clone)]
pub struct Def {
    pub id: String,
    pub human: bool,
    pub boss: bool,
    pub size: Size,
    pub hull: Fx,
    /// Distance a tick.
    pub step: Fx,
    pub abilities: Vec<Ability>,
    /// Each ability's damage (or repair) per target per shot, before combat strength.
    pub per_target: Vec<Fx>,
    /// The longest reach of its attacks: humanity's ships stop closing inside it.
    pub engage: Fx,
    /// The enemy stops closing inside this: its shortest attack reach times `close_in`.
    pub close: Fx,
    /// Its damage multiplier on each def (238, `counters`; 1 on humanity's own and for
    /// the enemy's fire).
    pub vs: Vec<Fx>,
    /// The damage pairs it takes (238): `(from def, reach, factor)`.
    pub boosts: Vec<(usize, Fx, Fx)>,
    /// The repair pairs it gives (238): `(pair, factor)`, the pair's `to` and reach in `cfg`.
    pub mends: Vec<(usize, Fx)>,
}

/// A config made ready to play: its unit types indexed.
#[derive(Debug, Clone)]
pub struct Rules {
    pub cfg: BattleConfig,
    pub defs: Vec<Def>,
}

impl Rules {
    pub fn new(cfg: BattleConfig) -> Rules {
        let tps = i64::from(cfg.ticks_per_second);
        let def = |id: &str, human, boss, size, hull: Fx, speed: Fx, abilities: &[Ability]| {
            let attacks = || abilities.iter().filter(|a| a.kind != AbilityKind::Repair);
            Def {
                id: id.to_string(),
                human,
                boss,
                size,
                hull,
                step: speed.mul_ratio(1, tps),
                per_target: abilities
                    .iter()
                    .map(|a| a.strength.mul_ratio(i64::from(a.period), tps * i64::from(a.targets)))
                    .collect(),
                engage: attacks().map(|a| a.reach).max().unwrap_or(Fx::ZERO),
                close: attacks().map(|a| a.reach).min().unwrap_or(Fx::ZERO) * cfg.field.close_in,
                abilities: abilities.to_vec(),
                vs: Vec::new(),
                boosts: Vec::new(),
                mends: Vec::new(),
            }
        };
        let mut defs: Vec<Def> = cfg
            .ships
            .iter()
            .map(|s| def(&s.id, true, false, s.size, s.hull, s.speed, &s.abilities))
            .collect();
        // The enemy's sizes are for drawing only: the boss is big.
        defs.extend(cfg.enemies.iter().map(|e| {
            let size = if e.boss { Size::Big } else { Size::Small };
            def(&e.id, false, e.boss, size, e.hull, e.speed, &e.abilities)
        }));
        // 238: counters and signature pairs, indexed by def.
        let ids: Vec<String> = defs.iter().map(|d| d.id.clone()).collect();
        let index = |id: &str| ids.iter().position(|i| i == id);
        for d in defs.iter_mut() {
            d.vs = ids
                .iter()
                .enumerate()
                .map(|(j, e)| if d.human && j >= cfg.ships.len() { cfg.counters.factor(&d.id, e) } else { Fx::ONE })
                .collect();
            if !d.human {
                continue;
            }
            for (k, p) in cfg.pairs.list.iter().enumerate() {
                match p.effect {
                    config::PairEffect::Damage if p.takes(&d.id, d.size) => {
                        if let Some(f) = index(&p.from) {
                            d.boosts.push((f, p.reach, p.factor));
                        }
                    }
                    config::PairEffect::Repair if p.from == d.id => d.mends.push((k, p.factor)),
                    _ => {}
                }
            }
        }
        Rules { cfg, defs }
    }

    pub fn from_json(json: &str) -> Result<Rules, String> {
        BattleConfig::from_json(json).map(Rules::new)
    }

    pub fn def_index(&self, id: &str) -> Option<usize> {
        self.defs.iter().position(|d| d.id == id)
    }
}

/// The battle config the game plays (225): `configs/battle.json`, built in. The game's
/// rules read its rows (the scouts, Earth's warships, the sites) through this, so a unit
/// type has one home whether it fights on the calendar or in the battle. The mock and
/// `hh-sim battle` may still load another file for their own experiments.
pub fn shipped() -> &'static Rules {
    static R: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    R.get_or_init(|| Rules::from_json(SHIPPED_JSON).expect("configs/battle.json loads"))
}

/// `configs/battle.json`'s bytes, built in: the game plays them, so the content hash covers
/// them (`content_hash`).
pub const SHIPPED_JSON: &str = include_str!("../../../../configs/battle.json");

/// What humanity has when the battle starts: everything that decides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleStart {
    /// Ship type ids, in the order they joined (the formation fills in this order).
    pub ships: Vec<String>,
    /// Each ship's hull as the battle starts (232: a ship the last wave hurt and the
    /// calendar hasn't fully mended), at most its full hull; empty: every ship whole.
    #[serde(default)]
    pub hull: Vec<Fx>,
    /// Multiplies humanity's hull and every ability's strength (offense and defense).
    pub combat_strength: Fx,
    /// Multiplies the enemy's hull and every ability's strength: the swarm's intel
    /// against human ships (225, the `scouts` module; 1 in the mock unless set).
    pub swarm_strength: Fx,
    pub seed: u64,
    /// The one wave this battle plays (232: each arrival wave is its own battle, the
    /// `arrival` module), 1-based; 0 (the mock, the sweeps): every wave in turn.
    #[serde(default)]
    pub wave: u32,
    /// Units the swarm's intel adds to each wave it plays (232).
    #[serde(default)]
    pub extra: Vec<config::WaveUnits>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: u32,
    /// Index into `Rules::defs`.
    pub def: u32,
    pub human: bool,
    pub x: Fx,
    pub y: Fx,
    pub hp: Fx,
    pub max_hp: Fx,
    /// The wave an enemy came with (0 for humanity's ships).
    pub wave: u32,
    /// A ship's place in the formation; an enemy's own aim point, as a share of its `close`
    /// distance, off the target it closes on.
    pub home_x: Fx,
    pub home_y: Fx,
    /// The tick an enemy starts moving and firing (staggered as its wave arrives).
    pub wake: u64,
    /// The tick each ability is next ready.
    pub ready: Vec<u64>,
}

/// One ability's hit this tick on one target (the view draws it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub from: u32,
    pub to: u32,
    pub ability: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Death {
    pub id: u32,
    pub def: u32,
    pub x: Fx,
    pub y: Fx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    pub start: BattleStart,
    pub tick: u64,
    pub units: Vec<Unit>,
    /// The wave on the field (0 before the first).
    pub wave: u32,
    pub wave_arrived_at: u64,
    pub wave_size: u32,
    pub wave_killed: u32,
    /// The tick the next wave arrives; none once the last has come.
    pub next_wave_at: Option<u64>,
    /// The current wave is cleared.
    pub cleared: bool,
    pub outcome: Option<Outcome>,
    pub ended_at: Option<u64>,
    /// This tick's hits and deaths.
    pub shots: Vec<Shot>,
    pub deaths: Vec<Death>,
    /// Hull each side removed this tick (no overkill), and hull repaired (no overheal).
    pub dealt_human: Fx,
    pub dealt_enemy: Fx,
    pub repaired: Fx,
    pub humans_start: u32,
    /// Units destroyed, per def.
    pub lost: Vec<u32>,
    pub next_id: u32,
    rng: Stream,
}

/// The formation: each ship's place round Earth, big ships on the inner rings and small
/// ones outside, a ring's k-th ship at `k × slot_turn` of a turn round it, so a growing
/// fleet fills in without moving a ship already there.
pub fn formation(rules: &Rules, defs: &[usize]) -> Vec<(Fx, Fx)> {
    let f = &rules.cfg.field;
    let mut filled: Vec<(Size, u32, u32)> = Vec::new(); // (size, ring, ships on it)
    defs.iter()
        .map(|&d| {
            let size = rules.defs[d].size;
            let first = if size == Size::Big { f.big_ring } else { f.small_ring };
            let mut ring = 0u32;
            loop {
                let radius = first + f.ring_gap.mul_int(i64::from(ring));
                let cap = math::fit_round(radius, f.spacing);
                let slot = match filled.iter_mut().find(|(s, r, _)| *s == size && *r == ring) {
                    Some(e) => e,
                    None => {
                        filled.push((size, ring, 0));
                        filled.last_mut().expect("just pushed")
                    }
                };
                if slot.2 < cap {
                    let k = slot.2;
                    slot.2 += 1;
                    // Each ring starts a little further round, so rings don't line up.
                    let turn = f.slot_turn.mul_int(i64::from(k)) + (f.slot_turn * f.slot_turn).mul_int(i64::from(ring));
                    let turn = turn - Fx::from_int(turn.floor_int());
                    return math::on_circle(radius, turn);
                }
                ring += 1;
            }
        })
        .collect()
}

/// A new battle: the fleet in formation, the first wave on its way.
pub fn new_battle(rules: &Rules, start: &BattleStart) -> Result<Battle, String> {
    let defs: Vec<usize> = start
        .ships
        .iter()
        .map(|id| match rules.def_index(id) {
            Some(d) if rules.defs[d].human => Ok(d),
            _ => Err(format!("battle: unknown ship type {id:?}")),
        })
        .collect::<Result<_, _>>()?;
    let waves = len_u32(rules.cfg.waves.list.len());
    if start.wave > waves {
        return Err(format!("battle: no wave {} (the config has {waves})", start.wave));
    }
    if !start.hull.is_empty() && start.hull.len() != defs.len() {
        return Err("battle: hull needs one value a ship, or none".into());
    }
    if start.extra.iter().any(|u| rules.def_index(&u.unit).is_none_or(|d| rules.defs[d].human)) {
        return Err("battle: extra names an unknown enemy".into());
    }
    let mut b = Battle {
        start: start.clone(),
        tick: 0,
        units: Vec::new(),
        // A one-wave battle's next wave is that one.
        wave: start.wave.saturating_sub(1),
        wave_arrived_at: 0,
        wave_size: 0,
        wave_killed: 0,
        next_wave_at: Some(rules.cfg.waves.lead_ticks),
        cleared: true,
        outcome: None,
        ended_at: None,
        shots: Vec::new(),
        deaths: Vec::new(),
        dealt_human: Fx::ZERO,
        dealt_enemy: Fx::ZERO,
        repaired: Fx::ZERO,
        humans_start: u32::try_from(defs.len()).map_err(|_| "battle: too many ships")?,
        lost: vec![0; rules.defs.len()],
        next_id: 1,
        rng: Stream::new(start.seed, "battle_waves"),
    };
    for (k, (&d, (x, y))) in defs.iter().zip(formation(rules, &defs)).enumerate() {
        let full = rules.defs[d].hull * start.combat_strength;
        add_unit(rules, &mut b, d, (x, y), full, 0, (x, y), 0);
        // A hurt ship starts with what it has left (never above full, never at 0).
        if let Some(&h) = start.hull.get(k) {
            b.units[k].hp = h.min(full).max(Fx::EPSILON);
        }
    }
    Ok(b)
}

/// The battle's fire at a coarse step (232, the calendar's scout fight): what a ship of type
/// `ship` deals over `seconds` to a lone target in reach, at `combat_strength`. With one
/// target, each attack's shot gives it `per_target` every `period` ticks, so over the step
/// it deals `strength × seconds / targets` (its strength is spread over `targets`, and only
/// one is there); repair deals nothing. The target is enemy type `target`: the ship's
/// counter on it applies (238), and each damage pair it takes whose `from` type is in
/// `beside` (the types at its site, this ship's among them; positions aside) multiplies it. The swarm's strength is
/// the caller's (it makes the target that much tougher).
pub fn coarse_hit(rules: &Rules, ship: &str, target: &str, beside: &[&str], combat_strength: Fx, seconds: Fx) -> Fx {
    let Some(d) = rules.def_index(ship).map(|d| &rules.defs[d]) else { return Fx::ZERO };
    let per_second = d
        .abilities
        .iter()
        .filter(|a| a.kind != AbilityKind::Repair)
        .fold(Fx::ZERO, |sum, a| sum + a.strength.mul_ratio(1, i64::from(a.targets.max(1))));
    let vs = rules.def_index(target).map_or(Fx::ONE, |t| d.vs[t]);
    let pairs = d
        .boosts
        .iter()
        // `beside` holds this ship too: a pair from its own type needs another one there.
        .filter(|(from, _, _)| {
            let id = rules.defs[*from].id.as_str();
            beside.iter().filter(|b| **b == id).count() > usize::from(id == ship)
        })
        .fold(Fx::ONE, |f, (_, _, factor)| f * *factor);
    per_second * combat_strength * seconds * vs * pairs
}

/// A ship's full hull in a battle at `combat_strength`: its row's hull times it.
pub fn full_hull(rules: &Rules, ship: &str, combat_strength: Fx) -> Fx {
    rules.def_index(ship).map_or(Fx::ZERO, |d| rules.defs[d].hull * combat_strength)
}

#[allow(clippy::too_many_arguments)]
fn add_unit(rules: &Rules, b: &mut Battle, def: usize, at: (Fx, Fx), hull: Fx, wave: u32, home: (Fx, Fx), wake: u64) {
    let d = &rules.defs[def];
    b.units.push(Unit {
        id: b.next_id,
        def: u32::try_from(def).expect("few defs"),
        human: d.human,
        x: at.0,
        y: at.1,
        hp: hull,
        max_hp: hull,
        wave,
        home_x: home.0,
        home_y: home.1,
        wake,
        ready: vec![wake; d.abilities.len()],
    });
    b.next_id += 1;
}

/// A uniform point in the disc of radius `r` (by rejection).
fn in_disc(rng: &mut Stream, r: Fx) -> (Fx, Fx) {
    loop {
        let x = rng.fx_in(-r, r);
        let y = rng.fx_in(-r, r);
        if x.sq() + y.sq() <= r.sq() {
            return (x, y);
        }
    }
}

fn spawn_wave(rules: &Rules, b: &mut Battle) {
    let cfg = &rules.cfg;
    b.wave += 1;
    let w = &cfg.waves.list[b.wave as usize - 1];
    // The pattern (232): the entries evenly round the edge from a seeded turn, each nudged
    // by up to a quarter of the spacing, so one point, a few vectors and a spread ring
    // read apart.
    let spacing = Fx::ONE.mul_ratio(1, i64::from(w.entries));
    let nudge = spacing.mul_ratio(1, 4);
    let first = b.rng.fx_in(Fx::ZERO, Fx::ONE);
    let entries: Vec<(Fx, Fx)> = (0..w.entries)
        .map(|e| {
            let turn = first + spacing.mul_int(i64::from(e)) + b.rng.fx_in(-nudge, nudge);
            let turn = turn - Fx::from_int(turn.floor_int());
            math::on_circle(cfg.field.entry_radius, turn)
        })
        .collect();
    let units: Vec<config::WaveUnits> = w.units.iter().chain(&b.start.extra).cloned().collect();
    let total: u32 = units.iter().map(|u| u.count).sum();
    let mut k = 0u32;
    for wu in &units {
        let def = rules.def_index(&wu.unit).expect("checked at load");
        for _ in 0..wu.count {
            let e = k % w.entries;
            k += 1;
            let here = total / w.entries + u32::from(e < total % w.entries);
            let (cx, cy) = entries[e as usize];
            let (dx, dy) = if rules.defs[def].boss {
                (Fx::ZERO, Fx::ZERO)
            } else {
                in_disc(&mut b.rng, cfg.field.swarm_spacing * Fx::from_int(i64::from(here)).root())
            };
            let aim = in_disc(&mut b.rng, Fx::ONE);
            let wake = b.tick + u64::from(b.rng.below(cfg.waves.stagger_ticks + 1));
            let hull = rules.defs[def].hull * b.start.swarm_strength;
            add_unit(rules, b, def, (cx + dx, cy + dy), hull, b.wave, aim, wake);
        }
    }
    b.wave_arrived_at = b.tick;
    b.wave_size = total;
    b.wave_killed = 0;
    b.cleared = false;
    let more = b.start.wave == 0 && b.wave < len_u32(cfg.waves.list.len());
    b.next_wave_at = more.then(|| b.tick + cfg.waves.max_wave_ticks);
}

fn len_u32(n: usize) -> u32 {
    u32::try_from(n).expect("a short list")
}

fn dist2(a: &Unit, b: &Unit) -> Sq {
    (a.x - b.x).sq() + (a.y - b.y).sq()
}

/// How far unit `me` reckons unit `v`, as an ordering key (235: big ships screen the small):
/// an enemy sees a big ship of humanity's `screen` times nearer than it is; otherwise the
/// distance. Exact, with no rounding: every other target's distance² is scaled up by
/// `screen²` instead of a big ship's scaled down, so targets of one size keep their order.
/// Only for choosing among targets; reach is always the true distance.
fn seen2(rules: &Rules, me: &Unit, v: &Unit) -> i128 {
    let screened = !me.human && v.human && rules.defs[v.def as usize].size == Size::Big;
    dist2(me, v).scaled(if screened { Fx::ONE } else { rules.cfg.field.screen })
}

/// The targets ability `ab` of unit `i` hits this tick, best first (none: it holds its shot).
fn pick(rules: &Rules, units: &[Unit], i: usize, ab: &Ability, dmg: &[Fx], heal: &[Fx]) -> Vec<usize> {
    let me = &units[i];
    let reach2 = ab.reach.sq();
    let repair = ab.kind == AbilityKind::Repair;
    // (index, distance² as `me` reckons it, hull left after this tick's fire so far, missing hull)
    let mut c: Vec<(usize, i128, Fx, Fx)> = Vec::new();
    for (j, v) in units.iter().enumerate() {
        if j == i || (v.human == me.human) != repair {
            continue;
        }
        let d2 = dist2(me, v);
        if d2 > reach2 {
            continue;
        }
        let left = v.hp - dmg[j];
        let missing = v.max_hp - left - heal[j];
        // Never fire on the doomed (overkill) or mend the whole.
        if left <= Fx::ZERO || (repair && missing <= Fx::ZERO) {
            continue;
        }
        c.push((j, seen2(rules, me, v), left, missing));
    }
    let id = |j: usize| units[j].id;
    // 238: a ship's attack takes the enemy types it counters most first, then its kind's
    // own order.
    let vs = &rules.defs[me.def as usize].vs;
    let first = |a: &(usize, i128, Fx, Fx), b: &(usize, i128, Fx, Fx)| {
        if repair || !me.human { std::cmp::Ordering::Equal } else { vs[units[b.0].def as usize].cmp(&vs[units[a.0].def as usize]) }
    };
    match ab.kind {
        AbilityKind::Burst | AbilityKind::Beam => c.sort_by(|a, b| first(a, b).then(a.1.cmp(&b.1)).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Rail => c.sort_by(|a, b| first(a, b).then(b.2.cmp(&a.2)).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Missiles => c.sort_by(|a, b| first(a, b).then(a.2.cmp(&b.2)).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Repair => c.sort_by(|a, b| b.3.cmp(&a.3).then(id(a.0).cmp(&id(b.0)))),
    }
    c.truncate(ab.targets as usize);
    c.into_iter().map(|t| t.0).collect()
}

/// The damage pairs' multiplier on ship `i`'s fire this tick (238): each pair it takes
/// whose `from` type has a ship (not `i`) within the pair's reach multiplies it once.
fn pair_boost(rules: &Rules, units: &[Unit], i: usize) -> Fx {
    let me = &units[i];
    rules.defs[me.def as usize].boosts.iter().fold(Fx::ONE, |f, &(from, reach, factor)| {
        let r2 = reach.sq();
        let near = units.iter().enumerate().any(|(j, v)| j != i && v.human && v.def as usize == from && dist2(me, v) <= r2);
        if near { f * factor } else { f }
    })
}

/// The repair pairs' multiplier on ship `i` mending ship `j` (238): each of `i`'s repair
/// pairs that takes `j`'s type, `j` within its reach.
fn mend_factor(rules: &Rules, units: &[Unit], i: usize, j: usize) -> Fx {
    let d = &rules.defs[units[i].def as usize];
    let t = &rules.defs[units[j].def as usize];
    d.mends.iter().fold(Fx::ONE, |f, &(k, factor)| {
        let p = &rules.cfg.pairs.list[k];
        if p.takes(&t.id, t.size) && dist2(&units[i], &units[j]) <= p.reach.sq() { f * factor } else { f }
    })
}

/// Every ready ability fires; returns each unit's damage and repair this tick.
fn fire(rules: &Rules, b: &mut Battle) -> (Vec<Fx>, Vec<Fx>) {
    let n = b.units.len();
    let mut dmg = vec![Fx::ZERO; n];
    let mut heal = vec![Fx::ZERO; n];
    for i in 0..n {
        if b.tick < b.units[i].wake {
            continue;
        }
        let def = &rules.defs[b.units[i].def as usize];
        for (a, ab) in def.abilities.iter().enumerate() {
            if b.tick < b.units[i].ready[a] {
                continue;
            }
            let targets = pick(rules, &b.units, i, ab, &dmg, &heal);
            if targets.is_empty() {
                continue;
            }
            let mut amount = def.per_target[a] * if def.human { b.start.combat_strength } else { b.start.swarm_strength };
            if ab.kind != AbilityKind::Repair && !def.boosts.is_empty() {
                amount = amount * pair_boost(rules, &b.units, i);
            }
            for &j in &targets {
                let tdef = b.units[j].def as usize;
                if ab.kind == AbilityKind::Repair {
                    heal[j] += amount * mend_factor(rules, &b.units, i, j);
                } else {
                    dmg[j] += amount * def.vs[tdef];
                }
                b.shots.push(Shot { from: b.units[i].id, to: b.units[j].id, ability: len_u32(a) });
            }
            b.units[i].ready[a] = b.tick + u64::from(ab.period);
        }
    }
    (dmg, heal)
}

/// Applies the tick's fire: the dead go, survivors take their repair. True if the boss died.
fn resolve(rules: &Rules, b: &mut Battle, dmg: &[Fx], heal: &[Fx]) -> bool {
    let mut boss_down = false;
    let mut kept = Vec::with_capacity(b.units.len());
    for (j, mut u) in std::mem::take(&mut b.units).into_iter().enumerate() {
        // The readouts count hull actually removed and restored: no overkill, no overheal.
        let taken = dmg[j].min(u.hp);
        if u.human {
            b.dealt_enemy += taken;
        } else {
            b.dealt_human += taken;
        }
        let left = u.hp - dmg[j];
        if left > Fx::ZERO {
            u.hp = (left + heal[j]).min(u.max_hp);
            b.repaired += u.hp - left;
            kept.push(u);
            continue;
        }
        b.deaths.push(Death { id: u.id, def: u.def, x: u.x, y: u.y });
        b.lost[u.def as usize] += 1;
        if u.wave > 0 && u.wave == b.wave {
            b.wave_killed += 1;
        }
        boss_down |= rules.defs[u.def as usize].boss;
    }
    b.units = kept;
    boss_down
}

/// One step of `step` toward `(tx, ty)`, or onto it when that close.
fn step_toward(u: &mut Unit, tx: Fx, ty: Fx, step: Fx) {
    let (dx, dy) = (tx - u.x, ty - u.y);
    let d = (dx.sq() + dy.sq()).root();
    if d <= step {
        u.x = tx;
        u.y = ty;
    } else {
        u.x += dx * step / d;
        u.y += dy * step / d;
    }
}

/// The nearest unit of the other side to unit `i` as it reckons them (`seen2`): its index
/// and true distance².
fn nearest_foe(rules: &Rules, units: &[Unit], i: usize) -> Option<(usize, Sq)> {
    let me = &units[i];
    units
        .iter()
        .enumerate()
        .filter(|(_, v)| v.human != me.human)
        .map(|(j, v)| (j, seen2(rules, me, v)))
        .min_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(j, _)| (j, dist2(me, &units[j])))
}

fn movement(rules: &Rules, b: &mut Battle) {
    let leash2 = rules.cfg.field.leash.sq();
    // Humanity's ships close together (235): at the pace of the fleet's slowest ship, so its
    // fast ships don't meet the swarm alone.
    let pace = b.units.iter().filter(|u| u.human).map(|u| rules.defs[u.def as usize].step).min().unwrap_or(Fx::ZERO);
    for i in 0..b.units.len() {
        let def = &rules.defs[b.units[i].def as usize];
        if !def.human && b.tick < b.units[i].wake {
            continue;
        }
        let foe = nearest_foe(rules, &b.units, i);
        let u = &b.units[i];
        let (tx, ty) = match foe {
            // Humanity's ships with nothing left to fight go home.
            None if def.human => (u.home_x, u.home_y),
            None => continue,
            Some((j, d2)) if def.human => {
                if d2 <= def.engage.sq() {
                    continue;
                }
                (b.units[j].x, b.units[j].y)
            }
            Some((j, d2)) => {
                if d2 <= def.close.sq() {
                    continue;
                }
                let t = &b.units[j];
                (t.x + u.home_x * def.close, t.y + u.home_y * def.close)
            }
        };
        let mut moved = b.units[i].clone();
        let step = if def.human && foe.is_some() { pace } else { def.step };
        step_toward(&mut moved, tx, ty, step);
        // Humanity's ships never chase past the leash.
        if def.human && foe.is_some() && moved.x.sq() + moved.y.sq() > leash2 {
            continue;
        }
        b.units[i] = moved;
    }
}

/// After the end, nobody fires: on a loss the enemy closes on Earth itself (the fall); on a
/// win the survivors scatter outward and humanity's ships go home.
fn after_end(rules: &Rules, b: &mut Battle) {
    let f = &rules.cfg.field;
    let won = b.outcome == Some(Outcome::Won);
    for u in &mut b.units {
        let def = &rules.defs[u.def as usize];
        if def.human {
            let (hx, hy) = (u.home_x, u.home_y);
            step_toward(u, hx, hy, def.step);
            continue;
        }
        let r = (u.x.sq() + u.y.sq()).root().max(Fx::EPSILON);
        let goal = if won { f.radius + f.entry_radius } else { f.earth_radius };
        let (mut tx, mut ty) = (u.x * goal / r, u.y * goal / r);
        if !won {
            tx += u.home_x * f.swarm_spacing;
            ty += u.home_y * f.swarm_spacing;
        }
        step_toward(u, tx, ty, def.step);
    }
}

/// Plays one battle tick, in place. A finished battle only plays out its ending (the fall
/// or the scatter): nothing fires and the result stands.
pub fn step(rules: &Rules, b: &mut Battle) {
    b.tick += 1;
    b.shots.clear();
    b.deaths.clear();
    b.dealt_human = Fx::ZERO;
    b.dealt_enemy = Fx::ZERO;
    b.repaired = Fx::ZERO;
    if b.outcome.is_some() {
        after_end(rules, b);
        return;
    }
    if b.next_wave_at.is_some_and(|t| b.tick >= t) {
        spawn_wave(rules, b);
    }
    let (dmg, heal) = fire(rules, b);
    let boss_down = resolve(rules, b, &dmg, &heal);
    movement(rules, b);
    // One loss condition, checked first: humanity gone is a loss even on the tick the
    // mothership falls.
    if !b.units.iter().any(|u| u.human) {
        b.outcome = Some(Outcome::Lost);
        b.ended_at = Some(b.tick);
    } else if boss_down {
        b.outcome = Some(Outcome::Won);
        b.ended_at = Some(b.tick);
    } else if !b.cleared && !b.units.iter().any(|u| !u.human) {
        b.cleared = true;
        b.next_wave_at = b.next_wave_at.map(|t| t.min(b.tick + rules.cfg.waves.gap_ticks));
        // A one-wave battle (232) is won once its wave is wiped out.
        if b.start.wave > 0 {
            b.outcome = Some(Outcome::Won);
            b.ended_at = Some(b.tick);
        }
    }
}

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

impl Battle {
    /// Each of humanity's ships left, by its place in `start.ships`, with its hull.
    pub fn survivors(&self) -> Vec<(usize, Fx)> {
        // Ships take ids 1..=n in the start's order, before any enemy.
        self.units.iter().filter(|u| u.human).map(|u| (u.id as usize - 1, u.hp)).collect()
    }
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
