//! The space battle's config (`configs/battle.json`): the field, the ship classes and the
//! types in them, the colors (which swarm type each beats), the enemy's types, the waves and
//! the fleet's build rules. Every key is required (a missing one
//! is a load error, never a default) and unknown keys are refused. Spec: docs/ui/battle.md.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::fx::Fx;

/// How an ability picks its targets (all within its reach) and what it does to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    /// Up to `targets` of the nearest enemies: flak, point defense, a Shard's sting.
    Burst,
    /// The nearest enemy: a laser held on one target.
    Beam,
    /// The toughest enemy (the most hull left): one long-reach, slow, heavy shot.
    Rail,
    /// Up to `targets` of the weakest enemies, each a different one: a missile volley.
    /// The damage is instant; a missile is only drawn.
    Missiles,
    /// Up to `targets` of the most damaged other allies: hull back, not damage.
    Repair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Light,
    Heavy,
}

/// One ability. `strength` is its throughput a second, all targets together (for a ship of
/// humanity's, before combat strength): each shot, every `period` ticks, gives each of up
/// to `targets` targets `strength × period / (ticks_per_second × targets)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    pub kind: AbilityKind,
    pub strength: Fx,
    pub targets: u32,
    pub reach: Fx,
    pub period: u32,
}

/// What a class of ships is (542, Matt): every ship of it is the same but for its color, so no
/// ship is best by itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipClass {
    pub size: Size,
    pub hull: Fx,
    /// Distance a second.
    pub speed: Fx,
    /// Ship points to build one.
    pub cost: Fx,
    /// Calendar days to build one (255; `fleet::Yard::day`).
    pub build_days: u32,
    pub abilities: Vec<Ability>,
}

/// One of humanity's ship types: a class in a color.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipType {
    pub id: String,
    pub name: String,
    /// Its color, an Earth Tech track's id (`colors`); none: the Picket and AEGIS.
    pub color: Option<String>,
    /// Its class's row.
    pub class: ShipClass,
}

/// A ship type as the config file writes it: its class by name.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShipRow {
    id: String,
    name: String,
    class: String,
    /// Always written: `null` for a ship with no color (a missing key is a load error).
    #[serde(deserialize_with = "Option::deserialize")]
    color: Option<String>,
}

/// One of the enemy's unit types. The `boss` is the mothership: destroying it wins. A
/// `scout` (225) has no weapons: it comes before the arrival on the calendar (the
/// `scouts` module, docs/rules/scouts.md), and an arrival wave may carry one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyType {
    pub id: String,
    pub name: String,
    pub hull: Fx,
    pub speed: Fx,
    pub boss: bool,
    pub scout: bool,
    /// Its name, look and size are a placeholder (542), labeled so in the config: a note
    /// for its reader, no code uses it.
    pub placeholder: bool,
    /// (319) Turns a second it circles the ship it attacks, at its own aim offset: a
    /// Shard's strafing swarm. 0: it holds its spot once in reach.
    pub orbit: Fx,
    pub abilities: Vec<Ability>,
}

/// The field: Earth at the origin, distances in the field's units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// The drawn field's half-width.
    pub radius: Fx,
    pub earth_radius: Fx,
    /// Waves arrive centered on this circle.
    pub entry_radius: Fx,
    /// The formation: heavy ships on rings from `big_ring` out, light ships from `small_ring`
    /// out, each ring `ring_gap` beyond the last, ships at least `spacing` apart round it.
    pub big_ring: Fx,
    pub small_ring: Fx,
    pub ring_gap: Fx,
    pub spacing: Fx,
    /// Humanity's ships never chase past this distance from Earth.
    pub leash: Fx,
    /// (319) The battle line: a ship advancing on its target forms up this share of its
    /// longest reach short of it, so long-reach ships stand behind the short ones...
    pub hold: Fx,
    /// ...and this share of its formation slot's offset across the line of advance, so the
    /// fleet comes on abreast instead of in a clump.
    pub line: Fx,
    /// An enemy stops closing once its nearest target is within this share of its shortest
    /// reach (319: one with `orbit` circles at that distance instead). Each aims at its own point within that distance of the target (a seeded draw),
    /// so a swarm spreads round what it attacks instead of piling onto one spot.
    pub close_in: Fx,
    /// A wave's group at one entry spreads over a disc of radius `swarm_spacing × √count`.
    pub swarm_spacing: Fx,
    /// A formation ring's k-th ship sits `k × slot_turn` of a turn round it (the golden
    /// angle, 0.381966, spreads any count evenly and never moves a ship as more arrive).
    pub slot_turn: Fx,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveUnits {
    pub unit: String,
    pub count: u32,
}

