//! The Act 2 space battle (209): a pure, seeded function of the starting fleet. The game's
//! rules play it (232): each of the arrival's waves is one battle of one wave (the
//! `arrival` module), whose start the timeline records and the view replays; a start
//! with no wave set (tests) plays every wave in turn. The
//! game's rules also read its config's rows ([`shipped`]): the scouts and Earth's warships
//! of the calendar's scout fight (225, the `scouts` module, at a day's coarse step:
//! [`coarse_hit`]). Spec: docs/ui/battle.md.
//!
//! The field is a plane with Earth at the origin. Humanity's ships start splayed in rings
//! round Earth (`formation`); enemies arrive in waves at the field's edge. Each tick every
//! unit's ready abilities fire on what is in their reach (damage is instant; a missile is
//! only drawn), the dead are removed, then everyone moves: humanity's ships close together,
//! at the pace of the fleet's slowest, until an enemy is in reach (never past the leash) and
//! go home when none is left; the enemy closes on the nearest of humanity's ships. One loss: humanity's
//! ships all gone. A win: the mothership destroyed, or (a one-wave battle) its wave wiped out.

pub mod config;
pub mod fleet;
mod grid;
mod result;

use grid::{Grid, Near};

use serde::{Deserialize, Serialize};

pub use config::{Ability, AbilityKind, BattleConfig, Size};
pub use result::{ended, play, play_out, BattleResult, Frame, UnitRow};

use crate::fx::{Fx, Sq};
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
    /// The enemy stops closing inside this (one with `orbit` circles at it): its shortest
    /// attack reach times `close_in`.
    pub close: Fx,
    /// (319) An enemy's circling of its target, in [`TURN_STEPS`] a tick (0: none).
    pub orbit: Fx,
    /// Its damage multiplier on each def (542, its color's; 1 on humanity's own and for the
    /// enemy's fire).
    pub vs: Vec<Fx>,
    /// Its color's place in `colors.list`; none for a colorless ship and the enemy's.
    pub color: Option<usize>,
}

/// A config made ready to play: its unit types indexed.
#[derive(Debug, Clone)]
pub struct Rules {
    pub cfg: BattleConfig,
    pub defs: Vec<Def>,
    /// Each def's [`unit_strength`], worked out once (305: the fleet's estimate is read daily).
    units: Vec<Fx>,
    /// (319) [`TURN_STEPS`] points evenly round the unit circle, worked out once (`libm`
    /// through `math::on_circle`): an orbiting enemy turns its aim offset by these.
    turns: Vec<(Fx, Fx)>,
}

/// The steps of a full turn an orbiting enemy's aim offset moves through (319).
pub const TURN_STEPS: i64 = 72;

impl Rules {
    pub fn new(cfg: BattleConfig) -> Rules {
        let tps = i64::from(cfg.ticks_per_second);
        let def = |id: &str, human, boss, size, hull: Fx, speed: Fx, orbit: Fx, abilities: &[Ability]| {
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
                orbit: orbit.mul_ratio(TURN_STEPS, tps),
                abilities: abilities.to_vec(),
                vs: Vec::new(),
                color: None,
            }
        };
        let mut defs: Vec<Def> = cfg
            .ships
            .iter()
            .map(|s| (&s.class, s))
            .map(|(c, s)| def(&s.id, true, false, c.size, c.hull, c.speed, Fx::ZERO, &c.abilities))
            .collect();
        // The enemy's sizes are for drawing only: the boss is heavy.
        defs.extend(cfg.enemies.iter().map(|e| {
            let size = if e.boss { Size::Heavy } else { Size::Light };
            def(&e.id, false, e.boss, size, e.hull, e.speed, e.orbit, &e.abilities)
        }));
        // 542: each ship's color, and what it does to each def.
        let ids: Vec<String> = defs.iter().map(|d| d.id.clone()).collect();
        for (d, s) in defs.iter_mut().zip(&cfg.ships) {
            d.color = cfg.colors.list.iter().position(|c| Some(&c.id) == s.color.as_ref());
            d.vs = ids
                .iter()
                .enumerate()
                .map(|(j, e)| if j < cfg.ships.len() { Fx::ONE } else { cfg.colors.factor(s.color.as_deref(), e) })
                .collect();
        }
        for d in defs.iter_mut().filter(|d| !d.human) {
            d.vs = vec![Fx::ONE; ids.len()];
        }
        let units = defs.iter().map(|d| unit_strength_of(&cfg, d)).collect();
        let turns = (0..TURN_STEPS).map(|k| math::on_circle(Fx::ONE, Fx::ONE.mul_ratio(k, TURN_STEPS))).collect();
        Rules { cfg, defs, units, turns }
    }

    pub fn from_json(json: &str) -> Result<Rules, String> {
        BattleConfig::from_json(json).map(Rules::new)
    }

    pub fn def_index(&self, id: &str) -> Option<usize> {
        self.defs.iter().position(|d| d.id == id)
    }
}

