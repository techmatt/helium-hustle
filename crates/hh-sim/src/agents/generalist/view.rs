//! The generalist's free view helpers (split from `generalist.rs`): what it reads off the
//! view (its aim, flows, bottleneck, earner, makers and prices), with no state of its own.

use super::*;

/// The main quest's ask, from its content condition.
pub(super) fn aim(v: &View) -> Aim {
    let Some(q) = &v.quest else { return Aim::Free };
    match content().event(q.id).map(|e| &e.condition) {
        Some(Condition::BuildingOwned { building, .. }) => Aim::Build(building.clone()),
        Some(Condition::LaunchCargo { resource, .. } | Condition::LaunchFull { resource }) => {
            Aim::Ship(resource.clone())
        }
        // 299: Feed the Yards (launches while it is open, 363) is shipping, as trade is.
        Some(Condition::TradeCredits { .. } | Condition::LaunchCredits { .. } | Condition::QuestLaunches { .. }) => {
            Aim::Trade
        }
        Some(Condition::IdeologyRankAny { .. } | Condition::IdeologyRank { .. }) => Aim::Rank,
        Some(Condition::ProjectCompleted { project }) => Aim::Project(project.clone()),
        _ => Aim::Free,
    }
}

/// Research the generalist would buy now: shown (the view hides a row until its
/// prerequisite is done this run, 281), not done, and not a flag-only row.
pub(super) fn researchable(r: &hh_core::view::ResearchView) -> bool {
    r.visible && !r.done && crate::agents::buys_research(r.id) && !roles::only_a_flag(r.id) && !unknown(r.id)
}

/// Whether the player does not know this research (433, `promote=0`): Promote's own (Trade
/// Promotion) and the one that makes engines remove more speculators (Speculator Analysis).
/// Market Awareness, which also opens the Arbitrage Engine, reveals demand and is bought by
/// every tier.
fn unknown(id: &str) -> bool {
    NO_PROMOTE.with(std::cell::Cell::get)
        && (roles::engine_booster() == Some(id)
            || content().commands.iter().any(|c| {
                matches!(c.effect, Some(hh_core::content::CommandEffect::Promote { .. }))
                    && roles::research_of(&c.id) == Some(id)
            }))
}

/// The research to buy next, with its science: the one the objective needs (`focus`)
/// while it is open, then the table's ([`cases::research`]), else the cheapest.
pub(super) fn next_research<'v>(v: &'v View, focus: Option<&str>) -> Option<(&'v str, Fx)> {
    let open = || v.research.iter().filter(|r| researchable(r));
    let cheapest = open().min_by_key(|r| r.cost)?;
    // Cheap research (its science worth at most `RESEARCH_FIRST` credits) still comes first.
    if cheapest.cost * unit_price("science") <= Fx::from_int(RESEARCH_FIRST) {
        return Some((cheapest.id, cheapest.cost));
    }
    open()
        .find(|r| Some(r.id) == focus)
        .or_else(|| open().find(|r| cases::research().any(|x| x == r.id)))
        .or(Some(cheapest))
        .map(|r| (r.id, r.cost))
}

/// Whether the target costs more energy than is on hand, within the energy cap (335's
/// `energy_hold`: a cost past the cap never gathers, and the hold would last the run).
pub(super) fn energy_short(v: &View, target: Option<&str>) -> bool {
    target
        .and_then(|t| v.building(t))
        .and_then(|b| b.cost.get("energy").copied())
        .is_some_and(|n| n > amount(v, "energy") && cap(v, "energy").is_none_or(|c| n <= c))
}

/// The export line, the run's credit engine: a pad while none is owned (and what pads carry
/// can be made), then a maker of the pads' good.
pub(super) fn export_line(v: &View) -> Option<(String, &'static str)> {
    let pad = roles::pad();
    let owned = v.building(pad).map_or(0, |b| b.owned);
    if owned == 0
        && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b))
        && v.pad_goods.first().is_some_and(|g| owns_maker(v, g) || chain_maker(v, g).is_some())
    {
        return Some((pad.to_string(), "the export line"));
    }
    if owned > 0 {
        if let Some(m) = v.pad_goods.first().filter(|g| !owns_maker(v, g)).and_then(|g| chain_maker(v, g)) {
            return Some((m, "the export line"));
        }
    }
    None
}

/// Whether the run builds an export line under `aim` ([`cases::Rule::NoExportForRankOrProject`],
/// Act 1 only: 310's Act 2 fades command credits, so it ships under every aim).
pub(super) fn shipping(aim: &Aim, act2: bool) -> bool {
    act2 || !(cases::rule(cases::Rule::NoExportForRankOrProject) && matches!(aim, Aim::Rank | Aim::Project(_)))
}

/// The table's project ([`cases::projects`]) that is open and not completed, if any; never a
/// [`cases::Case::Rebuild`] row (those take a ship's place, [`ship_project`]).
pub(super) fn table_project(v: &View) -> Option<&'static str> {
    cases::projects().find(|id| v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed))
}

