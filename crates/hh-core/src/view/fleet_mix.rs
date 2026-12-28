//! Earth's fleet by color (542; docs/rules/arrival-fleets.md, *The mix*): the strip on the
//! Projects and Space screens, and what a ship's card says of its color. Display only: the mix
//! is `battle::Mix`'s, the next ship the yards' own (`battle::fleet::next_type`).

use serde::Serialize;

use crate::battle::{self, Mix, Size};
use crate::content::{content, Project, ProjectReward};
use crate::fx::Fx;
use crate::modules::{earth_tech, projects, scouts};
use crate::rules::Rules;
use crate::state::GameState;

/// A color: its Earth Tech track's id and name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ColorView {
    pub id: String,
    pub name: String,
}

/// The fleet's mix: Earth's ships, those its yards are building, and the player's.
#[derive(Debug, Clone, Serialize)]
pub struct FleetMixView {
    /// What the mix leaves of the fleet's strength (1: an even mix, or no fleet).
    pub factor: Fx,
    /// The percent a color falls short of an even part for each 1% of strength lost.
    pub step: Fx,
    /// The part of a colorless ship's strength that counts toward the colors, split evenly.
    pub neutral_fill: Fx,
    /// Each color, in the config's order, then the colorless ships (none with no such ship).
    pub parts: Vec<MixPartView>,
    /// The colors with the least part; empty for an even fleet, for no fleet and when every color
    /// has as much.
    pub short: Vec<ColorView>,
    /// What Earth's yards build next.
    pub next_ship: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MixPartView {
    /// `None`: the colorless ships.
    pub color: Option<ColorView>,
    /// Its part of the fleet's strength (0 to 1), and its strength, Earth's and the player's.
    pub share: Fx,
    pub earth: Fx,
    pub yours: Fx,
}

/// What a Ships-group card says of its ship.
#[derive(Debug, Clone, Serialize)]
pub struct ShipCardView {
    pub kind: String,
    /// `light` or `heavy`.
    pub size: &'static str,
    /// Before the combat strength and the mix.
    pub strength: Fx,
    pub color: Option<ColorView>,
    /// The swarm types it beats and is weak to, by name (none for a colorless ship).
    pub strong: Option<String>,
    pub weak: Option<String>,
    /// Its damage to the first and to the second (1: normal).
    pub strong_damage: Fx,
    pub weak_damage: Fx,
}

fn color(id: &str) -> ColorView {
    let name = content().earth_tech_track(id).map_or_else(|| id.to_string(), |t| t.name.clone());
    ColorView { id: id.to_string(), name }
}

/// The color that beats enemy type `enemy`.
pub(super) fn beats(enemy: &str) -> Option<ColorView> {
    battle::shipped().cfg.colors.list.iter().find(|c| c.strong == enemy).map(|c| color(&c.id))
}

/// The colors `mix` has the least of: none when the mix is even, or every color has as much.
pub(super) fn short(mix: &Mix) -> Vec<ColorView> {
    let rules = battle::shipped();
    let least = mix.color.iter().min().copied().unwrap_or(Fx::ZERO);
    if mix.factor(rules) >= Fx::ONE || mix.color.iter().all(|c| *c == least) {
        return Vec::new();
    }
    let list = rules.cfg.colors.list.iter().zip(&mix.color);
    list.filter(|(_, x)| **x == least).map(|(c, _)| color(&c.id)).collect()
}

/// Once the Ships group is open or the career's first scout has come, while a timeline runs.
pub fn build(r: &Rules, g: &GameState) -> Option<FleetMixView> {
    let t = g.saga.timeline.as_ref()?;
    if !g.career.flags.contains(scouts::SEEN_FLAG) && !projects::ships_open(r, g) {
        return None;
    }
    let rules = battle::shipped();
    let mut earth = scouts::ships_mix(t.swarm.ships.iter().filter(|w| !w.yours));
    let yours = scouts::ships_mix(t.swarm.ships.iter().filter(|w| w.yours));
    for k in &t.swarm.building {
        earth.add(rules, &k.kind, battle::unit_strength(rules, &k.kind));
    }
    let all = Mix {
        color: earth.color.iter().zip(&yours.color).map(|(a, b)| *a + *b).collect(),
        neutral: earth.neutral + yours.neutral,
    };
    let total = all.total();
    let combat = scouts::combat_strength(r, g);
    let part = |color: Option<ColorView>, e: Fx, y: Fx| MixPartView {
        color,
        share: if total > Fx::ZERO { (e + y) / total } else { Fx::ZERO },
        earth: e * combat,
        yours: y * combat,
    };
    let mut parts: Vec<MixPartView> = rules
        .cfg
        .colors
        .list
        .iter()
        .enumerate()
        .map(|(i, c)| part(Some(color(&c.id)), earth.color[i], yours.color[i]))
        .collect();
    if all.neutral > Fx::ZERO {
        parts.push(part(None, earth.neutral, yours.neutral));
    }
    Some(FleetMixView {
        factor: all.factor(rules),
        step: if rules.cfg.colors.mix_cost > Fx::ZERO { Fx::ONE / rules.cfg.colors.mix_cost } else { Fx::ZERO },
        neutral_fill: rules.cfg.colors.neutral_fill,
        parts,
        short: short(&all),
        next_ship: battle::fleet::next_type(&earth_tech::open_ships(g), &t.swarm.spent).cloned(),
    })
}

/// A Ships-group row's ship.
pub(super) fn card(p: &Project) -> Option<ShipCardView> {
    let rules = battle::shipped();
    let kind = p.rewards.iter().find_map(|w| if let ProjectReward::Ship { ship } = w { Some(ship) } else { None })?;
    let s = rules.cfg.ship(kind)?;
    let c = rules.cfg.colors.list.iter().find(|c| Some(&c.id) == s.color.as_ref());
    let enemy = |id: &str| rules.cfg.enemy(id).map(|e| e.name.clone());
    Some(ShipCardView {
        kind: kind.clone(),
        size: match s.class.size {
            Size::Light => "light",
            Size::Heavy => "heavy",
        },
        strength: battle::unit_strength(rules, kind),
        color: c.map(|c| color(&c.id)),
        strong: c.and_then(|c| enemy(&c.strong)),
        weak: c.and_then(|c| enemy(&c.weak)),
        strong_damage: rules.cfg.colors.strong_damage,
        weak_damage: rules.cfg.colors.weak_damage,
    })
}
