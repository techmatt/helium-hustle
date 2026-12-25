//! What a ship class, the Telescope's rebuild and a grant are worth to the fleet, and which one
//! the credits go to (docs/generalist-ships.md).

use super::*;

/// Each open class within reach with its strength per 1,000 of its whole price (484).
pub(super) fn ships_worth(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Vec<(Fx, &'static str)> {
    v.projects
        .iter()
        .filter(|x| x.group == Some("ships") && x.repeatable && x.unlocked && reach(x))
        .filter_map(|x| Some((strength_per_1000(x)?, x.id)))
        .collect()
}

/// A ship project's battle strength for each 1,000 of its price ([`priced`]).
fn strength_per_1000(x: &hh_core::view::ProjectView) -> Option<Fx> {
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

/// The Ships group's class to buy (299; 319): of the open repeatable ones (AEGIS aside, the
/// table's), the most battle strength (the estimate's, its class's measured worth in it) per
/// whole price at buy prices; among those within `band`% of the best (`ship_band`, 4/5 since 319), the one
/// built least this timeline, since a mix beats one type (238's counters). The first in
/// screen order on a tie. Strategy, not a rule.
///
/// `rebuild` (326, the `telescope` knob): a rebuild row's id with what it is worth, as
/// battle strength (its Alert's Earth ships, [`rebuild_strength`]) plus credits (its science
/// ×1.1, [`rebuild_credits`]), the credits at the best class's strength per price. Its value
/// per price of what it still needs, at least the best class's, takes the ship's place, also
/// before any class is open, against the best class's figure then (the Ships group's rows
/// show, locked).
///
/// `roster` (326): a class not built this timeline within that percent (`roster_band`, a
/// third since 326; 33 since 378) of the best
/// comes first (the best of those), so every class Earth builds gets one (Full Roster, 321)
/// and the fleet mixes. (Pricing a cost the run makes at [`MADE_SHARE`], as a building's
/// is, fell the mothership in 2 careers of 24 against 22: 326's read.)
///
/// `reach` (378, the `ship_reach` knob): only a class it can still finish by the arrival
/// counts as open ([`Generalist::ship_reachable`]).
pub(super) fn ship_project(
    v: &View,
    rebuild: Option<(&'static str, Fx, Fx)>,
    roster: Option<i64>,
    reach: &dyn Fn(&hh_core::view::ProjectView) -> bool,
    band: i64,
) -> Option<&'static str> {
    let value = |unlocked: bool| -> Vec<(Fx, u32, &'static str)> {
        v.projects
            .iter()
            .filter(|x| x.group == Some("ships") && x.repeatable && (x.unlocked || !unlocked))
            .filter(|x| !unlocked || reach(x))
            .filter_map(|x| Some((strength_per_1000(x)?, x.completions, x.id)))
            .collect()
    };
    let open = value(true);
    let best_any = if open.is_empty() { value(false).iter().map(|o| o.0).max() } else { None };
    if let Some((id, strength, credits)) = rebuild {
        let left = v.projects.iter().find(|x| x.id == id).map_or(Fx::ZERO, |x| {
            x.costs.iter().fold(Fx::ZERO, |a, (r, n)| {
                let rest = (*n - x.progress.get(r).copied().unwrap_or(Fx::ZERO)).max(Fx::ZERO);
                a + if r == "credits" { rest } else { rest * unit_price(r) }
            })
        });
        if let Some(best) = open.iter().map(|o| o.0).max().or(best_any) {
            // Strength a credit at the best class's rate (`best` is strength per 1,000).
            let worth = strength + credits * best / Fx::from_int(1000);
            if left > Fx::ZERO && worth * Fx::from_int(1000) / left >= best {
                return Some(id);
            }
        }
    }
    let best = open.iter().map(|o| o.0).max()?;
    if let Some(band) = roster {
        let floor = best.mul_ratio(band, 100);
        let unbuilt = open.iter().filter(|o| o.1 == 0 && o.0 >= floor).max_by_key(|o| o.0);
        if let Some(o) = unbuilt {
            return Some(o.2);
        }
    }
    let floor = best.mul_ratio(band, 100);
    let mut pick: Option<&(Fx, u32, &'static str)> = None;
    for o in open.iter().filter(|o| o.0 >= floor) {
        if pick.is_none_or(|p| (o.1, std::cmp::Reverse(o.0)) < (p.1, std::cmp::Reverse(p.0))) {
            pick = Some(o);
        }
    }
    pick.map(|p| p.2)
}

/// The battle strength the Telescope's Alert adds if it stands from today (326; strategy,
/// read off the rules, docs/rules/scouts.md): year by year to the arrival, the alert level with
/// and without its rate (the other terms at today's rate, Nationalist rank's by the share of
/// the timeline's days spent in runs, as a gap's add none (489); with no scout alive yet, one
/// scout's from the first scout year's day), each capped at the full bar; the gap in fill ×
/// Earth's ship points that year (its calendar curve × today's level multipliers) is the
/// ships it adds, as strength at the mean strength per ship point of the classes Earth's
/// yards build now (`earth_tech::open_ships`). 0 with no timeline, or with the Telescope
/// standing.
pub(super) fn rebuild_strength(r: &Rules, g: &hh_core::GameState) -> Fx {
    use hh_core::modules::{career, earth_tech, scouts, timeline};
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let Some(s) = r.config.module("scouts") else { return Fx::ZERO };
    let max = s.fx("concern_max");
    if max <= Fx::ZERO || career::flag_set(g, scouts::TELESCOPE_FLAG) {
        return Fx::ZERO;
    }
    let grow = hh_core::modifiers::modifier(r, g, "earth_concern_growth_mult");
    let tel = s.fx("telescope_concern_per_day") * grow;
    let (gap, play) = (scouts::concern_per_day(r, g, &t.swarm, true), scouts::concern_per_day(r, g, &t.swarm, false));
    let played = g.career.lifetime.days + g.run.day;
    let gaps = g.career.gap_days.max(r.config.module("career").map_or(0, |c| c.int("gap_days").max(0) as u64));
    let other = gap + (play - gap).mul_ratio(played as i64, (played + gaps).max(1) as i64);
    // (Scouts alive are in `other` already.)
    let scout = if t.swarm.scouts.is_empty() { s.fx("concern_per_scout_day") * grow } else { Fx::ZERO };
    let first = timeline::day_of_year(r, s.int("first_year"));
    let levels = hh_core::modifiers::modifier(r, g, "earth_production_mult");
    let year = r.config.module("economy").map_or(365, |e| e.int("days_per_year")).max(1) as u64;
    let (mut lo, mut lt, mut points) = (t.swarm.concern, t.swarm.concern, Fx::ZERO);
    let mut d = t.day;
    while d < t.arrival {
        // A step ends at the first scout year's day, so the scout's term starts on it.
        let n = year.min(t.arrival - d).min(if d < first { first - d } else { u64::MAX });
        let add = other + if d >= first { scout } else { Fx::ZERO };
        lo = (lo + add.mul_int(n as i64)).min(max);
        lt = (lt + (add + tel).mul_int(n as i64)).min(max);
        // Earth production a year then (docs/rules/production.md), × today's level multipliers.
        let k = scouts::production_before_levels(r, &t.swarm, d) * levels;
        points += k * ((lt - lo) / max) * timeline::years(r, n);
        d += n;
    }
    // Strength per ship point: the mean over the classes Earth's yards build now.
    let rules = hh_core::battle::shipped();
    let per: Vec<Fx> = earth_tech::open_ships(g)
        .iter()
        .filter_map(|c| {
            rules.cfg.ship(c).filter(|s| s.cost > Fx::ZERO).map(|s| hh_core::battle::unit_strength(rules, c) / s.cost)
        })
        .collect();
    if per.is_empty() {
        return Fx::ZERO;
    }
    let mean = per.iter().fold(Fx::ZERO, |a, x| a + *x).mul_ratio(1, per.len() as i64);
    points * mean
}

/// The credits the Telescope's science reward adds if it stands from today (326; strategy):
/// the labs' science a day (content rates × today's `science_output_mult`) × the reward's
/// `science_output_mult` − 1, to the arrival, at [`MADE_SHARE`] of science's buy price (a
/// cost's science is priced so once a lab makes it).
pub(super) fn rebuild_credits(r: &Rules, g: &hh_core::GameState, v: &View, id: &str) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let extra = content().project(id).map_or(Fx::ZERO, |p| {
        p.rewards.iter().fold(Fx::ZERO, |a, r| match r {
            ProjectReward::Modifier { key, value } if key == "science_output_mult" => a + (*value - Fx::ONE),
            _ => a,
        })
    });
    let days = t.arrival.saturating_sub(t.day) as i64;
    let now = hh_core::modifiers::modifier(r, g, "science_output_mult");
    made_a_day(v, "science") * now * extra * unit_price("science").mul_int(MADE_SHARE).mul_int(days) / Fx::from_int(100)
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

/// The open project not yet done that raises Earth's own research a day (444's reward; 447,
/// the `research_projects` knob): one already paid into, else the cheapest at buy prices.
pub(super) fn research_project(v: &View) -> Option<&'static str> {
    v.projects
        .iter()
        .filter(|x| x.unlocked && !x.completed && !x.repeatable)
        .filter_map(|x| content().project(x.id).map(|p| (x, p)))
        .filter(|(_, p)| p.rewards.iter().any(|r| matches!(r, ProjectReward::EarthResearchPerDay { .. })))
        .min_by_key(|(x, _)| {
            let paid = x.progress.values().any(|n| *n > Fx::ZERO);
            let price = x
                .costs
                .iter()
                .fold(Fx::ZERO, |a, (r, n)| a.saturating_add(if r == "credits" { *n } else { *n * unit_price(r) }));
            (!paid, price)
        })
        .map(|(_, p)| p.id.as_str())
}

/// The open repeatable project that raises Earth's own research (448: the Science Institute
/// Grant; the `grant` knob).
pub(super) fn grant_project(v: &View) -> Option<&'static str> {
    v.projects.iter().filter(|x| x.unlocked && x.repeatable).map(|x| x.id).find(|id| {
        content()
            .project(id)
            .is_some_and(|p| p.rewards.iter().any(|r| matches!(r, ProjectReward::EarthResearchPerDay { .. })))
    })
}

/// Battle strength (before the display scale, `waves.strength_scale`: √(hull × fire)) a row on a
/// ticked track is worth to the fleet when it comes at a
/// timeline's start (448; strategy): 444 took about 13 rows from the two tracks skilled ticks
/// and about 1,950 from its fleet (447's fresh read).
const ROW_STRENGTH: i64 = 150;

/// What one more completion of grant `id` is worth to the fleet, as battle strength (448;
/// strategy): its [`grant_points`] in rows, at [`ROW_STRENGTH`] × the share of the calendar left
/// (a row late in a timeline has few years to build ships in). 0 with no timeline.
pub(super) fn grant_strength(r: &Rules, g: &hh_core::GameState, id: &str) -> Fx {
    let row = hh_core::modules::earth_tech::threshold(r, 1);
    let Some(t) = g.saga.timeline.as_ref().filter(|_| row > Fx::ZERO) else { return Fx::ZERO };
    let left = t.arrival.saturating_sub(t.day) as i64;
    let a_row = hh_core::battle::shipped().cfg.waves.strength_scale.mul_int(ROW_STRENGTH);
    (grant_points(r, g, id) / row * a_row).mul_ratio(left, t.arrival.max(1) as i64)
}

/// The points one more completion of grant `id` adds to the tracks by the arrival (448;
/// strategy): a day's on the ticked tracks, those on the others at half (both its own research
/// and what its Focus moves over, × the Rationalist multiplier), over the days left. 0 with no
/// timeline.
fn grant_points(r: &Rules, g: &hh_core::GameState, id: &str) -> Fx {
    use hh_core::modules::earth_tech as et;
    let (Some(t), Some(p)) = (g.saga.timeline.as_ref(), content().project(id)) else { return Fx::ZERO };
    let (mut own, mut share) = (Fx::ZERO, Fx::ZERO);
    for reward in &p.rewards {
        match reward {
            ProjectReward::EarthResearchPerDay { amount } => own += *amount,
            ProjectReward::FocusAdd { amount } => share += *amount,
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
    let gain = day(earth + own, focus.share + share) - day(earth, focus.share);
    gain.mul_int(t.arrival.saturating_sub(t.day) as i64)
}

/// `amounts` in credits, each good at what a Buy step asks.
pub fn priced(amounts: &BTreeMap<String, Fx>) -> Fx {
    amounts.iter().fold(Fx::ZERO, |a, (r, n)| a + if r == "credits" { *n } else { *n * unit_price(r) })
}

/// What grant `id`'s next completion still asks, in credits (448).
fn grant_price(v: &View, id: &str) -> Fx {
    v.projects.iter().find(|x| x.id == id).map_or(Fx::ZERO, |x| priced(&x.costs) - priced(&x.progress))
}

/// Grant `id`, worth `worth` battle strength ([`grant_strength`]), when that is at least what
/// the best ship class open and in `reach` (else the best of all, before one opens) gives for
/// the price the grant still asks (448).
pub(super) fn grant_beats(
    v: &View,
    id: &'static str,
    worth: Fx,
    reach: &dyn Fn(&hh_core::view::ProjectView) -> bool,
) -> Option<&'static str> {
    let best = |open: bool| {
        v.projects
            .iter()
            .filter(|x| x.group == Some("ships") && x.repeatable && (!open || (x.unlocked && reach(x))))
            .filter_map(strength_per_1000)
            .max()
    };
    let best = best(true).or_else(|| best(false))?;
    (worth * Fx::from_int(1000) >= best * grant_price(v, id)).then_some(id)
}