/// Each open class within reach with its strength per 1,000 of its whole price (484).
pub(super) fn ships_worth(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Vec<(Fx, &'static str)> {
    let rules = hh_core::battle::shipped();
    v.projects
        .iter()
        .filter(|x| x.group == Some("ships") && x.repeatable && x.unlocked && reach(x))
        .filter_map(|x| {
            let class = x.id.strip_prefix("ship_")?;
            let p = priced(&x.costs);
            (p > Fx::ZERO).then(|| (hh_core::battle::unit_strength(rules, class) * Fx::from_int(1000) / p, x.id))
        })
        .collect()
}

/// The open ship class most paid into (its costs paid at buy prices over its price), if any
/// is part paid and what it still owes can be had: each cost on hand, made, or bought by a
/// command open now (335's `ship_finish`; circuits have no buy, so a Carrier short of them
/// with no Fabricator would hold the ship's place for good).
pub(super) fn started_ship(v: &View, reach: &dyn Fn(&hh_core::view::ProjectView) -> bool) -> Option<&'static str> {
    let had = |x: &hh_core::view::ProjectView| {
        x.costs.iter().all(|(r, n)| {
            let owed = *n - x.progress.get(r).copied().unwrap_or(Fx::ZERO);
            r == "credits"
                || owed <= amount(v, r)
                || owns_maker(v, r)
                || (!roles::buy(r).is_empty() && command_unlocked(v, roles::buy(r)))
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
    let rules = hh_core::battle::shipped();
    let value = |unlocked: bool| -> Vec<(Fx, u32, &'static str)> {
        v.projects
            .iter()
            .filter(|x| x.group == Some("ships") && x.repeatable && (x.unlocked || !unlocked))
            .filter(|x| !unlocked || reach(x))
            .filter_map(|x| {
                let class = x.id.strip_prefix("ship_")?;
                let p = priced(&x.costs);
                (p > Fx::ZERO).then(|| {
                    (hh_core::battle::unit_strength(rules, class) * Fx::from_int(1000) / p, x.completions, x.id)
                })
            })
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
/// and without its rate (the other terms at today's rate; with no scout alive yet, one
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
    let other = scouts::concern_per_day(r, g, &t.swarm);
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
    let rules = hh_core::battle::shipped();
    let best = |open: bool| {
        v.projects
            .iter()
            .filter(|x| x.group == Some("ships") && x.repeatable && (!open || (x.unlocked && reach(x))))
            .filter_map(|x| {
                let strength = hh_core::battle::unit_strength(rules, x.id.strip_prefix("ship_")?);
                let p = priced(&x.costs);
                (p > Fx::ZERO).then(|| strength * Fx::from_int(1000) / p)
            })
            .max()
    };
    let best = best(true).or_else(|| best(false))?;
    (worth * Fx::from_int(1000) >= best * grant_price(v, id)).then_some(id)
}

/// Credits held back for the target: its price, and the land's when it is short of land.
pub(super) fn held_credits(v: &View, target: Option<&str>) -> Fx {
    target.and_then(|t| v.building(t)).map_or(Fx::ZERO, |b| {
        credits_price(b) + if amount(v, "land") < Fx::from_int(i64::from(b.land)) { v.land_price } else { Fx::ZERO }
    })
}

/// The science the next research costs.
pub(super) fn cheapest_research(v: &View, focus: Option<&str>) -> Option<Fx> {
    next_research(v, focus).map(|x| x.1)
}

/// Credits the science short of the next research costs, when that is at most
/// [`RESEARCH_FIRST`] and a command buys science.
pub(super) fn research_first(v: &View, focus: Option<&str>) -> Option<Fx> {
    let c = cheapest_research(v, focus)?;
    let cmd = roles::buy("science");
    let price = (c - amount(v, "science")) * unit_price("science");
    (price > Fx::ZERO && price <= Fx::from_int(RESEARCH_FIRST) && !cmd.is_empty() && command_unlocked(v, cmd))
        .then_some(price)
}

/// A command's inputs other than energy and credits, as the view prices it now (Dream's
/// He-3, halved while the Humanist rank-10 passive is on).
pub(super) fn tool_inputs<'v>(v: &'v View, tool: &'v str) -> impl Iterator<Item = (&'v str, Fx)> {
    v.commands
        .iter()
        .filter(move |c| c.id == tool)
        .flat_map(|c| c.costs.iter())
        .filter(|(r, _)| *r != "energy" && *r != "credits")
        .map(|(r, q)| (r.as_str(), *q))
}

/// A resource id as `'static` (content's), for the buy-command lookup.
pub(super) fn intern(res: &str) -> &'static str {
    content().resources.iter().find(|r| r.id == res).map_or("", |r| r.id.as_str())
}

/// Credits a unit of `res`: its buy command's price over what a step makes (272: Buy
/// Power's 20 energy were priced as one, so the Fusion Plant's ignition read as 750 × 40
/// credits), else [`UNPRICED`].
pub fn unit_price(res: &str) -> Fx {
    let cmd = roles::buy(res);
    content()
        .command(cmd)
        .and_then(|c| {
            let made = c.produces.get(res).copied().filter(|x| *x > Fx::ZERO)?;
            c.costs.get("credits").map(|n| *n / made)
        })
        .unwrap_or(Fx::from_int(UNPRICED))
}

/// Whether an owned building makes `res`.
pub(super) fn owns_maker(v: &View, res: &str) -> bool {
    v.buildings.iter().any(|b| b.owned > 0 && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO))
}

/// Whether owned buildings make `res` past what they eat of it (content rates).
pub(super) fn net_made(v: &View, res: &str) -> bool {
    match flows(v).get(res) {
        Some((supply, used)) => supply > used,
        None => owns_maker(v, res),
    }
}

/// Whether every cost of `b` can be met: on hand, made by a building it owns, or bought
/// by an open command; and fits under its resource's cap, or a store that itself fits
/// could lift that cap (430: a Solar Panel priced at 346 titanium past the 340 cap, with the
/// Storage Depot priced past the regolith cap and no Vault open in Act 1, stayed the target
/// at every look for ~1,500 days and nothing else was bought).
pub(super) fn reachable(v: &View, b: &BuildingView) -> bool {
    b.cost.iter().all(|(r, n)| {
        (r == "credits"
            || amount(v, r) >= *n
            || owns_maker(v, r)
            || (!roles::buy(r).is_empty() && command_unlocked(v, roles::buy(r))))
            && (cap(v, r).is_none_or(|c| *n <= c)
                || v.buildings
                    .iter()
                    .any(|x| x.unlocked && !x.at_limit && !cases::never(x.id) && stores(x.id, r) && within_caps(v, x)))
    })
}

/// The unlocked maker of `res` cheapest in credits' worth per unit of `res` it makes a day
/// (277: by the copy alone, a Solar Panel's 6 energy always beat a Fusion Plant's 60 and a
/// Smelter's titanium Regolith Electrolysis's).
pub(super) fn cheapest_maker(v: &View, res: &str) -> Option<String> {
    v.buildings
        .iter()
        .filter(|b| {
            b.unlocked
                && !b.at_limit
                && !cases::never(b.id)
                && reachable(v, b)
                && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)
        })
        .min_by_key(|b| per_unit(v, b, res))
        .map(|b| b.id.to_string())
}

