//! What a ship class, and a project that raises Earth's research, are worth to the fleet, and which
//! class the credits go to (docs/generalist-ships.md).

use super::*;

/// A ship project's battle strength for each 1,000 of its price ([`priced`]).
pub(super) fn strength_per_1000(x: &hh_core::view::ProjectView) -> Option<Fx> {
    let strength = hh_core::battle::unit_strength(hh_core::battle::shipped(), x.id.strip_prefix("ship_")?);
    let p = priced(&x.costs);
    (p > Fx::ZERO).then(|| strength * Fx::from_int(1000) / p)
}

/// The open ship class most paid into (its costs paid at buy prices over its price), if any
/// is part paid and what it still owes can be had: each cost on hand, made, or bought by a
/// command open now (335's `ship_finish`; circuits have no buy, so a Carrier short of them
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

/// The Earth Tech a day the player's ticks direct (447, the `fringe_years` knob): Focus's pool now
/// (its share of all Earth makes on its own), plus what was sent a day, this timeline's so far
/// or the last one's, whichever is more (a timeline's first days have sent nothing yet). Both
/// are over days from 2100, so what timeline 1 sent, from the reveal on, reads a fifth low.
pub(super) fn directed_a_day(r: &Rules, g: &hh_core::GameState) -> Fx {
    use hh_core::modules::earth_tech as et;
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let focus = et::focus_now(r, g);
    let earth = et::passive_split(r, g, et::Focus::NONE).iter().fold(Fx::ZERO, |a, x| a + x.1);
    let a_day = |made: Fx, days: u64| made.mul_ratio(1, days.max(1) as i64);
    // (Over at least a tenth of the calendar, so one early burst doesn't read as a pace.)
    let now = a_day(t.earth_tech_made, t.day.max(t.arrival / 10));
    let last = g.saga.history.last().map_or(Fx::ZERO, |h| a_day(h.earth_tech_made, t.arrival));
    earth * focus.share * focus.mult + now.max(last)
}

/// Battle strength (before the display scale, `waves.strength_scale`: √(hull × fire)) a row on a
/// ticked track is worth to the fleet when it comes at a
/// timeline's start (448; strategy): 444 took about 13 rows from the two tracks skilled ticks
/// and about 1,950 from its fleet (447's fresh read).
const ROW_STRENGTH: i64 = 150;

/// What one more completion of project `id` that adds Earth Tech, `wait` days on, is worth to the fleet, as battle strength (448;
/// strategy): its [`grant_points`] in rows, at [`ROW_STRENGTH`] × the share of the calendar left
/// (a row late in a timeline has few years to build ships in). 0 with no timeline.
pub(super) fn grant_strength(r: &Rules, g: &hh_core::GameState, id: &str, wait: Fx) -> Fx {
    let row = hh_core::modules::earth_tech::threshold(r, 1);
    let Some(t) = g.saga.timeline.as_ref().filter(|_| row > Fx::ZERO) else { return Fx::ZERO };
    let left = (t.arrival.saturating_sub(t.day) as i64 - wait.floor_int()).max(0);
    let a_row = hh_core::battle::shipped().cfg.waves.strength_scale.mul_int(ROW_STRENGTH);
    (grant_points(r, g, id, left) / row * a_row).mul_ratio(left, t.arrival.max(1) as i64)
}

/// The points one more completion of project `id` adds to the tracks by the arrival (448;
/// strategy): a day's on the ticked tracks, those on the others at half (both its own research
/// and what its Focus moves over, × a Theorem's part), over `left` days. 0 with no
/// timeline.
fn grant_points(r: &Rules, g: &hh_core::GameState, id: &str, left: i64) -> Fx {
    use hh_core::modules::earth_tech as et;
    let (Some(_), Some(p)) = (g.saga.timeline.as_ref(), content().project(id)) else { return Fx::ZERO };
    let (mut own, mut share, mut direct) = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
    for reward in &p.rewards {
        match reward {
            ProjectReward::EarthResearchPerDay { amount } => own += *amount,
            ProjectReward::FocusAdd { amount } => share += *amount,
            ProjectReward::EarthTechPerDay { track, amount } => {
                let on = et::checked(r, g).contains(&track.as_str());
                direct += if on { *amount } else { amount.mul_ratio(1, 2) };
            }
            _ => {}
        }
    }
    let focus = et::focus_now(r, g);
    let (grow, ticked) = (et::passive_tracks(r, g), et::checked(r, g));
    let n = (grow.len() as i64).max(1);
    let k = grow.iter().filter(|t| ticked.contains(t)).count() as i64;
    // Points a day, the unticked tracks' at half, with Earth making `e` and Focus's share `s`.
    let day = |e: Fx, s: Fx| {
        if ticked.is_empty() {
            return e;
        }
        let s = s.min(Fx::ONE);
        let kept = e * (Fx::ONE - s);
        kept.mul_ratio(k, n) + kept.mul_ratio(n - k, 2 * n) + e * s * focus.mult
    };
    let earth = et::passive_split(r, g, et::Focus::NONE).iter().fold(Fx::ZERO, |a, x| a + x.1);
    let gain = day(earth + own, focus.share + share) - day(earth, focus.share) + direct;
    gain.mul_int(left)
}

/// `amounts` in credits, each good at what a Buy step asks.
pub fn priced(amounts: &BTreeMap<String, Fx>) -> Fx {
    amounts.iter().fold(Fx::ZERO, |a, (r, n)| a + if r == "credits" { *n } else { *n * unit_price(r) })
}
