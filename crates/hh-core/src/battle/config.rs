//! The space battle's config (`configs/battle.json`): the field, the eight ship types and
//! the enemy's, the waves and the fleet's build rules. Every key is required (a missing one
//! is a load error, never a default) and unknown keys are refused. Spec: docs/ui/battle.md.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::fx::Fx;

/// How an ability picks its targets (all within its reach) and what it does to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    /// Up to `targets` of the nearest enemies: flak, point defense, a drone's sting.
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

/// How long humanity's fleet advances at its slowest ship's pace (338; `field.line_pace`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinePace {
    /// Until each ship is within `break_off` of its target (235, 319). Shipped.
    Always,
    /// Until the wave's first contact; then every ship at its own speed (338's arm, not
    /// shipped: its fleet came in piecemeal, the first fall about a timeline earlier).
    UntilContact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Small,
    Big,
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

/// One of humanity's ship types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipType {
    pub id: String,
    pub name: String,
    pub size: Size,
    pub hull: Fx,
    /// Distance a second.
    pub speed: Fx,
    /// Industry points to build one.
    pub cost: Fx,
    /// (319) Its worth in battle over what the strength estimate's `√(hull × fire)` reads
    /// (counters, reach, pairs and how it moves): the estimate's factor for the type,
    /// measured (docs/rules/arrival-fleets.md, *Ship costs*) so a fleet's estimate predicts its
    /// battle whatever its mix.
    pub worth: Fx,
    pub abilities: Vec<Ability>,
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
    /// (319) Turns a second it circles the ship it attacks, at its own aim offset: a
    /// drone's strafing swarm. 0: it holds its spot once in reach.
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
    /// The formation: big ships on rings from `big_ring` out, small ships from `small_ring`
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
    /// A ship with its target within this many times its longest reach breaks from the
    /// fleet's pace (235) and closes at its own speed.
    pub break_off: Fx,
    /// How long the fleet keeps that pace (338): `always` (shipped), or `until_contact`, until
    /// the wave's first contact (any of humanity's ships with an enemy within its longest
    /// reach), after which every ship closes at its own speed. 338's read: `until_contact` puts
    /// the hands-free set's first fall about a timeline earlier (the fleet comes in piecemeal).
    pub line_pace: LinePace,
    /// An enemy stops closing once its nearest target is within this share of its shortest
    /// reach (319: one with `orbit` circles at that distance instead). Each aims at its own point within that distance of the target (a seeded draw),
    /// so a swarm spreads round what it attacks instead of piling onto one spot.
    pub close_in: Fx,
    /// A wave's group at one entry spreads over a disc of radius `swarm_spacing × √count`.
    pub swarm_spacing: Fx,
    /// Big ships screen the small (235): the enemy reckons a big ship of humanity's this
    /// many times nearer than it is, both in choosing what to close on and in its nearest-first
    /// fire (flak, laser). At least 1 (1: no screen).
    pub screen: Fx,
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
    /// of the numbers shown (355: wave 1's at intel rank 0 reads 100), never a ratio. The
    /// battle never reads it.
    pub strength_scale: Fx,
    /// (327) The swarm's own strength in an arrival battle, as `warships.combat_strength` is
    /// Earth's: the game's `BattleStart::swarm_strength` is it times the intel rank's
    /// (`scouts::arrival_strength`), so it scales every wave's hull and fire and its estimate
    /// alike, and the shown ratio and odds still read the fight. Never a unit's estimate.
    pub swarm_scale: Fx,
    pub list: Vec<Wave>,
}

/// Earth's production draw (236): each new ship is drawn from the types open, type `t`
/// with weight `weight[t] / cost[t]`, so cheap ships come more often (255: no track boost;
/// each unlock still crowds out the start's pair by joining the pool).
/// Every weight is a placeholder (`placeholder` must say so).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draw {
    /// Always `true`: the weights are placeholders, labeled so in the config.
    pub placeholder: bool,
    /// Each ship type's base weight (every type keyed; 0 never draws it).
    pub weight: BTreeMap<String, Fx>,
}

/// Counters (238): each of humanity's ship types does `table[ship][enemy]` times its damage
/// to each enemy type (every pair keyed). A placeholder table (`placeholder` must say so).
/// The enemy's fire has no counters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counters {
    /// Always `true`: the table is a placeholder, labeled so in the config.
    pub placeholder: bool,
    pub table: BTreeMap<String, BTreeMap<String, Fx>>,
}

impl Counters {
    /// Ship type `ship`'s damage multiplier on enemy type `enemy` (1 for a pair not keyed,
    /// which a checked config never has).
    pub fn factor(&self, ship: &str, enemy: &str) -> Fx {
        self.table.get(ship).and_then(|m| m.get(enemy)).copied().unwrap_or(Fx::ONE)
    }
}

/// What a signature pair does (238).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairEffect {
    /// A `to` ship with a `from` ship within `reach` deals `factor` times its damage.
    Damage,
    /// A `from` ship's repair of a `to` ship within `reach` is `factor` times.
    Repair,
}

/// One signature pair (238): two of humanity's ship types that help each other. `from` is
/// a ship type; `to` a ship type, or `small` or `big` (every ship of that size).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub id: String,
    pub from: String,
    pub to: String,
    pub effect: PairEffect,
    pub reach: Fx,
    pub factor: Fx,
}

impl Pair {
    /// Whether ship type `ship` (of size `size`) is this pair's `to`.
    pub fn takes(&self, ship: &str, size: Size) -> bool {
        match self.to.as_str() {
            "small" => size == Size::Small,
            "big" => size == Size::Big,
            t => t == ship,
        }
    }
}

