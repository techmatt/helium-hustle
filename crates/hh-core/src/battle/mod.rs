//! The Act 2 space battle (209): a pure, seeded function of the starting fleet. The game's
//! rules never play it: at the arrival the fall is the rule, and the view replays the
//! battle from the timeline's record (its warships, the swarm's intel, a seed); the
//! cheats-only mock (through hh-wasm) and `hh-sim battle` play it too. The game's rules do
//! read its config's rows ([`shipped`]): the scouts, Earth's warships and the sites of the
//! calendar's scout fight (225, the `scouts` module). Spec: docs/ui/battle.md.
//!
//! The field is a plane with Earth at the origin. Humanity's ships start splayed in rings
//! round Earth (`formation`); enemies arrive in waves at the field's edge. Each tick every
//! unit's ready abilities fire on what is in their reach (damage is instant; a missile is
//! only drawn), the dead are removed, then everyone moves: humanity's ships close until an
//! enemy is in reach (never past the leash) and go home when none is left; the enemy closes
//! on the nearest of humanity's ships. One loss: humanity's ships all gone. One win: the
//! mothership destroyed.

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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleStart {
    /// Ship type ids, in the order they joined (the formation fills in this order).
    pub ships: Vec<String>,
    /// Multiplies humanity's hull and every ability's strength (offense and defense).
    pub combat_strength: Fx,
    /// Multiplies the enemy's hull and every ability's strength: the swarm's intel
    /// against human ships (225, the `scouts` module; 1 in the mock unless set).
    pub swarm_strength: Fx,
    pub seed: u64,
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
    let mut b = Battle {
        start: start.clone(),
        tick: 0,
        units: Vec::new(),
        wave: 0,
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
    for (&d, (x, y)) in defs.iter().zip(formation(rules, &defs)) {
        let hull = rules.defs[d].hull * start.combat_strength;
        add_unit(rules, &mut b, d, (x, y), hull, 0, (x, y), 0);
    }
    Ok(b)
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
    let entries: Vec<(Fx, Fx)> = (0..w.entries)
        .map(|_| {
            let turn = b.rng.fx_in(Fx::ZERO, Fx::ONE);
            math::on_circle(cfg.field.entry_radius, turn)
        })
        .collect();
    let total: u32 = w.units.iter().map(|u| u.count).sum();
    let mut k = 0u32;
    for wu in &w.units {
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
    b.next_wave_at = (b.wave < len_u32(cfg.waves.list.len())).then(|| b.tick + cfg.waves.max_wave_ticks);
}

fn len_u32(n: usize) -> u32 {
    u32::try_from(n).expect("a short list")
}

fn dist2(a: &Unit, b: &Unit) -> Sq {
    (a.x - b.x).sq() + (a.y - b.y).sq()
}

/// The targets ability `ab` of unit `i` hits this tick, best first (none: it holds its shot).
fn pick(units: &[Unit], i: usize, ab: &Ability, dmg: &[Fx], heal: &[Fx]) -> Vec<usize> {
    let me = &units[i];
    let reach2 = ab.reach.sq();
    let repair = ab.kind == AbilityKind::Repair;
    // (index, distance², hull left after this tick's fire so far, missing hull)
    let mut c: Vec<(usize, Sq, Fx, Fx)> = Vec::new();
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
        c.push((j, d2, left, missing));
    }
    let id = |j: usize| units[j].id;
    match ab.kind {
        AbilityKind::Burst | AbilityKind::Beam => c.sort_by(|a, b| a.1.cmp(&b.1).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Rail => c.sort_by(|a, b| b.2.cmp(&a.2).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Missiles => c.sort_by(|a, b| a.2.cmp(&b.2).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Repair => c.sort_by(|a, b| b.3.cmp(&a.3).then(id(a.0).cmp(&id(b.0)))),
    }
    c.truncate(ab.targets as usize);
    c.into_iter().map(|t| t.0).collect()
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
            let targets = pick(&b.units, i, ab, &dmg, &heal);
            if targets.is_empty() {
                continue;
            }
            let amount = def.per_target[a] * if def.human { b.start.combat_strength } else { b.start.swarm_strength };
            for &j in &targets {
                if ab.kind == AbilityKind::Repair {
                    heal[j] += amount;
                } else {
                    dmg[j] += amount;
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

/// The nearest unit of the other side to unit `i`: its index and distance².
fn nearest_foe(units: &[Unit], i: usize) -> Option<(usize, Sq)> {
    let me = &units[i];
    units
        .iter()
        .enumerate()
        .filter(|(_, v)| v.human != me.human)
        .map(|(j, v)| (j, dist2(me, v)))
        .min_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)))
}

fn movement(rules: &Rules, b: &mut Battle) {
    let leash2 = rules.cfg.field.leash.sq();
    for i in 0..b.units.len() {
        let def = &rules.defs[b.units[i].def as usize];
        if !def.human && b.tick < b.units[i].wake {
            continue;
        }
        let foe = nearest_foe(&b.units, i);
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
        step_toward(&mut moved, tx, ty, def.step);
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

/// A whole battle without the view, to its end or `max_ticks`.
pub fn play(rules: &Rules, start: &BattleStart) -> Result<BattleResult, String> {
    let mut b = new_battle(rules, start)?;
    while b.outcome.is_none() && b.tick < rules.cfg.max_ticks {
        step(rules, &mut b);
    }
    Ok(b.result())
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