/// A building's next copy's worth, plus its upkeep over [`UPKEEP_DAYS`] (energy at
/// `ENERGY_VALUE`, the rest at buy prices, [`MADE_SHARE`] of them when made), over what it
/// makes of `res` a day.
pub(super) fn per_unit(v: &View, b: &BuildingView, res: &str) -> Fx {
    let upkeep = b.upkeep.iter().fold(Fx::ZERO, |a, (r, n)| {
        a + match r.as_str() {
            "energy" => n.mul_int(ENERGY_VALUE),
            _ if owns_maker(v, r) => (*n * unit_price(r)).mul_int(MADE_SHARE) / Fx::from_int(100),
            _ => *n * unit_price(r),
        }
    });
    let made = b.produces.get(res).copied().unwrap_or(Fx::ZERO).max(Fx::ONE / Fx::from_int(100));
    (Generalist::worth(v, b) + upkeep.mul_int(UPKEEP_DAYS)) / made
}

/// The energy a step of the programs costs, at most (the credit command's).
pub(super) fn step_energy(v: &View) -> Fx {
    earner_cmd(v).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO)
}

/// Each input's supply and use a day (content rates of owned buildings; energy also
/// the processors' steps).
pub(super) fn flows(v: &View) -> BTreeMap<&str, (Fx, Fx)> {
    let mut f: BTreeMap<&str, (Fx, Fx)> = BTreeMap::new();
    // (A glutted maker, idle, eats nothing: 249, else its input reads as a bottleneck and
    // the run buys makers of it for goods with nowhere to go.) Horizon 0: a maker
    // `idle_makers` keeps on for a pad back within `max_gap` (406's `return_room`) still counts
    // as idle here, so its inputs read a little under their use while that pad returns.
    for b in v.buildings.iter().filter(|b| b.owned > 0 && !glutted(v, b, 0)) {
        let n = i64::from(b.owned);
        for (r, x) in b.upkeep {
            f.entry(r.as_str()).or_default().1 += x.mul_int(n);
        }
    }
    let e = f.entry("energy").or_default();
    e.1 += step_energy(v).mul_int(i64::from(v.processors.min(FED.with(std::cell::Cell::get))));
    // The Mass Driver (272): its good a day, and its pulse spread over the days a launch
    // takes to load.
    if let Some(d) = &v.mass_driver {
        if let Some(g) = d.good.as_deref().filter(|_| d.capacity > Fx::ZERO) {
            e.1 += d.energy * d.per_day / d.capacity;
            f.entry(intern(g)).or_default().1 += d.per_day;
        }
    }
    // The credit command's other inputs, a step a processor a day. (Every processor, Fund's
    // too: an overcount of Run Simulations' ice, the one earner with a non-energy input.)
    for (r, x) in earner_cmd(v)
        .map(|c| c.costs.iter().filter(|(r, _)| *r != "energy" && *r != "credits").collect::<Vec<_>>())
        .unwrap_or_default()
    {
        f.entry(r.as_str()).or_default().1 += x.mul_int(i64::from(v.processors));
    }
    // The tool program's command (245): its inputs a step a seat a day, as the view prices
    // them now (Dream's He-3 halved by the Humanist rank-10 passive); its energy in place of
    // the credit command's step counted above for that seat.
    // (433: the Overclock tab's likewise.)
    for x in [TOOL, CLOCK].iter().filter_map(|i| v.programs.get(*i as usize)).filter(|x| x.processors > 0) {
        let n = i64::from(x.processors);
        for id in x.entries.iter().filter_map(|e| e.command_id()) {
            let energy =
                v.commands.iter().find(|c| c.id == id).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO);
            f.entry("energy").or_default().1 += (energy - step_energy(v)).mul_int(n);
            for (r, q) in tool_inputs(v, id) {
                f.entry(r).or_default().1 += q.mul_int(n);
            }
        }
    }
    let keys: Vec<&str> = f.keys().copied().collect();
    for b in v.buildings.iter().filter(|b| b.owned > 0) {
        let n = i64::from(b.owned);
        for r in &keys {
            if let Some(x) = b.produces.get(*r) {
                f.get_mut(r).expect("a key").0 += x.mul_int(n);
            }
        }
    }
    f
}