/// How a wave comes in (232): its entries sit evenly round the field's edge at a seeded
/// turn, each nudged a little, so the patterns differ visibly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    /// From one point (one entry).
    Point,
    /// Along 2 to 3 distinct vectors (Matt, 232).
    Vectors,
    /// Spread roughly evenly round the whole edge (8 entries or more).
    Spread,
}

impl Pattern {
    /// The entries the pattern allows.
    pub fn entries(self) -> std::ops::RangeInclusive<u32> {
        match self {
            Pattern::Point => 1..=1,
            Pattern::Vectors => 2..=3,
            Pattern::Spread => 8..=u32::MAX,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub pattern: Pattern,
    /// Entry points round the field's edge (the pattern bounds how many).
    pub entries: u32,
    pub units: Vec<WaveUnits>,
    /// What the strength estimate multiplies the wave's units by (278, `battle::wave_threat`):
    /// calibrated on played fights so an even ratio is an even fight. The battle never reads it.
    pub threat: Fx,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waves {
    /// Ticks before the first wave.
    pub lead_ticks: u64,
    /// Ticks from a wave cleared to the next.
    pub gap_ticks: u64,
    /// A wave not cleared by then: the next comes anyway, on top of it.
    pub max_wave_ticks: u64,
    /// Each enemy starts moving up to this many ticks after its wave arrives (drawn).
    pub stagger_ticks: u32,
    /// One scale on every strength estimate (281, `battle::unit_strength`): sets the size
    /// of the numbers shown (355: wave 1's at intel rank 0 read 100; 130 since 625 made the wave stronger), never a ratio. The
    /// battle never reads it.
    pub strength_scale: Fx,
    /// (327) The swarm's own strength in an arrival battle, as `warships.combat_strength` is
    /// Earth's: the game's `BattleStart::swarm_strength` is it times the intel rank's
    /// (`scouts::arrival_strength`), so it scales every wave's hull and fire and its estimate
    /// alike, and the shown ratio still reads the fight. Never a unit's estimate.
    pub swarm_scale: Fx,
    /// (612, Matt) Timeline 1's endless wave (`BattleStart::endless`): each group that comes is this
    /// many times as strong as the one before it, hull and fire.
    pub again_growth: Fx,
    pub list: Vec<Wave>,
}

/// The ships' colors (542, Matt; docs/rules/arrival-fleets.md): each beats one swarm type and is
/// weak to another. A ship with no color, and an enemy no color names, take normal damage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    /// A color's damage to the type it beats, and to the one it is weak to (1: normal).
    pub strong_damage: Fx,
    pub weak_damage: Fx,
    /// (555, Matt) The power of the soft average that combines a fleet's three color strengths
    /// into one (`battle::Mix::strength`): 1 a plain average, lower the more an uneven fleet loses.
    /// The battle never reads it.
    pub mix_power: Fx,
    /// What a colorless ship adds to each color's strength, over its own.
    pub neutral_strength: Fx,
    pub list: Vec<Color>,
}

/// One color: an Earth Tech track's id, and the swarm types it beats and is weak to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Color {
    pub id: String,
    pub strong: String,
    pub weak: String,
}

impl Colors {
    /// A ship of `color`'s damage multiplier on enemy type `enemy`.
    pub fn factor(&self, color: Option<&str>, enemy: &str) -> Fx {
        match self.list.iter().find(|c| Some(c.id.as_str()) == color) {
            Some(c) if c.strong == enemy => self.strong_damage,
            Some(c) if c.weak == enemy => self.weak_damage,
            _ => Fx::ONE,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BattleConfig {
    pub name: String,
    pub ticks_per_second: u32,
    /// A guard, not a rule (612): a battle still on after this many ticks is a bug, and `play_out`
    /// returns an error.
    pub max_ticks: u64,
    pub field: Field,
    pub colors: Colors,
    pub ships: Vec<ShipType>,
    pub enemies: Vec<EnemyType>,
    pub waves: Waves,
    pub warships: Warships,
}

/// The config file's own shape.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    name: String,
    ticks_per_second: u32,
    max_ticks: u64,
    field: Field,
    colors: Colors,
    classes: BTreeMap<String, ShipClass>,
    ships: Vec<ShipRow>,
    enemies: Vec<EnemyType>,
    waves: Waves,
    warships: Warships,
}

/// Earth's warships in the game (225; 232): what its production builds from a
/// timeline's first day on (the `scouts` module; timeline 1's: the reveal) and fights the arrival's waves with (the `arrival`
/// module). Production builds each type an Earth Tech upgrade opens (a `ship` effect), or the
/// `start` types while none is open (`earth_tech::open_ships`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warships {
    pub combat_strength: Fx,
    /// The types built until a track opens one.
    pub start: Vec<String>,
}

impl BattleConfig {
    /// Parses and checks a battle config.
    pub fn from_json(json: &str) -> Result<BattleConfig, String> {
        let f: ConfigFile = serde_json::from_str(json).map_err(|e| format!("battle config: {e}"))?;
        let ships = f
            .ships
            .into_iter()
            .map(|s| match f.classes.get(&s.class) {
                Some(class) => Ok(ShipType { id: s.id, name: s.name, color: s.color, class: class.clone() }),
                None => Err(format!("battle config: {}: no class {:?}", s.id, s.class)),
            })
            .collect::<Result<_, _>>()?;
        let c = BattleConfig {
            name: f.name,
            ticks_per_second: f.ticks_per_second,
            max_ticks: f.max_ticks,
            field: f.field,
            colors: f.colors,
            ships,
            enemies: f.enemies,
            waves: f.waves,
            warships: f.warships,
        };
        c.check()?;
        Ok(c)
    }

