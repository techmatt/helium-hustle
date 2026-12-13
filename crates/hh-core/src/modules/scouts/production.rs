//! Earth's production side (docs/rules/production.md): shipyard output's calendar curve
//! and level multipliers, the launches' factor, ship tech, combat strength and the fleet
//! strength estimate. Split from `scouts.rs` (the swarm's scouts, intel and the alert level),
//! whose names it shares.

use super::*;

/// Calendar day `day` as years since the calendar's start (`timeline.start_year`).
pub(super) use crate::modules::timeline::years;

/// Earth production a year on calendar day `day` before its level multipliers (255): the
/// figure set on the timeline's first day (`sw.production_day`), plus `production_growth` a
/// year since then.
pub fn production_before_levels(r: &Rules, sw: &Swarm, day: u64) -> Fx {
    let since = years(r, day.saturating_sub(sw.production_day));
    sw.production.saturating_add(r.p.scouts.production_growth * since)
}

/// A term of Earth production a year, for the Space screen's breakdown (250; split from the
/// concern's terms in 345): `production_terms` gives both.
#[derive(Debug, Clone, PartialEq)]
pub enum ProductionTerm {
    /// Earth's base production.
    Base,
    /// Earth production's growth since the calendar's start (255) over these calendar years.
    Growth(Fx),
}

/// The terms of Earth production a year on day `day` before its level multipliers: the base
/// and the growth over the calendar years since the calendar's start.
pub fn production_terms(r: &Rules, sw: &Swarm, day: u64) -> Vec<(ProductionTerm, Fx)> {
    let p = &r.p.scouts;
    let growth = production_before_levels(r, sw, day) - p.production_base;
    vec![(ProductionTerm::Base, p.production_base), (ProductionTerm::Growth(years(r, day)), growth)]
}

/// Earth's warship output a year now: Earth production (`points_per_year`) times the bar's
/// fill; nothing before the bar appears.
pub fn output_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    if t.swarm.concern_since.is_none() {
        return Fx::ZERO;
    }
    points_per_year(r, g) * fill(r, &t.swarm)
}

/// Earth production's ship points a year now, before concern (255): its calendar curve
/// (`production_before_levels`) times the level multipliers, `earth_production_mult` (248:
/// Industry's capstone), at once. 0 with no timeline.
pub fn points_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    production_before_levels(r, &t.swarm, t.day) * crate::modifiers::modifier(r, g, "earth_production_mult")
}

/// The modifier key the launches' factor joins (270): Earth production's level multipliers.
pub const LAUNCH_KEY: &str = "earth_production_mult";

/// The career flag Feed the Yards' completion sets (299): until then launches give shipyard
/// output nothing, and the Space screen hides the launches' line.
pub const LAUNCH_BONUS_FLAG: &str = "yards_fed";

/// Launches raise shipyard output (299): Feed the Yards is done, for good.
pub fn launches_count(g: &GameState) -> bool {
    g.career.flags.contains(LAUNCH_BONUS_FLAG)
}

/// Shipments build Earth's industry (270): Earth production's factor from this timeline's
/// launches `L` (each weighted by how full its pad was: `shipments::launch`),
/// `1 + launch_bonus_max × L / (L + launch_bonus_half)`. A source of `earth_production_mult`
/// (`modifiers::Source::Launches`); 1 with no timeline. Payouts, demand and Promote don't
/// touch it.
pub fn launch_factor(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ONE };
    if !launches_count(g) {
        return Fx::ONE;
    }
    let p = &r.p.scouts;
    let l = t.launches;
    if l <= Fx::ZERO {
        return Fx::ONE;
    }
    Fx::ONE + p.launch_bonus_max * (l / (l + p.launch_bonus_half))
}

/// Earth ship tech (250): the multiplier on human ships' hull and fire, the product of the
/// held `warship_strength_mult` sources (Aerospace track rows, its passive), mirroring intel's on the swarm.
pub fn ship_tech(r: &Rules, g: &GameState) -> Fx {
    crate::modifiers::modifier(r, g, "warship_strength_mult")
}