/// Whether `b` would only burn a material into goods with nowhere to go (249): it eats
/// something other than energy, and every product is at its cap with nothing to take it:
/// no pad with room for it, and nothing eating it ([`eaten`]). [`Generalist::idle_makers`]
/// idles it.
/// `horizon` (406): a pad on the good with room, back within that many days, counts as
/// taking it (0: only a pad loading now).
pub(super) fn glutted(v: &View, b: &BuildingView, horizon: u32) -> bool {
    let back_soon = |r: &str| {
        v.pads.iter().any(|p| p.active && p.good.as_deref() == Some(r) && p.cargo < p.capacity && p.cooldown <= horizon)
    };
    !b.produces.is_empty()
        && b.upkeep.keys().any(|r| r != "energy")
        && b.produces.keys().all(|r| at_cap(v, r) && !crate::agents::pad_takes(v, r) && !back_soon(r) && !eaten(v, r))
}

/// Whether something draws on `res` as it runs: an owned building's upkeep, a command a
/// seated program runs (Dream's He-3), an open project's funding rate,
/// the pads' fuel while a pad runs, or science (research).
pub(super) fn eaten(v: &View, res: &str) -> bool {
    res == "science"
        || (res == crate::agents::planner::model::FUEL && v.pads.iter().any(|x| x.active))
        || v.mass_driver.as_ref().is_some_and(|d| d.good.as_deref() == Some(res))
        || v.buildings.iter().any(|x| x.owned > 0 && x.upkeep.contains_key(res))
        || v.projects.iter().any(|x| crate::agents::fundable(x) && x.rates.get(res).is_some_and(|q| *q > Fx::ZERO))
        || v.programs
            .iter()
            .filter(|x| x.processors > 0)
            .flat_map(|x| x.entries.iter().filter_map(|e| e.command_id()))
            .any(|id| v.commands.iter().any(|c| c.id == id && c.costs.contains_key(res)))
}

/// Whether buying `res` beats making more of it (272: the Ice Extractor's ×1.6): a buy
/// command is open, and the cheapest maker's next copy is worth more than [`BUY_DAYS`] of
/// buying what it makes, at the buy's credits plus a step of the credit command (a buy
/// takes a program step the earner would have run).
pub(super) fn buy_instead(v: &View, res: &str) -> bool {
    let cmd = roles::buy(res);
    // (Never energy: the main program's buy line skips it, so it would be neither made nor
    // bought.)
    if res == "energy" || cmd.is_empty() || !command_unlocked(v, cmd) {
        return false;
    }
    let Some(m) = cheapest_maker(v, res).and_then(|m| v.building(&m)) else { return false };
    let per_day = m.produces.get(res).copied().unwrap_or(Fx::ZERO);
    let step = earner_cmd(v).and_then(|c| c.produces.get("credits").copied());
    let a_unit = unit_price(res) + step.unwrap_or(Fx::ZERO);
    Generalist::worth(v, m) > (per_day * a_unit).mul_int(BUY_DAYS)
}

/// The input whose makers cover the least of its use, under [`COVER`] percent, that an
/// unlocked building makes, and that isn't cheaper bought ([`buy_instead`]).
pub(super) fn bottleneck(v: &View) -> Option<String> {
    flows(v)
        .into_iter()
        .filter(|(_, (supply, used))| *used > Fx::ZERO && supply.mul_int(100) < used.mul_int(COVER))
        .filter(|(r, _)| cheapest_maker(v, r).is_some() && !buy_instead(v, r))
        .min_by_key(|(_, (supply, used))| supply.mul_int(1000) / *used)
        .map(|(r, _)| r.to_string())
}

/// Spare energy a day (content rates of owned buildings, less the steps').
pub(super) fn spare_energy(v: &View) -> Fx {
    flows(v).get("energy").map_or(Fx::ZERO, |(s, u)| *s - *u)
}

/// What `id` needs bought first: an energy maker when it would eat more energy than is
/// spare, storage when its price is past a cap.
pub(super) fn resolve<'a>(v: &'a View, id: &'a str) -> &'a str {
    let Some(b) = v.building(id) else { return id };
    let uses = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
    // (Energy sitting at its cap is spare enough, whatever the content rates say.)
    let grows = FED.with(std::cell::Cell::get) != u32::MAX;
    if !grows && uses > Fx::ZERO && spare_energy(v) < uses && !at_cap(v, "energy") {
        if let Some(m) = v
            .buildings
            .iter()
            .filter(|x| {
                x.unlocked
                    && !x.at_limit
                    && !cases::never(x.id)
                    && x.produces.get("energy").is_some_and(|e| *e > Fx::ZERO)
                    && x.upkeep.keys().all(|r| r == "energy" || owns_maker(v, r))
            })
            .min_by_key(|x| per_unit(v, x, "energy"))
        {
            if m.id != id {
                return m.id;
            }
        }
    }
    // A material short whose owned makers all starve for an input nothing owned makes and
    // none is on hand (430: a Fabricator with no Smelter left a Research Lab's circuits
    // short for a whole Act 2 run, the lab the quest's target at every look): that input's
    // maker first.
    for (res, price) in &b.cost {
        if res == "credits" || *price <= amount(v, res) || !owns_maker(v, res) {
            continue;
        }
        if let Some(m) = unmade_input(v, res, 3).filter(|u| *u != res.as_str()).and_then(|u| chain_maker(v, u)) {
            if m != id {
                return v.building(&m).map_or(id, |x| x.id);
            }
        }
    }
    // Make, don't buy, when making is cheaper: a material short by more than its cheapest
    // maker is worth, and not made past what owned buildings eat, gets that maker first.
    for (res, price) in &b.cost {
        let gap = *price - amount(v, res);
        if res != "credits" && gap > Fx::ZERO && !net_made(v, res) {
            if let Some(m) = v
                .buildings
                .iter()
                .filter(|x| {
                    x.unlocked
                        && !x.at_limit
                        && !cases::never(x.id)
                        && reachable(v, x)
                        && x.produces.get(res.as_str()).is_some_and(|e| *e > Fx::ZERO)
                })
                .min_by_key(|x| Generalist::worth(v, x))
            {
                if m.id != id && gap * unit_price(res) > Generalist::worth(v, m) {
                    return m.id;
                }
            }
        }
    }
    for (res, price) in &b.cost {
        if cap(v, res).is_some_and(|c| *price > c) {
            // (A store whose own price is past a cap can't be bought: 272, the Depot
            // ceiling, a Storage Depot's regolith past the regolith cap it raises. The
            // Lava-Tube Vault, priced in credits, lifts it.)
            if let Some(s) = v
                .buildings
                .iter()
                .filter(|x| x.unlocked && !x.at_limit && !cases::never(x.id) && stores(x.id, res) && within_caps(v, x))
                .min_by_key(|x| Generalist::worth(v, x))
            {
                if s.id != id {
                    return s.id;
                }
            }
        }
    }
    id
}

