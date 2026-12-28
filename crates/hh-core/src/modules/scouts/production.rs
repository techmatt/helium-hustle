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
/// fill; nothing with no timeline.
pub fn output_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    points_per_year(r, g) * fill(r, &t.swarm)
}

/// Earth production's ship points a year now, before concern (255): its calendar curve
/// (`production_before_levels`) times the level multipliers, `earth_production_mult`
/// (its sources: docs/rules/production.md), at once. 0 with no timeline.
pub fn points_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    production_before_levels(r, &t.swarm, t.day) * crate::modifiers::modifier(r, g, LAUNCH_KEY)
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
/// launches `L` (a pad's or the Mass Driver's, each weighted by how full it was: `shipments::record_launch`),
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
/// held `warship_strength_mult` sources (today the Aerospace track's lever alone), mirroring intel's on the swarm.
pub fn ship_tech(r: &Rules, g: &GameState) -> Fx {
    crate::modifiers::modifier(r, g, "warship_strength_mult")
}

/// Earth's production-side levers now (278, the battle summary's): the alert level's fill;
/// shipyard output's level multiplier and its most (Earth Tech's headroom on it, and the
/// launches' factor at its most); ship tech and its most. `None` with no timeline.
pub fn levers(r: &Rules, g: &GameState) -> Option<crate::state::FightLevers> {
    let t = g.saga.timeline.as_ref()?;
    let shipyard = crate::modifiers::modifier(r, g, LAUNCH_KEY);
    // Before Feed the Yards (299) launches give nothing, and their headroom isn't shown.
    let launches =
        if launches_count(g) { (Fx::ONE + r.p.scouts.launch_bonus_max) / launch_factor(r, g) } else { Fx::ONE };
    let ship_tech = ship_tech(r, g);
    Some(crate::state::FightLevers {
        alert_fill: fill(r, &t.swarm).min(Fx::ONE),
        shipyard,
        shipyard_most: shipyard * crate::modules::earth_tech::headroom(g, LAUNCH_KEY) * launches.max(Fx::ONE),
        ship_tech,
        ship_tech_most: ship_tech * crate::modules::earth_tech::headroom(g, "warship_strength_mult"),
        day: Some(fight_day(r, g, &t.swarm)),
    })
}

/// What stands behind Earth's fleet today (528, the battle summary's).
fn fight_day(r: &Rules, g: &GameState, sw: &Swarm) -> crate::state::FightDay {
    use crate::modules::{career, cortex, earth_tech, economy, projects};
    let parts = |key: &str| -> Vec<(String, Fx)> {
        crate::modifiers::modifier_sources(r, g, key).into_iter().map(|(s, x)| (s.label(), x)).collect()
    };
    let content = crate::content::content();
    let jammer_met = content.project(JAMMER_PROJECT).is_some_and(|p| projects::unlocked(r, g, p))
        || g.saga.earth_tech.seen.contains_key(JAMMER_TECH);
    crate::state::FightDay {
        ship_tech_parts: parts("warship_strength_mult"),
        shipyard_parts: parts(LAUNCH_KEY),
        points_per_year: points_per_year(r, g),
        concern: sw.concern,
        made: sw.made,
        made_full: sw.made_full,
        per_point: strength_per_point(&earth_tech::open_ships(g)),
        credits: g.amount(economy::CREDITS),
        cheapest_ship: content
            .projects
            .iter()
            .filter(|p| p.is_ship() && projects::unlocked(r, g, p))
            .map(|p| projects::cost(r, g, p, economy::CREDITS))
            .min(),
        jammer: jammer_met && !career::flag_set(g, JAMMER_FLAG),
        vigilance: cortex::unlocked(g)
            && !crate::modifiers::modifier_sources(r, g, "intel_growth_mult")
                .iter()
                .any(|(s, _)| matches!(s, crate::modifiers::Source::Cortex(_))),
    }
}

/// The project that builds the Swarm Jammer, and the Earth Tech row that opens it.
const JAMMER_PROJECT: &str = "swarm_jammer";
const JAMMER_TECH: &str = "swarm_jammer_design";

/// Fleet strength (before combat strength and the mix) a ship point buys from the yards on
/// average (528): the `open` types' strength over their cost, each an equal part of the points
/// (`fleet::next_type`). 0 with no type open.
pub fn strength_per_point(open: &[String]) -> Fx {
    let rules = battle::shipped();
    let each = |id: &String| rules.cfg.ship(id).map(|s| battle::unit_strength(rules, id) / s.class.cost);
    let rates: Vec<Fx> = open.iter().filter_map(each).collect();
    if rates.is_empty() {
        return Fx::ZERO;
    }
    rates.iter().copied().sum::<Fx>().mul_ratio(1, rates.len() as i64)
}

/// Human ships' combat strength now: the battle config's `combat_strength` times ship tech.
pub fn combat_strength(r: &Rules, g: &GameState) -> Fx {
    battle::shipped().cfg.warships.combat_strength * ship_tech(r, g)
}

/// Earth's fleet strength estimate now (258; docs/rules/arrival.md, *Fleet strength*): each
/// warship's [`battle::unit_strength`] at the hull it has now ([`strength_at_hull`]: times √
/// of its hull share, as a battle summary counts a fleet going in; 348, one estimate for the
/// rules and the Space screen alike), summed, times its mix (542, [`battle::Mix`]) and the
/// combat strength; 0 with no timeline. Repair is ignored: an estimate.
pub fn fleet_strength(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    ships_mix(&t.swarm.ships).strength(battle::shipped()) * combat_strength(r, g)
}

/// `ships` by color, each at the hull it has now, before the combat strength.
pub fn ships_mix<'a>(ships: impl IntoIterator<Item = &'a crate::state::Warship>) -> battle::Mix {
    let rules = battle::shipped();
    let mut m = battle::Mix::new(rules);
    for w in ships {
        let full = crate::modules::arrival::full_hull(&w.kind);
        m.add(rules, &w.kind, strength_at_hull(rules, &w.kind, w.hull, full));
    }
    m
}

/// A fought wave's fleet going in, as [`fleet_strength`] counts it: each ship at the hull it
/// began with ([`start_mix`]), its mix counted, times the start's combat strength. The battle
/// summary's Earth strength is this figure (430: one function for both).
pub fn start_strength(s: &battle::BattleStart) -> Fx {
    start_mix(s).strength(battle::shipped()) * s.combat_strength
}

/// A fought wave's ships going in by color, before the combat strength: each one's
/// [`strength_at_hull`] at the hull it began with (none recorded: full).
pub fn start_mix(s: &battle::BattleStart) -> battle::Mix {
    let rules = battle::shipped();
    let mut m = battle::Mix::new(rules);
    for (i, kind) in s.ships.iter().enumerate() {
        let full = battle::full_hull(rules, kind, s.combat_strength);
        m.add(rules, kind, strength_at_hull(rules, kind, s.hull.get(i).copied().unwrap_or(full), full));
    }
    m
}

/// A ship's [`battle::unit_strength`] at `hull` of its `full` hull: times √ of its hull
/// share, the share held to 0-1 (1 with no full hull). The one home of that weighting
/// (345): the battle summary's fleet going in and [`fleet_strength`] both use it.
pub fn strength_at_hull(rules: &battle::Rules, kind: &str, hull: Fx, full: Fx) -> Fx {
    let q = if full > Fx::ZERO { (hull / full).min(Fx::ONE).max(Fx::ZERO) } else { Fx::ONE };
    battle::unit_strength(rules, kind) * q.root()
}