/// Earth's production-side levers now (278, the battle summary's): the alert level's fill;
/// shipyard output's level multiplier and its most (Earth Tech's headroom on it, and the
/// launches' factor at its most); ship tech and its most. `None` with no timeline.
pub fn levers(r: &Rules, g: &GameState) -> Option<crate::state::FightLevers> {
    let t = g.saga.timeline.as_ref()?;
    let shipyard = crate::modifiers::modifier(r, g, "earth_production_mult");
    // Before Feed the Yards (299) launches give nothing, and their headroom isn't shown.
    let launches =
        if launches_count(g) { (Fx::ONE + r.p.scouts.launch_bonus_max) / launch_factor(r, g) } else { Fx::ONE };
    let ship_tech = ship_tech(r, g);
    Some(crate::state::FightLevers {
        alert_fill: fill(r, &t.swarm).min(Fx::ONE),
        shipyard,
        shipyard_most: shipyard
            * crate::modules::earth_tech::headroom(g, "earth_production_mult")
            * launches.max(Fx::ONE),
        ship_tech,
        ship_tech_most: ship_tech * crate::modules::earth_tech::headroom(g, "warship_strength_mult"),
    })
}

/// Human ships' combat strength now: the battle config's `combat_strength` times ship tech.
pub fn combat_strength(r: &Rules, g: &GameState) -> Fx {
    battle::shipped().cfg.warships.combat_strength * ship_tech(r, g)
}

/// Earth's fleet strength estimate now (258; docs/rules/arrival.md, *Fleet strength*): each
/// warship's [`battle::unit_strength`], summed, times the combat strength; 0 with no
/// timeline. Counters, pairs, repair and hull lost are ignored: an estimate.
pub fn fleet_strength(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    strength_of(t.swarm.ships.iter().map(|w| w.kind.as_str()), combat_strength(r, g))
}

/// Display only (344; the Space view's matchup): [`fleet_strength`] with each ship counted
/// at the hull it has now, its strength times √ of its hull share, as a battle summary counts
/// a fleet going in (`view::battle_summary`). No rule reads it.
pub fn fleet_strength_now(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let rules = battle::shipped();
    let sum = t.swarm.ships.iter().fold(Fx::ZERO, |s, w| {
        s + strength_at_hull(rules, &w.kind, w.hull, crate::modules::arrival::full_hull(&w.kind))
    });
    sum * combat_strength(r, g)
}

/// A ship's [`battle::unit_strength`] at `hull` of its `full` hull: times √ of its hull
/// share, the share held to 0-1 (1 with no full hull). The one home of that weighting
/// (345): the battle summary's fleet going in and [`fleet_strength_now`] both use it.
pub fn strength_at_hull(rules: &battle::Rules, kind: &str, hull: Fx, full: Fx) -> Fx {
    let q = if full > Fx::ZERO { (hull / full).min(Fx::ONE).max(Fx::ZERO) } else { Fx::ONE };
    battle::unit_strength(rules, kind) * q.root()
}

/// The estimate for ships of these types at combat strength `cs`: their unit strengths
/// summed, times `cs`, unrounded (281: the rescaled estimate's numbers are small; one home
/// for [`fleet_strength`] and a fought wave's).
pub fn strength_of<'a>(kinds: impl IntoIterator<Item = &'a str>, cs: Fx) -> Fx {
    let rules = battle::shipped();
    // A fleet runs in kinds: the last kind's strength is reused (305).
    let mut last: Option<(&str, Fx)> = None;
    let sum = kinds.into_iter().fold(Fx::ZERO, |s, k| {
        let u = match last {
            Some((id, u)) if id == k => u,
            _ => battle::unit_strength(rules, k),
        };
        last = Some((k, u));
        s + u
    });
    sum * cs
}