/// What project `x` still needs of `r` (its cost less its progress).
pub(super) fn owed(x: &hh_core::view::ProjectView, r: &str) -> Fx {
    x.costs.get(r).copied().unwrap_or(Fx::ZERO) - x.progress.get(r).copied().unwrap_or(Fx::ZERO)
}

/// Of the materials project `x` still needs past what is on hand, the one an owned maker
/// makes that would take longest at what the owned makers spare of it (the working-or-idle,
/// not glutted, copies' output less what [`flows`] has eaten; a copy short of an input
/// still counts at its full output), with its days (`Fx::MAX` when
/// nothing is spared) (430).
pub(super) fn slowest_cost<'v>(v: &'v View, x: &'v hh_core::view::ProjectView) -> Option<(&'v str, Fx)> {
    let flows = flows(v);
    let days = |r: &str| {
        let made = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0 && !glutted(v, b, 0))
            .filter_map(|b| b.produces.get(r).map(|q| q.mul_int(i64::from(b.owned))))
            .fold(Fx::ZERO, |a, q| a + q);
        let spare = made - flows.get(r).map_or(Fx::ZERO, |f| f.1);
        let left = (owed(x, r) - amount(v, r)).max(Fx::ZERO);
        if left <= Fx::ZERO {
            Fx::ZERO
        } else if spare <= Fx::ZERO {
            Fx::MAX
        } else {
            left / spare
        }
    };
    x.costs
        .keys()
        .filter(|r| *r != "credits" && owns_maker(v, r))
        .map(|r| (r.as_str(), days(r)))
        .max_by_key(|(_, d)| *d)
}

/// The first resource down `res`'s supply chain (up to `depth` steps) that no owned working
/// maker makes and none is on hand: `res` itself when no owned maker makes it, an input when
/// every owned maker of `res` starves for one (430). `None` when `res` is made.
fn unmade_input<'a>(v: &'a View, res: &'a str, depth: u32) -> Option<&'a str> {
    let makers: Vec<&BuildingView> =
        v.buildings.iter().filter(|x| x.owned > 0 && x.produces.get(res).is_some_and(|e| *e > Fx::ZERO)).collect();
    if makers.is_empty() {
        return Some(res);
    }
    if depth == 0 {
        return None;
    }
    let lacks = |x: &BuildingView| {
        x.upkeep
            .iter()
            .filter(|(u, q)| u.as_str() != "energy" && amount(v, u) < **q)
            .find_map(|(u, _)| unmade_input(v, u.as_str(), depth - 1))
    };
    // Made when any owned maker lacks nothing; else the first maker's missing input.
    let missing: Option<Vec<&str>> = makers.into_iter().map(lacks).collect();
    missing.and_then(|m| m.first().copied())
}

/// The research building `id` waits on, while it is locked behind one not done (272).
pub(super) fn building_research(v: &View, id: &str) -> Option<&'static str> {
    if v.building(id).is_some_and(|b| b.unlocked) {
        return None;
    }
    match content().building(id).map(|b| &b.requires) {
        Some(hh_core::content::Requirement::Research { research }) => {
            v.research.iter().find(|r| r.id == research && !r.done).map(|r| r.id)
        }
        _ => None,
    }
}

/// What owned buildings make of `res` a day (content rates, working copies).
pub(super) fn made_a_day(v: &View, res: &str) -> Fx {
    v.buildings
        .iter()
        .filter_map(|b| b.produces.get(res).map(|x| x.mul_int(i64::from(b.active))))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// What the owned copies, working or idle, make of `res` a day (272: the Mass Driver's pick).
pub(super) fn makes_a_day(v: &View, res: &str) -> Fx {
    v.buildings
        .iter()
        .filter_map(|b| b.produces.get(res).map(|x| x.mul_int(i64::from(b.owned))))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// The cheapest building that raises `res`'s cap and can be bought under the caps.
pub(super) fn cheapest_store(v: &View, res: &str) -> Option<String> {
    v.buildings
        .iter()
        .filter(|x| {
            x.unlocked
                && !x.at_limit
                && !cases::never(x.id)
                && stores(x.id, res)
                && within_caps(v, x)
                && reachable(v, x)
        })
        .min_by_key(|x| Generalist::worth(v, x))
        .map(|x| x.id.to_string())
}

/// Whether every cost of `b` fits under its resource's cap (no cap: fits).
pub(super) fn within_caps(v: &View, b: &BuildingView) -> bool {
    b.cost.iter().all(|(r, n)| cap(v, r).is_none_or(|c| *n <= c))
}

/// Whether building `id` raises the cap of `res` (content: the sim players' view leaves
/// the cards' `stores` out).
pub(super) fn stores(id: &str, res: &str) -> bool {
    content().building(id).is_some_and(|b| {
        b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == res))
    })
}

