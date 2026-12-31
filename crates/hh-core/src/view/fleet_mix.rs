//! Earth's fleet by color (542, 555; docs/rules/arrival-fleets.md, *Strength by color*): the strip on the
//! Projects and Space screens, and what a ship's card says of its color. Display only: the strengths
//! are `battle::Mix`'s, the next ship the yards' own (`battle::fleet::next_type`).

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

/// A fleet's strength in one color (`battle::Mix::colors`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ColorStrength {
    pub color: ColorView,
    pub strength: Fx,
}

/// The fleet by color: Earth's ships, those its yards are building, and the player's.
#[derive(Debug, Clone, Serialize)]
pub struct FleetMixView {
    /// The strength its colors combine to (0: no ship).
    pub strength: Fx,
    /// Ships Earth's yards are building, counted in it.
    pub building: u32,
    /// (602) The Ships group is open, so the player's part of a color is worth telling.
    pub own_open: bool,
    /// Each color, in the config's order.
    pub parts: Vec<MixPartView>,
    /// A ship of no color (Picket, AEGIS) is in the fleet, and what one adds to each color, over
    /// its own strength.
    pub plain: bool,
    pub neutral_strength: Fx,
    /// The colors with the least strength; empty for an even fleet, for no fleet and when every
    /// color has as much.
    pub short: Vec<ColorView>,
    /// What Earth's yards build next.
    pub next_ship: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MixPartView {
    pub color: ColorView,
    /// The fleet's strength in it, and Earth's ships' and the player's parts of that.
    pub strength: Fx,
    pub earth: Fx,
    pub yours: Fx,
}

/// What a Ships-group card says of its ship.
#[derive(Debug, Clone, Serialize)]
pub struct ShipCardView {
    /// `light` or `heavy`.
    pub size: &'static str,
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

/// `mix`'s strength in each color, at combat strength `combat`.
pub(super) fn color_strengths(mix: &Mix, combat: Fx) -> Vec<ColorStrength> {
    let rules = battle::shipped();
    let list = rules.cfg.colors.list.iter().zip(mix.colors(rules));
    list.map(|(c, x)| ColorStrength { color: color(&c.id), strength: x * combat }).collect()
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
    let own_open = projects::ships_open(r, g);
    if !g.career.flags.contains(scouts::SEEN_FLAG) && !own_open {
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
    let combat = scouts::combat_strength(r, g);
    let (each, ours) = (color_strengths(&earth, combat), color_strengths(&yours, combat));
    let parts = each
        .into_iter()
        .zip(ours)
        .map(|(e, y)| MixPartView {
            color: e.color,
            strength: e.strength + y.strength,
            earth: e.strength,
            yours: y.strength,
        })
        .collect();
    Some(FleetMixView {
        strength: all.strength(rules) * combat,
        building: t.swarm.building.len() as u32,
        own_open,
        parts,
        plain: all.neutral > Fx::ZERO,
        neutral_strength: rules.cfg.colors.neutral_strength,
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
        size: match s.class.size {
            Size::Light => "light",
            Size::Heavy => "heavy",
        },
        color: c.map(|c| color(&c.id)),
        strong: c.and_then(|c| enemy(&c.strong)),
        weak: c.and_then(|c| enemy(&c.weak)),
        strong_damage: rules.cfg.colors.strong_damage,
        weak_damage: rules.cfg.colors.weak_damage,
    })
}
