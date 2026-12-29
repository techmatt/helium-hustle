//! The ships: which classes the credits go to, which can still be finished, and what one's strength
//! costs (docs/generalist-ships.md).

use super::*;

/// Credits piled up past what is held for each further project funded beside the first (484;
/// strategy).
const SHIP_PILE: i64 = 1500;

impl Generalist {
    /// Whether a Ships-group class can be finished by the arrival (`ship_reach`, 378): the
    /// credits it still owes within `ship_reach`% of what the timeline's earning pace brings by
    /// the arrival (its credits earned so far over its calendar days, gaps counted: timeline
    /// 1's from the reveal over days counted from 2100, so it reads low there), plus the credits
    /// on hand. Every class passes with the knob at 0, before the timeline has earned anything,
    /// or with no timeline. (A first form read the pace off the credits paid into ships: one
    /// slow start held every class shut, and the ships' pace stayed at nothing.)
    pub(super) fn ship_reachable<'v>(
        &self,
        v: &'v View,
        tday: u64,
        tleft: u64,
        earned: Fx,
    ) -> impl Fn(&hh_core::view::ProjectView) -> bool + 'v {
        let on = self.ship_reach > 0 && earned > Fx::ZERO && tday > 0;
        let budget = if on {
            // One i128 step (`mul_ratio`): earned × days left × percent overflows an i64 product.
            earned.mul_ratio(tleft as i64 * self.ship_reach, tday as i64 * 100).saturating_add(amount(v, "credits"))
        } else {
            Fx::MAX
        };
        move |x: &hh_core::view::ProjectView| !on || owed(x, "credits") <= budget
    }

    /// The ship classes paid beside the projects, first first: the shortest color's (`lead`), `ship`, and
    /// while credits pile up (`piled`) further classes. `tabled`: the
    /// table's project is open.
    pub(super) fn fleet_of<'v>(
        &self,
        v: &'v View,
        target: Option<&str>,
        ship: Option<&'v str>,
        tabled: bool,
        reach: &dyn Fn(&hh_core::view::ProjectView) -> bool,
    ) -> (Vec<&'v str>, Option<&'v str>, bool) {
        // (484: a project takes only so much a day; while credits pile up, the next classes too.)
        let mut fleet: Vec<&str> = ship.into_iter().collect();
        // (484: the lead ship first, as it takes longest: at most so much a day.)
        let lone = self.grows(v) && !tabled && !self.simple_ships;
        let best = if lone { ship_project(v, reach) } else { None };
        if let Some(id) = best {
            fleet.retain(|x| *x != id);
            fleet.insert(0, id);
        }
        // The next class: one already paid into, else the shortest color's.
        let next = |fleet: &[&str]| {
            let open = |x: &hh_core::view::ProjectView| !fleet.contains(&x.id) && reach(x);
            started_ship(v, &open).or_else(|| ship_project(v, &open))
        };
        // (While the run grows, a ship takes only what is piled up past the next purchase.)
        let piled = self.idle_credits(v, target) > Fx::from_int(SHIP_PILE);
        if lone && (!self.growing || piled) {
            let mut spare = self.idle_credits(v, target) - Fx::from_int(SHIP_PILE);
            while spare > Fx::ZERO {
                let Some(id) = next(&fleet) else { break };
                fleet.push(id);
                spare -= Fx::from_int(SHIP_PILE);
            }
        }
        if self.simple_ships && self.grows(v) && !tabled && piled {
            for _ in 0..self.beside {
                let more = next(&fleet);
                fleet.extend(more);
            }
        }
        (fleet, best, piled)
    }
}

/// A Ships-group class is open (299).
pub(super) fn ships_open(v: &View) -> bool {
    v.projects.iter().any(|x| x.group == Some("ships") && x.repeatable && x.unlocked)
}

/// A ship project's battle strength for each 1,000 of its price ([`priced`]).
pub(super) fn strength_per_1000(x: &hh_core::view::ProjectView) -> Option<Fx> {
    let strength = hh_core::battle::unit_strength(hh_core::battle::shipped(), x.id.strip_prefix("ship_")?);
    let p = priced(&x.costs);
    (p > Fx::ZERO).then(|| strength * Fx::from_int(1000) / p)
}

/// The open ship class most paid into (its costs paid at buy prices over its price), if any
/// is part paid and what it still owes can be had: each cost on hand, made, or bought by a
/// command open now (335's `ship_finish`; circuits have no buy, so a Ranger short of them
/// with no Fabricator would hold the ship's place for good).
pub(super) fn started_ship(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Option<&'static str> {
    let had = |x: &hh_core::view::ProjectView| {
        x.costs.iter().all(|(r, n)| {
            let owed = *n - x.progress.get(r).copied().unwrap_or(Fx::ZERO);
            r == "credits" || owed <= amount(v, r) || owns_maker(v, r) || buyable(v, r)
        })
    };
    v.projects
        .iter()
        .filter(|x| x.group == Some("ships") && x.repeatable && x.unlocked && super::super::fundable(x))
        .filter(|x| x.progress.values().any(|n| *n > Fx::ZERO) && had(x) && reach(x))
        .map(|x| (priced(&x.progress) * Fx::from_int(1000) / priced(&x.costs).max(Fx::ONE), x.id))
        .max_by_key(|o| o.0)
        .map(|o| o.1)
}

/// The ship type to buy (542): of the color the fleet has least of (its mix strip's), the heavy
/// if it is open and can be finished, else the light; with neither open the next color's. AEGIS
/// is the table's. The first in the strip's order on a tie. Strategy, not a rule.
///
/// `reach` (378, the `ship_reach` knob): only a type it can still finish by the arrival counts
/// as open ([`Generalist::ship_reachable`]).
pub(super) fn ship_project(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Option<&'static str> {
    use hh_core::battle::config::Size;
    let cfg = &hh_core::battle::shipped().cfg;
    let mut colors: Vec<(Fx, &str)> =
        v.fleet_mix.as_ref()?.parts.iter().filter_map(|p| Some((p.share, p.color.as_ref()?.id.as_str()))).collect();
    colors.sort_by_key(|c| c.0);
    colors.iter().find_map(|(_, color)| {
        v.projects
            .iter()
            .filter(|x| x.group == Some("ships") && x.repeatable && x.unlocked && reach(x))
            .filter_map(|x| Some((cfg.ship(x.id.strip_prefix("ship_")?)?, x.id)))
            .filter(|(s, _)| s.color.as_deref() == Some(*color))
            .max_by_key(|(s, _)| s.class.size == Size::Heavy)
            .map(|(_, id)| id)
    })
}

/// `amounts` in credits, each good at what a Buy step asks.
pub fn priced(amounts: &BTreeMap<String, Fx>) -> Fx {
    amounts.iter().fold(Fx::ZERO, |a, (r, n)| a + if r == "credits" { *n } else { *n * unit_price(r) })
}