/// Whether the bit of everything would buy `b`: unlocked, and it makes something not at
/// its cap or grants something (processors), or it is a pad while a good it carries is
/// made. Not storage alone (that comes by [`resolve`]), not a special case's skip.
pub(super) fn useful(v: &View, b: &BuildingView) -> bool {
    if !b.unlocked || b.at_limit || cases::skipped(b.id) || !reachable(v, b) {
        return false;
    }
    if b.id == roles::pad() || b.id == MASS_DRIVER {
        return v.pad_goods.iter().any(|g| owns_maker(v, g));
    }
    // Every input must have a maker it could have (else it starves at once).
    if b.upkeep
        .keys()
        .any(|r| r != "energy" && !owns_maker(v, r) && cheapest_maker(v, r).is_none() && amount(v, r) <= Fx::ZERO)
    {
        return false;
    }
    grants(b.id)
        || b.produces.iter().any(|(r, x)| *x > Fx::ZERO && !at_cap(v, r))
        // (A Dream's relief while it dreams, 277: the Meditation Garden.)
        || (dream_relief(b.id) > Fx::ZERO && dreams_a_day(v) > Fx::ZERO)
}

/// Whether building `id` grants something (processors): content, as [`stores`].
pub(super) fn grants(id: &str) -> bool {
    content().building(id).is_some_and(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::Grant { .. })))
}

/// What building `id` grants a copy, summed over its grant effects (processors).
pub(super) fn granted(id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        b.effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::Grant { amount, .. } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x)
    })
}

/// What to buy toward a maker of `res`: its cheapest reachable maker, else the maker of
/// what the cheapest unlocked maker can't get (one level down).
pub(super) fn chain_maker(v: &View, res: &str) -> Option<String> {
    if let Some(m) = cheapest_maker(v, res) {
        return Some(m);
    }
    let m = v
        .buildings
        .iter()
        .filter(|b| {
            b.unlocked && !b.at_limit && !cases::never(b.id) && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)
        })
        .min_by_key(|b| Generalist::worth(v, b))?;
    m.cost.keys().filter(|r| *r != "credits").find_map(|r| cheapest_maker(v, r).filter(|_| !owns_maker(v, r)))
}

/// [`earner`]'s content row.
pub(super) fn earner_cmd(v: &View) -> Option<&'static hh_core::content::Command> {
    earner(v).and_then(|e| content().command(e))
}

/// The best credit command it can run: makes credits alone, no effect; the most credits
/// a step less its non-energy costs at their prices.
pub(super) fn earner(v: &View) -> Option<&'static str> {
    earner_at(v, false)
}

/// [`earner`], with `no_energy` only one that eats no energy (`energy_hold`, 335).
pub(super) fn earner_at(v: &View, no_energy: bool) -> Option<&'static str> {
    let price = boredom_price(v);
    let open = |c: &&hh_core::content::Command| {
        c.effect.is_none()
            && c.produces.len() == 1
            && c.produces.get("credits").is_some_and(|x| *x > Fx::ZERO)
            && command_unlocked(v, &c.id)
            && c.costs.keys().all(|r| r == "energy" || owns_maker(v, r))
            && !(no_energy && c.costs.contains_key("energy"))
            // (Boredom priced, 277: a sale whose boredom costs more run than it earns is
            // no earner.)
            && step_worth(v, c, price) > Fx::ZERO
    };
    // The table's earner first, once it runs, while the objective is a project.
    if matches!(aim(v), Aim::Project(_)) {
        if let Some(c) = cases::earners().filter_map(|id| content().command(id)).find(|c| open(c)) {
            return Some(c.id.as_str());
        }
    }
    content().commands.iter().filter(open).max_by_key(|c| step_worth(v, c, price)).map(|c| c.id.as_str())
}

/// Whether a Dream step (command `dream`) is worth more than the earner's (277): its relief
/// at [`boredom_price`] less its costs (energy at `ENERGY_VALUE`, the rest at buy prices).
pub(super) fn dream_pays(v: &View, dream: &str) -> bool {
    let price = boredom_price(v);
    let cost = v.commands.iter().find(|c| c.id == dream).map_or(Fx::ZERO, |c| {
        c.costs
            .iter()
            .fold(Fx::ZERO, |a, (r, n)| a + if r == "energy" { n.mul_int(ENERGY_VALUE) } else { *n * unit_price(r) })
    });
    let worth = (-command_boredom(v, dream)) * price - cost;
    let earn = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, price));
    worth > earn.max(Fx::ZERO)
}

/// Dream steps a day the boredom tool program runs (277: the Meditation Garden's worth).
pub(super) fn dreams_a_day(v: &View) -> Fx {
    let d = roles::dream();
    v.programs
        .iter()
        .filter(|x| x.entries.iter().any(|e| e.command_id() == Some(d)))
        .map(|x| Fx::from_int(i64::from(x.processors)))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// What a copy of building `id` adds to each Dream's relief (the Meditation Garden's).
pub(super) fn dream_relief(id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        b.effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::DreamRelief { amount } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x)
    })
}

/// What a working copy of building `id` takes off boredom a day (361: the Recreation Dome's
/// cut), its tagged axis's modifier in.
pub(crate) fn daily_relief(v: &View, id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        let per = b
            .effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::BoredomRelief { amount } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x);
        let m =
            b.ideology.as_deref().and_then(|a| v.ideology.iter().find(|x| x.axis == a)).map_or(Fx::ONE, |x| x.modifier);
        per * m
    })
}