/// The battle config the game plays (225): `configs/battle.json`, built in. The game's
/// rules read its rows (the scouts, Earth's warships) through this, so a unit
/// type has one home whether it fights on the calendar or in the battle. `hh-sim battle`
/// may still load another file for its own experiments.
pub fn shipped() -> &'static Rules {
    let o = OVERRIDE.load(std::sync::atomic::Ordering::Acquire);
    if !o.is_null() {
        // SAFETY: only `set_override` stores here, a leaked `Box<Rules>` never freed.
        return unsafe { &*o };
    }
    static R: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    R.get_or_init(|| Rules::from_json(SHIPPED_JSON).expect("configs/battle.json loads"))
}

/// A battle config the process plays in place of the shipped one (337: `hh-sim
/// --battle-config`, so a sim read can arm a battle config without a build). Null: the
/// shipped one. Never set by the game or the web build.
static OVERRIDE: std::sync::atomic::AtomicPtr<Rules> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Plays `json` (a battle config) in place of `configs/battle.json` from now on, process-wide,
/// or the shipped one again (`None`). For sim reads only: set it before any game starts, never
/// while one plays. Each config set is leaked (a read sets one or two).
pub fn set_override(json: Option<&str>) -> Result<(), String> {
    let p = match json {
        Some(j) => Box::into_raw(Box::new(Rules::from_json(j)?)),
        None => std::ptr::null_mut(),
    };
    OVERRIDE.store(p, std::sync::atomic::Ordering::Release);
    Ok(())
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
    pub hull: Vec<Fx>,
    /// Multiplies humanity's hull and every ability's strength (offense and defense).
    pub combat_strength: Fx,
    /// Multiplies the enemy's hull and every ability's strength: the swarm's intel
    /// against human ships (225, the `scouts` module) times the waves' `swarm_scale` (327,
    /// `scouts::arrival_strength`); 1 in a start outside the game (`BattleStart::mock`) unless set.
    pub swarm_strength: Fx,
    pub seed: u64,
    /// The one wave this battle plays (232: each arrival wave is its own battle, the
    /// `arrival` module), 1-based; 0 (tests): every wave in turn.
    pub wave: u32,
    /// Units intel added to a wave before 599: read from an older save's fights and dropped.
    #[serde(default, skip_serializing, deserialize_with = "dropped")]
    pub extra: (),
    /// (299) Timeline 1's wave 1 (one-wave battles only): each time the wave is wiped out it
    /// comes again, `gap_ticks` later and `again_growth` times as strong (612), until humanity's
    /// ships are all gone (the first fall is certain). Its repeats enter no estimate.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub endless: bool,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

pub(crate) fn dropped<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    serde::de::IgnoredAny::deserialize(d).map(|_| ())
}