    pub fn ship(&self, id: &str) -> Option<&ShipType> {
        self.ships.iter().find(|s| s.id == id)
    }

    pub fn enemy(&self, id: &str) -> Option<&EnemyType> {
        self.enemies.iter().find(|e| e.id == id)
    }

    fn check(&self) -> Result<(), String> {
        let mut errors = Vec::new();
        let mut ids = std::collections::BTreeSet::new();
        for id in self.ships.iter().map(|s| &s.id).chain(self.enemies.iter().map(|e| &e.id)) {
            if !ids.insert(id.clone()) {
                errors.push(format!("unit id {id:?} appears twice"));
            }
        }
        if self.ticks_per_second == 0 {
            errors.push("ticks_per_second: must be positive".into());
        }
        let f = &self.field;
        let lengths = [
            ("radius", f.radius),
            ("earth_radius", f.earth_radius),
            ("entry_radius", f.entry_radius),
            ("big_ring", f.big_ring),
            ("small_ring", f.small_ring),
            ("ring_gap", f.ring_gap),
            ("leash", f.leash),
            ("hold", f.hold),
            ("line", f.line),
            ("close_in", f.close_in),
            ("swarm_spacing", f.swarm_spacing),
            ("slot_turn", f.slot_turn),
        ];
        for (name, v) in lengths {
            if v.is_negative() {
                errors.push(format!("field.{name}: can't be negative"));
            }
        }
        if f.spacing <= Fx::ZERO || f.radius <= Fx::ZERO {
            errors.push("field.spacing and field.radius: must be positive".into());
        }
        // The fleet closes at its slowest ship's pace (235): a ship that can't move would hold
        // every mixed fleet still.
        for s in self.ships.iter().filter(|s| s.class.speed <= Fx::ZERO) {
            errors.push(format!("{}: a ship's speed must be positive", s.id));
        }
        let bodies = self
            .ships
            .iter()
            .map(|s| (&s.id, s.class.hull, s.class.speed))
            .chain(self.enemies.iter().map(|e| (&e.id, e.hull, e.speed)));
        for (id, hull, speed) in bodies {
            if hull <= Fx::ZERO || speed.is_negative() {
                errors.push(format!("{id}: hull must be positive and speed not negative"));
            }
        }
        // The calendar's production buys ships until its points run short (225).
        for s in self.ships.iter().filter(|s| s.class.cost <= Fx::ZERO || s.class.build_days == 0) {
            errors.push(format!("{}: cost and build_days must be positive", s.id));
        }
        let abilities = self
            .ships
            .iter()
            .map(|s| (&s.id, &s.class.abilities))
            .chain(self.enemies.iter().map(|e| (&e.id, &e.abilities)));
        for (id, list) in abilities {
            let scout = self.enemies.iter().any(|e| &e.id == id && e.scout);
            if list.is_empty() != scout {
                errors.push(format!("{id}: a scout has no abilities, every other unit some"));
            }
            for a in list {
                if a.targets == 0 || a.period == 0 {
                    errors.push(format!("{id}: an ability's targets and period must be positive"));
                }
                if a.strength.is_negative() || a.reach.is_negative() {
                    errors.push(format!("{id}: an ability's strength and reach can't be negative"));
                }
            }
        }
        for e in &self.enemies {
            if e.abilities.iter().any(|a| a.kind == AbilityKind::Repair) {
                errors.push(format!("{}: the enemy doesn't repair", e.id));
            }
            if e.orbit.is_negative() {
                errors.push(format!("{}: orbit can't be negative", e.id));
            }
        }
        let bosses: Vec<_> = self.enemies.iter().filter(|e| e.boss).collect();
        if bosses.len() != 1 {
            errors.push("enemies: exactly one boss (the mothership)".into());
        }
        if self.enemies.iter().any(|e| e.boss && e.scout) {
            errors.push("enemies: the boss is no scout".into());
        }
        if self.waves.list.is_empty() {
            errors.push("waves.list: empty".into());
        }
        for (i, w) in self.waves.list.iter().enumerate() {
            if !w.pattern.entries().contains(&w.entries) {
                errors.push(format!("wave {}: {:?} takes {:?} entries", i + 1, w.pattern, w.pattern.entries()));
            } else {
                // A swarm spreads over a disc of radius swarm_spacing × √(its count at one
                // entry); it must fit the field.
                let total: u32 = w.units.iter().map(|u| u.count).sum();
                let group = Fx::from_int(i64::from(total.div_ceil(w.entries)));
                if f.swarm_spacing * group.root() > f.radius {
                    errors.push(format!("wave {}: a swarm at one entry spreads wider than the field", i + 1));
                }
            }
            for u in &w.units {
                if !self.enemies.iter().any(|e| e.id == u.unit) {
                    errors.push(format!("wave {}: unknown enemy {:?}", i + 1, u.unit));
                }
            }
        }
        let boss_in_last = self
            .waves
            .list
            .last()
            .is_some_and(|w| w.units.iter().any(|u| u.count > 0 && bosses.iter().any(|b| b.id == u.unit)));
        if !boss_in_last {
            errors.push("waves.list: the last wave must bring the boss".into());
        }
        if self.warships.start.is_empty() || self.warships.start.iter().any(|t| self.ship(t).is_none()) {
            errors.push("warships.start: ship types, at least one".into());
        }
        if self.waves.list.iter().any(|w| w.threat <= Fx::ZERO) {
            errors.push("waves.list: every wave's threat above zero".into());
        }
        if self.waves.strength_scale <= Fx::ZERO {
            errors.push("waves.strength_scale: must be positive".into());
        }
        if self.waves.swarm_scale <= Fx::ZERO {
            errors.push("waves.swarm_scale: must be positive".into());
        }
        // At 1 a strong fleet would never fall to timeline 1's wave.
        if self.waves.again_growth <= Fx::ONE {
            errors.push("waves.again_growth: must be above 1".into());
        }
        if self.warships.combat_strength <= Fx::ZERO {
            errors.push("warships.combat_strength: must be positive".into());
        }
        let co = &self.colors;
        if co.strong_damage < Fx::ONE || co.weak_damage > Fx::ONE || co.weak_damage.is_negative() {
            errors.push("colors: strong_damage at least 1, weak_damage 0 to 1".into());
        }
        if co.mix_power < Fx::ONE.mul_ratio(1, 10) || co.mix_power > Fx::ONE {
            errors.push("colors: mix_power 0.1 to 1".into());
        }
        if co.neutral_strength.is_negative() || co.neutral_strength > Fx::ONE {
            errors.push("colors: neutral_strength 0 to 1".into());
        }
        let (mut seen, mut beaten) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for c in &co.list {
            let hunted = |e: &str| self.enemy(e).is_some_and(|e| !e.boss && !e.scout);
            if !seen.insert(&c.id)
                || !beaten.insert(&c.strong)
                || c.strong == c.weak
                || !hunted(&c.strong)
                || !hunted(&c.weak)
            {
                errors.push(format!(
                    "color {:?}: once, beating one armed enemy type no other color beats and weak to another, neither the boss",
                    c.id
                ));
            }
        }
        if co.list.is_empty() {
            errors.push("colors.list: empty".into());
        }
        for s in &self.ships {
            if s.color.as_ref().is_some_and(|c| !co.list.iter().any(|x| &x.id == c)) {
                errors.push(format!("{}: unknown color {:?}", s.id, s.color));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(format!("battle config: {}", errors.join("; ")))
        }
    }
}