/// Steps a day command `id` runs now, read off the day's rate of what it makes over what a
/// step makes (291; its yield's multipliers count as more steps, so its costs read high).
pub(super) fn steps_a_day(v: &View, id: &str) -> Fx {
    content().command(id).and_then(|c| c.produces.iter().find(|(_, n)| **n > Fx::ZERO)).map_or(Fx::ZERO, |(r, n)| {
        v.resources.iter().find(|x| x.id == *r).map_or(Fx::ZERO, |x| x.per_day.max(Fx::ZERO)) / *n
    })
}

/// Credits a day one project reward is worth now (291: the rank-5 ideology projects), each
/// kind as the rest of the generalist prices it; kinds it can't price are worth nothing.
/// - `sell_excess`: what the cap throws away a day, at the reward's price.
/// - Insight yield ×m: the Insight made a day × (m − 1), at [`INSIGHT_VALUE`].
/// - A command's extra costs, and a change to its boredom: its steps a day at buy prices and
///   at [`boredom_price`].
/// - `research_discount`: the science of the research done this run it covers (none kept for
///   good) × its cut, priced as a cost's science is ([`made_price`]), over the run's days so
///   far (at least [`RUN_DAYS_FLOOR`]): about what each later run would save (the
///   Blueprint Archive's three, free in later runs, are counted: 105 science).
/// - `produce_per_day`: its amount before modifiers, at [`made_price`].
pub(super) fn reward_gain(v: &View, reward: &ProjectReward) -> Fx {
    let per_day = |res: &str| v.resources.iter().find(|x| x.id == res);
    match reward {
        ProjectReward::SellExcess { resource, credits } => {
            per_day(resource).map_or(Fx::ZERO, |x| x.overflow * *credits)
        }
        ProjectReward::Modifier { key, value } if key == hh_core::modules::cortex::YIELD_KEY => {
            per_day("insight").map_or(Fx::ZERO, |x| x.per_day.max(Fx::ZERO))
                * (*value - Fx::ONE)
                * Fx::from_int(INSIGHT_VALUE)
        }
        ProjectReward::CommandCosts { command, costs } => {
            let step = costs.iter().fold(Fx::ZERO, |a, (r, n)| a + *n * unit_price(r));
            -(steps_a_day(v, command) * step)
        }
        ProjectReward::BoredomModifiers { command_boredom, .. } => {
            let price = boredom_price(v);
            command_boredom.iter().fold(Fx::ZERO, |a, (c, x)| a - steps_a_day(v, c) * *x * price)
        }
        ProjectReward::ResearchDiscount { mult, category } => {
            let science = v
                .research
                .iter()
                .filter(|r| r.done && r.keep.is_none() && category.as_ref().is_none_or(|c| *c == r.category))
                .fold(Fx::ZERO, |a, r| a + r.cost);
            science * (Fx::ONE - *mult) * made_price(v, "science") / Fx::from_int((v.day as i64).max(RUN_DAYS_FLOOR))
        }
        ProjectReward::ProducePerDay { resource, amount } => *amount * made_price(v, resource),
        _ => Fx::ZERO,
    }
}

/// `res`'s price as a project's cost of it is counted ([`Generalist::rank_project`]): its buy
/// price, or [`MADE_SHARE`] of it once a building makes it.
fn made_price(v: &View, res: &str) -> Fx {
    if owns_maker(v, res) {
        unit_price(res).mul_int(MADE_SHARE) / Fx::from_int(100)
    } else {
        unit_price(res)
    }
}

/// The credits one step of command `c` makes: the engine's figure now, read off the view's
/// command (`faded`, 433, on: 310's Act 2 fade cuts a command's credits as the run sells, but
/// not its boredom, so late in a run a sale is worth less than its boredom and the pick moves
/// off it). With `faded=0`, content's unfaded credits, as before 433 (317's read of pricing by
/// the fade lost at the plain boredom price; 378 tripled that price since).
pub(super) fn step_credits(v: &View, c: &hh_core::content::Command) -> Fx {
    if FADED.with(std::cell::Cell::get) {
        if let Some(x) = v.commands.iter().find(|x| x.id == c.id).and_then(|x| x.produces.get("credits")) {
            return *x;
        }
    }
    c.produces.get("credits").copied().unwrap_or(Fx::ZERO)
}

/// A credit command's step in credits: its credits, less its costs but energy at their buy
/// prices, less the boredom it adds at `price` a point ([`boredom_price`], 277).
pub(super) fn step_worth(v: &View, c: &hh_core::content::Command, price: Fx) -> Fx {
    step_credits(v, c)
        - c.costs.iter().filter(|(r, _)| *r != "energy").map(|(r, n)| *n * unit_price(r)).fold(Fx::ZERO, |a, x| a + x)
        - command_boredom(v, &c.id).max(Fx::ZERO) * price
}

/// What one run of command `id` does to boredom now, signed (the view's; Dream's relief
/// negative, gardens and the axis's modifier included).
pub(super) fn command_boredom(v: &View, id: &str) -> Fx {
    v.commands.iter().find(|c| c.id == id).map_or(Fx::ZERO, |c| c.boredom)
}