impl BattleStart {
    /// A start outside the game (`hh-sim battle` and `odds`, tests): every ship whole, the swarm
    /// at strength 1, every wave in turn. The game's own start
    /// (`arrival`) sets every field itself; others override fields with `..`.
    pub fn mock(ships: Vec<String>, combat_strength: Fx, seed: u64) -> Self {
        BattleStart {
            ships,
            hull: Vec::new(),
            combat_strength,
            swarm_strength: Fx::ONE,
            seed,
            wave: 0,
            extra: (),
            endless: false,
        }
    }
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
    /// How many times an endless wave has come again (0: its first group, and any other wave's).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub group: u32,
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

/// The formation: each ship's place round Earth, heavy ships on the inner rings and light
/// ones outside, a ring's k-th ship at `k × slot_turn` of a turn round it, so a growing
/// fleet fills in without moving a ship already there.
pub fn formation(rules: &Rules, defs: &[usize]) -> Vec<(Fx, Fx)> {
    let f = &rules.cfg.field;
    let mut filled: Vec<(Size, u32, u32)> = Vec::new(); // (size, ring, ships on it)
    defs.iter()
        .map(|&d| {
            let size = rules.defs[d].size;
            let first = if size == Size::Heavy { f.big_ring } else { f.small_ring };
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
                    let turn = turn - turn.floor_whole();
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
    let mut b = Battle {
        start: start.clone(),
        tick: 0,
        units: Vec::new(),
        // A one-wave battle's next wave is that one.
        wave: start.wave.saturating_sub(1),
        wave_arrived_at: 0,
        wave_size: 0,
        wave_killed: 0,
        group: 0,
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
/// color's multiplier on it applies (1 on a scout). The swarm's strength is
/// the caller's (it makes the target that much tougher).
pub fn coarse_hit(rules: &Rules, ship: &str, target: &str, combat_strength: Fx, seconds: Fx) -> Fx {
    let Some(d) = rules.def_index(ship).map(|d| &rules.defs[d]) else { return Fx::ZERO };
    let per_second = d
        .abilities
        .iter()
        .filter(|a| a.kind != AbilityKind::Repair)
        .fold(Fx::ZERO, |sum, a| sum + a.strength.mul_ratio(1, i64::from(a.targets.max(1))));
    let vs = rules.def_index(target).map_or(Fx::ONE, |t| d.vs[t]);
    per_second * combat_strength * seconds * vs
}

/// One unit's strength estimate (258; docs/rules/arrival.md, *Fleet strength*) at strength
/// multiplier 1: `√(hull × fire a second)`, its fire each attack's whole strength a second
/// (278: every target it can take, as against a swarm; repair none), no colors or
/// reach (a fleet's mix is counted apart: [`Mix`]). A side's strength multiplier scales hull and fire both, so the estimate by it once.
/// Times `waves.strength_scale` (281: one display scale for every estimate; 355: wave 1 at
/// intel rank 0 reads 100; a ratio of two estimates doesn't move with it).
pub fn unit_strength(rules: &Rules, id: &str) -> Fx {
    rules.def_index(id).map_or(Fx::ZERO, |d| rules.units[d])
}

/// [`unit_strength`] worked out for `d`.
fn unit_strength_of(cfg: &BattleConfig, d: &Def) -> Fx {
    let fire = d.abilities.iter().filter(|a| a.kind != AbilityKind::Repair).fold(Fx::ZERO, |sum, a| sum + a.strength);
    (d.hull * fire).root() * cfg.waves.strength_scale
}

/// A fleet's strength by color (542, 555): what its combined strength is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mix {
    /// Each color's ships, summed, in `colors.list`'s order, and the colorless ships'.
    pub color: Vec<Fx>,
    pub neutral: Fx,
}

impl Mix {
    pub fn new(rules: &Rules) -> Mix {
        Mix { color: vec![Fx::ZERO; rules.cfg.colors.list.len()], neutral: Fx::ZERO }
    }

    /// Counts a ship of type `kind` at `strength`.
    pub fn add(&mut self, rules: &Rules, kind: &str, strength: Fx) {
        match rules.def_index(kind).and_then(|d| rules.defs[d].color) {
            Some(c) => self.color[c] += strength,
            None => self.neutral += strength,
        }
    }

    /// Its ships' strength summed, colors ignored: what an even fleet of them is worth.
    pub fn total(&self) -> Fx {
        self.color.iter().copied().sum::<Fx>() + self.neutral
    }

    /// The fleet's strength in each color (555, Matt), in `colors.list`'s order: its ships' summed
    /// times the number of colors, so an even fleet's colors each read what the whole does, plus
    /// the colorless ships' (`neutral_strength` of theirs, spread evenly).
    pub fn colors(&self, rules: &Rules) -> Vec<Fx> {
        let n = self.color.len() as i64;
        let plain = self.neutral * rules.cfg.colors.neutral_strength;
        self.color.iter().map(|c| c.mul_int(n) + plain).collect()
    }

    /// The fleet's one combined strength (555, Matt): the soft average ([`crate::math::soft_mean`],
    /// power `mix_power`) of its strength in each color. Every wave is an even mix of the types the
    /// colors beat, so every color weighs the same; a wave that weren't would give its shares here.
    pub fn strength(&self, rules: &Rules) -> Fx {
        let colors = self.colors(rules);
        crate::math::soft_mean(&colors, &vec![Fx::ONE; colors.len()], rules.cfg.colors.mix_power)
    }

    /// The combined strength over the ships' own summed: 1 for even colors and for no fleet.
    pub fn factor(&self, rules: &Rules) -> Fx {
        let total = self.total();
        if total <= Fx::ZERO {
            Fx::ONE
        } else {
            self.strength(rules) / total
        }
    }
}

/// Wave `wave`'s (1-based) threat (278): what the strength estimate multiplies its units by,
/// how it comes in and its numbers' worth beyond its units' strength, calibrated so an even
/// ratio is an even fight. 0 for no such wave.
pub fn wave_threat(rules: &Rules, wave: usize) -> Fx {
    wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i)).map_or(Fx::ZERO, |w| w.threat)
}

/// Wave `wave`'s (1-based) units' strength, summed: before its threat, the swarm's scale and intel. 0 for no
/// such wave.
pub fn wave_units_strength(rules: &Rules, wave: usize) -> Fx {
    let units = wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i)).map_or(&[][..], |w| &w.units);
    units.iter().fold(Fx::ZERO, |s, u| s + unit_strength(rules, &u.unit).mul_int(i64::from(u.count)))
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

/// What an endless wave's group multiplies the start's swarm strength by (612): `again_growth` once
/// for each time the wave has come again, 1 for the first group. `Fx` panics on overflow, which takes
/// about 80 groups: a fleet that beat those would be some 10^8 times the wave.
pub fn group_growth(rules: &Rules, group: u32) -> Fx {
    (0..group).fold(Fx::ONE, |x, _| x * rules.cfg.waves.again_growth)
}

/// The strength the swarm on the field fights at, hull and fire: the start's, times its group's
/// growth. A group comes only once the field is clear, so all of it is of one group.
fn swarm_strength(rules: &Rules, b: &Battle) -> Fx {
    b.start.swarm_strength * group_growth(rules, b.group)
}

fn spawn_wave(rules: &Rules, b: &mut Battle) {
    let cfg = &rules.cfg;
    b.wave += 1;
    // A one-wave battle's wave spawns twice only when it is endless.
    if b.start.wave > 0 && b.wave_size > 0 {
        b.group += 1;
    }
    let strength = swarm_strength(rules, b);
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
            let turn = turn - turn.floor_whole();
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
            let hull = rules.defs[def].hull * strength;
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

/// The targets ability `ab` of unit `i` hits this tick, best first (none: it holds its shot).
fn pick(rules: &Rules, units: &[Unit], i: usize, ab: &Ability, dmg: &[Fx], heal: &[Fx], near: Near) -> Vec<usize> {
    let me = &units[i];
    let reach2 = ab.reach.sq();
    let repair = ab.kind == AbilityKind::Repair;
    // (index, distance², hull left after this tick's fire so far, missing hull)
    let mut c: Vec<(usize, Sq, Fx, Fx)> = Vec::new();
    let mut consider = |j: usize| {
        let v = &units[j];
        if j == i || (v.human == me.human) != repair {
            return;
        }
        let d2 = dist2(me, v);
        if d2 > reach2 {
            return;
        }
        let left = v.hp - dmg[j];
        let missing = v.max_hp - left - heal[j];
        // Never fire on the doomed (overkill) or mend the whole.
        if left <= Fx::ZERO || (repair && missing <= Fx::ZERO) {
            return;
        }
        c.push((j, d2, left, missing));
    };
    // The order candidates come in doesn't matter: the sort below ends on the unit id.
    match near {
        Near::All => (0..units.len()).for_each(consider),
        // Out of reach read from the grid's positions (`fire`'s: nobody moves while they
        // fire), before the unit itself (305: most candidates are, and a unit is ~100 bytes).
        Near::Grid(grid) => grid.near(me.human == repair, me.x, me.y, ab.reach, |j, x, y| {
            if (me.x - x).sq() + (me.y - y).sq() <= reach2 {
                consider(j);
            }
        }),
    }
    let id = |j: usize| units[j].id;
    // A ship's attack takes the enemy types it does the most damage to first (238; its
    // color's, 542), then its kind's own order.
    let vs = &rules.defs[me.def as usize].vs;
    let first = |a: &(usize, Sq, Fx, Fx), b: &(usize, Sq, Fx, Fx)| {
        if repair || !me.human {
            std::cmp::Ordering::Equal
        } else {
            vs[units[b.0].def as usize].cmp(&vs[units[a.0].def as usize])
        }
    };
    match ab.kind {
        AbilityKind::Burst | AbilityKind::Beam => {
            c.sort_by(|a, b| first(a, b).then(a.1.cmp(&b.1)).then(id(a.0).cmp(&id(b.0))))
        }
        AbilityKind::Rail => c.sort_by(|a, b| first(a, b).then(b.2.cmp(&a.2)).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Missiles => c.sort_by(|a, b| first(a, b).then(a.2.cmp(&b.2)).then(id(a.0).cmp(&id(b.0)))),
        AbilityKind::Repair => c.sort_by(|a, b| b.3.cmp(&a.3).then(id(a.0).cmp(&id(b.0)))),
    }
    c.truncate(ab.targets as usize);
    c.into_iter().map(|t| t.0).collect()
}

/// Every ready ability fires; returns each unit's damage and repair this tick.
fn fire(rules: &Rules, b: &mut Battle, look: Look) -> (Vec<Fx>, Vec<Fx>) {
    let n = b.units.len();
    let mut dmg = vec![Fx::ZERO; n];
    let mut heal = vec![Fx::ZERO; n];
    // Nobody moves while they fire: the grid holds them where they are.
    let grid = look.grid(b.units.len()).then(|| Grid::build(&b.units, Fx::ZERO));
    let near = grid.as_ref().map_or(Near::All, Near::Grid);
    let swarm = swarm_strength(rules, b);
    for i in 0..n {
        if b.tick < b.units[i].wake {
            continue;
        }
        let def = &rules.defs[b.units[i].def as usize];
        for (a, ab) in def.abilities.iter().enumerate() {
            if b.tick < b.units[i].ready[a] {
                continue;
            }
            let targets = pick(rules, &b.units, i, ab, &dmg, &heal, near);
            if targets.is_empty() {
                continue;
            }
            let amount = def.per_target[a] * if def.human { b.start.combat_strength } else { swarm };
            for &j in &targets {
                let tdef = b.units[j].def as usize;
                if ab.kind == AbilityKind::Repair {
                    heal[j] += amount;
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

/// The nearest unit of the other side to unit `i`: its index and distance².
fn nearest_foe(units: &[Unit], i: usize, near: Near) -> Option<(usize, Sq)> {
    let me = &units[i];
    let found = match near {
        Near::All => {
            units.iter().enumerate().filter(|(_, v)| v.human != me.human).map(|(j, v)| (dist2(me, v), j)).min()
        }
        // (The grid's own positions, kept current, stand for the units'.)
        Near::Grid(grid) => grid.nearest(!me.human, me.x, me.y),
    };
    found.map(|(d2, j)| (j, d2))
}

/// (319) Where ship `u` forms up advancing on enemy `t`: `hold` of its longest reach short of
/// it along the line from Earth to the enemy, so long-reach ships stand behind the short, and
/// `line` of its formation slot's offset across that line, at most its reach, so the fleet
/// comes on abreast.
fn line_station(rules: &Rules, def: &Def, u: &Unit, t: &Unit) -> (Fx, Fx) {
    let f = &rules.cfg.field;
    // The line of advance: Earth to the enemy (or the ship to it, an enemy on Earth).
    let (mut ax, mut ay) = (t.x, t.y);
    let mut r = (ax.sq() + ay.sq()).root();
    if r <= Fx::ONE {
        (ax, ay) = (t.x - u.x, t.y - u.y);
        r = (ax.sq() + ay.sq()).root().max(Fx::EPSILON);
    }
    let (dx, dy) = (ax / r, ay / r);
    let along = u.home_x * dx + u.home_y * dy;
    let (mut lx, mut ly) = ((u.home_x - dx * along) * f.line, (u.home_y - dy * along) * f.line);
    let lat = (lx.sq() + ly.sq()).root();
    if lat > def.engage {
        lx = lx * def.engage / lat;
        ly = ly * def.engage / lat;
    }
    let back = def.engage * f.hold;
    (t.x - dx * back + lx, t.y - dy * back + ly)
}

fn movement(rules: &Rules, b: &mut Battle, look: Look) {
    // Each unit moves at most a step (its own, or the fleet's pace, never more) and moves
    // once, so the grid of where they stood stays within that of where they are.
    let slack = rules.defs.iter().map(|d| d.step).max().unwrap_or(Fx::ZERO) + Fx::EPSILON.mul_int(4);
    let mut grid = look.grid(b.units.len()).then(|| Grid::build(&b.units, slack));
    let f = &rules.cfg.field;
    let leash2 = f.leash.sq();
    // Humanity's ships close together (235): at the fleet's pace, its slowest ship's, so its
    // fast ships don't meet the swarm alone (319 measured a median ship's pace: the fleet
    // came in piecemeal, ~25% weaker for its strength and its odds flatter).
    let pace = b.units.iter().filter(|u| u.human).map(|u| rules.defs[u.def as usize].step).min().unwrap_or(Fx::ZERO);
    for i in 0..b.units.len() {
        let def = &rules.defs[b.units[i].def as usize];
        if !def.human && b.tick < b.units[i].wake {
            continue;
        }
        let foe = nearest_foe(&b.units, i, grid.as_ref().map_or(Near::All, Near::Grid));
        let u = &b.units[i];
        // The fleet's pace (235), or a ship's own speed going home.
        let mut step = def.step;
        let (tx, ty) = match foe {
            // Humanity's ships with nothing left to fight go home.
            None if def.human => (u.home_x, u.home_y),
            None => continue,
            Some((j, d2)) if def.human => {
                if d2 <= def.engage.sq() {
                    continue;
                }
                let t = &b.units[j];
                step = pace.min(def.step);
                line_station(rules, def, u, t)
            }
            Some((j, d2)) => {
                if d2 <= def.close.sq() && def.orbit == Fx::ZERO {
                    continue;
                }
                let t = &b.units[j];
                let (ox, oy) = if def.orbit == Fx::ZERO {
                    (u.home_x, u.home_y)
                } else {
                    // 319: a strafing swarm circles what it attacks, each at its own offset.
                    let k = (def.orbit.mul_int(i64::try_from(b.tick).unwrap_or(i64::MAX)).floor_int()
                        + i64::from(u.id))
                    .rem_euclid(TURN_STEPS);
                    let (c, s) = rules.turns[usize::try_from(k).expect("in range")];
                    (u.home_x * c - u.home_y * s, u.home_x * s + u.home_y * c)
                };
                (t.x + ox * def.close, t.y + oy * def.close)
            }
        };
        let mut moved = b.units[i].clone();
        step_toward(&mut moved, tx, ty, step);
        // Humanity's ships never chase past the leash.
        if def.human && foe.is_some() && moved.x.sq() + moved.y.sq() > leash2 {
            continue;
        }
        if let Some(g) = grid.as_mut() {
            g.moved(i, moved.x, moved.y);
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
    step_by(rules, b, Look::Auto);
}

/// How units find each other this tick (262): the grid's nearby cells or a scan of every
/// unit. Both play the same battle; the test that checks so forces each.
#[derive(Clone, Copy)]
pub(crate) enum Look {
    /// The grid from [`grid::SCAN_BELOW`] units up, the scan below.
    Auto,
    #[cfg(test)]
    Grid,
    #[cfg(test)]
    Scan,
}

impl Look {
    fn grid(self, units: usize) -> bool {
        match self {
            Look::Auto => units >= grid::SCAN_BELOW,
            #[cfg(test)]
            Look::Grid => true,
            #[cfg(test)]
            Look::Scan => false,
        }
    }
}

/// [`step`], finding units as `look` says: for the test that the grid plays as the scan.
pub(crate) fn step_by(rules: &Rules, b: &mut Battle, look: Look) {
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
    let (dmg, heal) = fire(rules, b, look);
    let boss_down = resolve(rules, b, &dmg, &heal);
    movement(rules, b, look);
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
        // A one-wave battle (232) is won once its wave is wiped out; an endless one (299,
        // timeline 1's wave 1) sends the wave again instead.
        if b.start.wave > 0 && b.start.endless {
            b.wave = b.start.wave - 1;
            b.next_wave_at = Some(b.tick + rules.cfg.waves.gap_ticks);
        } else if b.start.wave > 0 {
            b.outcome = Some(Outcome::Won);
            b.ended_at = Some(b.tick);
        }
    }
}