/// The signature pairs (238). Which pairs, their reach and factor: placeholders.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pairs {
    /// Always `true`: the pairs are placeholders, labeled so in the config.
    pub placeholder: bool,
    pub list: Vec<Pair>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleConfig {
    pub name: String,
    pub ticks_per_second: u32,
    /// `play` gives up (unfinished) after this many ticks.
    pub max_ticks: u64,
    pub field: Field,
    pub ships: Vec<ShipType>,
    pub enemies: Vec<EnemyType>,
    pub waves: Waves,
    pub warships: Warships,
    pub counters: Counters,
    pub pairs: Pairs,
}

/// Earth's warships in the game (225; 232): what its production builds from the first
/// scout on (the `scouts` module) and fights the arrival's waves with (the `arrival`
/// module). Production builds by unlocks: the `start` types, and each type an Earth Tech
/// upgrade opens (a `ship` effect), each new ship drawn by `draw`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warships {
    pub combat_strength: Fx,
    /// Calendar days each ship type takes to build (255: one per type, small ships quicker
    /// than big; every type keyed; `fleet::yard_day`). Placeholders.
    pub build_days: BTreeMap<String, u32>,
    /// The types open from the start.
    pub start: Vec<String>,
    pub draw: Draw,
}

impl BattleConfig {
    /// Parses and checks a battle config.
    pub fn from_json(json: &str) -> Result<BattleConfig, String> {
        let c: BattleConfig = serde_json::from_str(json).map_err(|e| format!("battle config: {e}"))?;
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
            ("break_off", f.break_off),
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
        if f.screen < Fx::ONE {
            errors.push("field.screen: must be at least 1".into());
        }
        // The fleet closes at its slowest ship's pace (235): a ship that can't move would hold
        // every mixed fleet still.
        for s in self.ships.iter().filter(|s| s.speed <= Fx::ZERO) {
            errors.push(format!("{}: a ship's speed must be positive", s.id));
        }
        let bodies = self
            .ships
            .iter()
            .map(|s| (&s.id, s.hull, s.speed))
            .chain(self.enemies.iter().map(|e| (&e.id, e.hull, e.speed)));
        for (id, hull, speed) in bodies {
            if hull <= Fx::ZERO || speed.is_negative() {
                errors.push(format!("{id}: hull must be positive and speed not negative"));
            }
        }
        // The calendar's production buys ships until its points run short (225).
        for s in self.ships.iter().filter(|s| s.cost <= Fx::ZERO || s.worth <= Fx::ZERO) {
            errors.push(format!("{}: cost and worth must be positive", s.id));
        }
        let abilities =
            self.ships.iter().map(|s| (&s.id, &s.abilities)).chain(self.enemies.iter().map(|e| (&e.id, &e.abilities)));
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
        let draw = &self.warships.draw;
        if !draw.placeholder {
            errors.push("warships.draw.placeholder: the draw's weights are placeholders (true)".into());
        }
        if draw.weight.keys().any(|t| self.ship(t).is_none()) {
            errors.push("warships.draw.weight: names an unknown ship type".into());
        }
        if self.ships.iter().any(|s| !draw.weight.contains_key(&s.id)) || draw.weight.values().any(|w| *w < Fx::ZERO) {
            errors.push("warships.draw.weight: every ship type, each at least zero".into());
        }
        if self.warships.start.iter().all(|t| draw.weight.get(t).is_none_or(|w| *w <= Fx::ZERO)) {
            errors.push("warships.draw.weight: a start type needs a weight above zero".into());
        }
        if self.ships.iter().any(|s| s.cost <= Fx::ZERO) {
            errors.push("ships: every cost above zero".into());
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
        if self.warships.combat_strength <= Fx::ZERO {
            errors.push("warships.combat_strength: must be positive".into());
        }
        let bd = &self.warships.build_days;
        if bd.len() != self.ships.len() || self.ships.iter().any(|s| bd.get(&s.id).is_none_or(|d| *d == 0)) {
            errors.push("warships.build_days: every ship type keyed once, each positive".into());
        }
        let co = &self.counters;
        if !co.placeholder {
            errors.push("counters.placeholder: the counter table is a placeholder (true)".into());
        }
        let keyed = co.table.len() == self.ships.len()
            && self.ships.iter().all(|s| {
                co.table.get(&s.id).is_some_and(|m| {
                    m.len() == self.enemies.len()
                        && self.enemies.iter().all(|e| m.get(&e.id).is_some_and(|f| *f >= Fx::ZERO))
                })
            });
        if !keyed {
            errors
                .push("counters.table: every ship type, each keying every enemy type once, each at least zero".into());
        }
        if !self.pairs.placeholder {
            errors.push("pairs.placeholder: the pairs are placeholders (true)".into());
        }
        let mut pair_ids = std::collections::BTreeSet::new();
        for p in &self.pairs.list {
            if !pair_ids.insert(&p.id) {
                errors.push(format!("pair {:?} appears twice", p.id));
            }
            if self.ship(&p.from).is_none() || (self.ship(&p.to).is_none() && p.to != "small" && p.to != "big") {
                errors.push(format!("pair {:?}: from a ship type, to a ship type, small or big", p.id));
            }
            if p.effect == PairEffect::Repair
                && self.ship(&p.from).is_some_and(|s| !s.abilities.iter().any(|a| a.kind == AbilityKind::Repair))
            {
                errors.push(format!("pair {:?}: a repair pair's from ship repairs", p.id));
            }
            if p.reach < Fx::ZERO || p.factor < Fx::ZERO {
                errors.push(format!("pair {:?}: reach and factor at least zero", p.id));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(format!("battle config: {}", errors.join("; ")))
        }
    }
}