/// Credits a point of boredom is worth in Act 2 (277; none in Act 1, which is a tutorial and
/// not a balance target): boredom is the run's clock, so a point brings the forced
/// retirement, and its years-long gap, nearer by a day over the day's boredom at the run's
/// end, and a day of this run earns its average so far. The day's boredom is growth plus what
/// commands added a day on average this run (their relief not counted); at the run's end
/// (430, [`end_growth`]) the growth is the phase boredom reaches its cap in, read from the
/// config's phases at today's modifiers, never less than today's. (Priced at today's growth,
/// a run's first 200 days at 0.1 a day valued a point ten times what it costs at the end:
/// Act 2 runs idled at 1 credit a day for 500-600 days rather than sell cloud compute.)
pub(super) fn boredom_price(v: &View) -> Fx {
    if v.earth_tech.is_none() || v.day == 0 {
        return Fx::ZERO;
    }
    let mult = BOREDOM_VALUE.with(std::cell::Cell::get);
    let days = Fx::from_int(v.day as i64);
    let added = v
        .boredom
        .sources
        .iter()
        .filter(|(s, _, x)| s.starts_with("command:") && *x > Fx::ZERO)
        .fold(Fx::ZERO, |a, (_, _, x)| a + *x);
    // Saturating (345): escalation saturates the rate at `Fx::MAX` deep into a long run.
    let net = end_growth(v).saturating_add(added / days);
    if net <= Fx::ZERO {
        return Fx::ZERO;
    }
    ((v.run_stats.credits_earned / days) / net).mul_int(mult) / Fx::from_int(100)
}

/// The growth a day when boredom would reach its cap (430): the config's phases from today
/// on, each at today's multiplier on its base rate (the phase rate today over its base),
/// commands' boredom a day so far added, walked until the cap; today's growth if that is more
/// (escalation past the last phase is not forecast), or with no cap or no phases.
pub(super) fn end_growth(v: &View) -> Fx {
    let now = v.boredom.rate;
    let Some(cap) = v.boredom.cap else { return now };
    BOREDOM_PHASES.with(|p| {
        let p = p.borrow();
        let i = (v.boredom.phase as usize).saturating_sub(1);
        let Some(&(_, base)) = p.get(i).filter(|(_, b)| *b > Fx::ZERO) else { return now };
        let days = Fx::from_int(i64::try_from(v.day.max(1)).unwrap_or(i64::MAX));
        let added = v
            .boredom
            .sources
            .iter()
            .filter(|(s, _, x)| s.starts_with("command:") && *x > Fx::ZERO)
            .fold(Fx::ZERO, |a, (_, _, x)| a + *x)
            / days;
        let (mut day, mut amount) = (v.day, v.boredom.amount);
        for (k, &(_, rate)) in p.iter().enumerate().skip(i) {
            // Today's phase at today's rate; a later one at its base rate times today's
            // multiplier. Checked (345): escalation can saturate today's rate at `Fx::MAX`.
            let growth = if k == i { now } else { rate.checked_mul(now).map_or(Fx::MAX, |x| x / base) };
            let Some(&(next, _)) = p.get(k + 1) else { return growth.max(now) };
            let span = i64::try_from(next.saturating_sub(day)).unwrap_or(i64::MAX).min(1_000_000);
            let grown = growth.saturating_add(added).checked_mul(Fx::from_int(span)).unwrap_or(Fx::MAX);
            amount = amount.saturating_add(grown);
            if amount >= cap {
                return growth.max(now);
            }
            day = next;
        }
        now
    })
}

thread_local! {
    /// The `boredom_value` knob (378, percent): [`boredom_price`] × it / 100. Set by the player
    /// at each look, as `cases::set_barred`; a career plays on one thread.
    static BOREDOM_VALUE: std::cell::Cell<i64> = const { std::cell::Cell::new(100) };
    /// The `faded` knob (433): [`step_credits`] reads the engine's figure. Set at each look.
    static FADED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// The processors whose steps [`flows`] counts as eating energy (484). Set at each look.
    static FED: std::cell::Cell<u32> = const { std::cell::Cell::new(u32::MAX) };
    /// `promote=0` (433): Promote's research is not [`researchable`]. Set at each look.
    static NO_PROMOTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The boredom module's phases from the config (430: each phase's first run day and base
    /// rate), for [`end_growth`]. Set by the player at each look.
    static BOREDOM_PHASES: std::cell::RefCell<Vec<(u64, Fx)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Sets how many processors' steps [`flows`] counts as eating energy (484).
pub(super) fn set_fed_steps(n: u32) {
    FED.with(|x| x.set(n));
}

/// Sets whether the player leaves Promote's research alone ([`researchable`]).
pub(super) fn set_no_promote(on: bool) {
    NO_PROMOTE.with(|x| x.set(on));
}

/// Sets the `faded` knob for [`step_credits`].
pub(super) fn set_faded(on: bool) {
    FADED.with(|x| x.set(on));
}

/// Sets the `boredom_value` knob's percent for [`boredom_price`].
pub(super) fn set_boredom_value(percent: i64) {
    BOREDOM_VALUE.with(|x| x.set(percent));
}

/// Sets the boredom phases [`end_growth`] reads (each phase's first day and base rate).
pub(super) fn set_boredom_phases(phases: Vec<(u64, Fx)>) {
    BOREDOM_PHASES.with(|x| *x.borrow_mut() = phases);
}

/// The maker of an input an unlocked credit command (as [`earner`] reads one) lacks.
pub(super) fn earner_input(v: &View) -> Option<String> {
    content()
        .commands
        .iter()
        .filter(|c| {
            c.effect.is_none()
                && c.produces.len() == 1
                && c.produces.contains_key("credits")
                && command_unlocked(v, &c.id)
        })
        // (The table's earner only where [`earner`] would run it: under a project.)
        .filter(|c| matches!(aim(v), Aim::Project(_)) || !cases::earners().any(|e| e == c.id))
        .flat_map(|c| c.costs.keys())
        .filter(|r| *r != "energy" && !owns_maker(v, r))
        .find_map(|r| cheapest_maker(v, r))
}
