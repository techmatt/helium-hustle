//! The ships: which classes the credits go to, which can still be finished, and what one's strength
//! costs (docs/generalist-ships.md).

use super::*;

/// Credits piled up past what is held for each further project funded beside the first (484;
/// strategy).
const SHIP_PILE: i64 = 1500;

impl Generalist {
    /// Whether a Ships-group class can be finished by the arrival (`ship_reach`, 378): the
    /// credits it still owes within `ship_reach`% of what the timeline's earning pace brings by
    /// the arrival (its credits earned so far over the days it has run, gaps counted), plus the credits
    /// on hand. Every class passes with the knob at 0, before the timeline has earned anything,
    /// or with no timeline. (A first form read the pace off the credits paid into ships: one
    /// slow start held every class shut, and the ships' pace stayed at nothing.) A class with no
    /// credits paid yet asks the same of each good: that what it costs past what is on hand comes in that share of the days left,
    /// from what the base makes of it past what it eats and the one a day a processor buys. (The launches' fuel and the
    /// gaps aren't counted: the percent leaves room for them.) (657: casual paid all of a
    /// Cutter's credits in most timelines and never its propellant).
    pub(super) fn ship_reachable<'v>(
        &self,
        v: &'v View,
        cal: Calendar,
        earned: Fx,
    ) -> impl Fn(&hh_core::view::ProjectView) -> bool + 'v {
        let on = self.ship_reach > 0 && earned > Fx::ZERO && cal.ran > 0;
        let budget = if on {
            // One i128 step (`mul_ratio`): earned × days left × percent overflows an i64 product.
            earned
                .mul_ratio(cal.left as i64 * self.ship_reach, cal.ran as i64 * 100)
                .saturating_add(amount(v, "credits"))
        } else {
            Fx::MAX
        };
        let days = Fx::from_int(cal.left as i64).mul_ratio(self.ship_reach, 100);
        let flows = flows(v);
        let comes = move |r: &str, owes: Fx| {
            // (A maker idle on a full store too: the ship makes room.)
            let made = v.buildings.iter().filter_map(|b| b.produces.get(r).map(|q| q.mul_int(i64::from(b.owned))));
            let spare = made.fold(Fx::ZERO, |a, q| a + q) - flows.get(r).map_or(Fx::ZERO, |f| f.1);
            let bought = if buyable(v, r) { Fx::ONE } else { Fx::ZERO };
            owes <= amount(v, r) + (spare.max(Fx::ZERO) + bought) * days
        };
        move |x: &hh_core::view::ProjectView| {
            // (By credits: excess production flows into every open class on its own.)
            let credits_begun = x.progress.get("credits").is_some_and(|n| *n > Fx::ZERO);
            let goods = || x.costs.keys().all(|r| r == "credits" || comes(r, owed(x, r)));
            !on || (owed(x, "credits") <= budget && (credits_begun || goods()))
        }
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
        let lone = Self::act2(v) && !tabled && !self.simple_ships;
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
        if self.simple_ships && Self::act2(v) && !tabled && piled {
            for _ in 0..self.beside {
                let more = next(&fleet);
                fleet.extend(more);
            }
        }
        (fleet, best, piled)
    }
}

/// A Ships-group class open now (AEGIS, which doesn't repeat, is none).
pub(super) fn open_class(x: &hh_core::view::ProjectView) -> bool {
    x.group == Some("ships") && x.repeatable && x.unlocked
}

/// A Ships-group class is open (299).
pub(super) fn ships_open(v: &View) -> bool {
    v.projects.iter().any(open_class)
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
    v.projects
        .iter()
        .filter(|x| open_class(x) && super::super::fundable(x))
        .filter(|x| paid_into(x) && obtainable(v, x) && reach(x))
        .map(|x| (priced(&x.progress) * Fx::from_int(1000) / priced(&x.costs).max(Fx::ONE), x.id))
        .max_by_key(|o| o.0)
        .map(|o| o.1)
}

/// The ship type to buy (542): of the color the fleet is weakest in (its mix strip's), the heavy
/// if it is open and can be finished, else the light; with neither open the next color's. AEGIS
/// is the table's. The first in the strip's order on a tie. Strategy, not a rule.
///
/// `reach` (378, the `ship_reach` knob): only a type it can still finish by the arrival counts
/// as open ([`Generalist::ship_reachable`]).
pub(super) fn ship_project(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Option<&'static str> {
    use hh_core::battle::config::Size;
    let cfg = &hh_core::battle::shipped().cfg;
    let mut colors: Vec<(Fx, &str)> =
        v.fleet_mix.as_ref()?.parts.iter().map(|p| (p.strength, p.color.id.as_str())).collect();
    colors.sort_by_key(|c| c.0);
    colors.iter().find_map(|(_, color)| {
        v.projects
            .iter()
            .filter(|x| open_class(x) && reach(x))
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
