//! What a project may take and is set to take: the funding cap, the rates and programs' `fund` lines, and how
//! long it has to go. Split from `projects.rs`, whose names it shares.

use super::*;

/// The modifier key on the most a project takes a day (War Footing's).
pub const RATE_KEY: &str = "project_rate_mult";

/// The most credits `p`'s next copy takes a day, before `project_rate_mult`: `credits_per_day`, or
/// for a row with `fund_days` (550: the ships, Orbital Drydock) the copy's price in credits over
/// them, so at the most a day it is paid in about that many days whatever it costs. (The rules' own
/// price: a debug override of it moves nothing here.)
fn credits_a_day(r: &Rules, g: &GameState, p: &Project) -> Fx {
    match p.fund_days {
        None => r.p.projects.credits_per_day,
        Some(days) => next_price(g, p, CREDITS).mul_ratio(1, i64::from(days)),
    }
}

/// The row's price of `p`'s next copy in one resource, no override or talent in it.
fn next_price(g: &GameState, p: &Project, resource: &str) -> Fx {
    grown(p, row_cost(p, resource), completions(g, p))
}

/// The most of a resource project `p` may take a day, the funding cap (667): its credits' most
/// ([`credits_a_day`]), `energy_per_day` of energy and `goods_per_day` of every other resource, each
/// × `project_rate_mult` (War Footing) and then, last, rounded up to a multiple of `limit_step`.
/// On a row with `fund_days`, a cost that would take longer than the credits at that (a late Orbital
/// Drydock's propellant) takes as much as keeps it in step with them, rounded up the same way.
pub fn max_rate(r: &Rules, g: &GameState, p: &Project, resource: &str) -> Fx {
    let mult = crate::modifiers::modifier(r, g, RATE_KEY);
    let ours = &r.p.projects;
    let most = |a_day: Fx| (a_day * mult).round_up_to(ours.limit_step);
    let own = match resource {
        CREDITS => return most(credits_a_day(r, g, p)),
        ENERGY => most(ours.energy_per_day),
        _ => most(ours.goods_per_day),
    };
    if p.fund_days.is_none() {
        return own;
    }
    let credits = most(credits_a_day(r, g, p));
    let in_step = next_price(g, p, resource).mul_div(credits, next_price(g, p, CREDITS));
    own.max(in_step.round_up_to(ours.limit_step))
}

/// The rate set on `resource` of project `p` this run (0 when none).
fn rate_set(g: &GameState, p: &Project, resource: &str) -> Fx {
    g.run.project_rates.get(&p.id).and_then(|m| m.get(resource)).copied().unwrap_or(Fx::ZERO)
}

/// The rate a project actually gets of a resource: the last drain's take
/// when the stock couldn't cover the set rate, else the set rate.
pub fn actual_rate(g: &GameState, p: &Project, resource: &str) -> Fx {
    let set = rate_set(g, p, resource);
    let short = g.run.project_short.get(&p.id).and_then(|m| m.get(resource)).copied();
    short.map_or(set, |s| s.min(set))
}

/// (299) What excess production gave the project of a resource on the last day
/// ([`fund_excess`]); 0 when none.
pub fn excess_rate(g: &GameState, p: &Project, resource: &str) -> Fx {
    g.run.project_excess.get(&p.id).and_then(|m| m.get(resource)).copied().unwrap_or(Fx::ZERO)
}

/// (516) The actual rate as the estimates count it: a short take whose percentage reads 0 (under
/// 0.05% of the set rate: what rounding leaves of a stock the buildings use up) is nothing.
fn supplied(g: &GameState, p: &Project, resource: &str) -> Fx {
    let rate = actual_rate(g, p, resource);
    if rate.steps() < rate_set(g, p, resource).steps() / 2000 {
        Fx::ZERO
    } else {
        rate
    }
}

/// Days until every cost is met at the actual rates ([`actual_rate`]: the set
/// rate, or the last drain's take where the stock fell short); `None` when a
/// cost still owed gets nothing, or next to nothing ([`supplied`]).
pub fn days_to_done(r: &Rules, g: &GameState, p: &Project) -> Option<u64> {
    let mut days = 0u64;
    for res in p.costs.keys() {
        let owed = cost(r, g, p, res) - paid(g, p, res);
        if owed <= Fx::ZERO {
            continue;
        }
        // (613: on the day the Power Export Treaty completes, the last of the excess is no rate to come.)
        let excess = if sells_excess(g, res) { Fx::ZERO } else { excess_rate(g, p, res) };
        let rate = supplied(g, p, res).saturating_add(excess);
        if rate <= Fx::ZERO {
            return None;
        }
        // Whole days, rounded up: owed / rate in raw steps (no add, so a cost
        // saturated at Fx::MAX can't overflow).
        let (o, s) = (owed.steps(), rate.steps());
        let d = o / s + i64::from(o % s != 0);
        days = days.max(u64::try_from(d).unwrap_or(u64::MAX));
    }
    Some(days)
}

/// The first cost still owed that a rate is set for but the stock supplies nothing of (a
/// stalled project's card names it, 297); `None` when none.
pub fn starved<'a>(r: &Rules, g: &GameState, p: &'a Project) -> Option<&'a str> {
    p.costs.keys().map(String::as_str).find(|res| {
        let set = rate_set(g, p, res);
        cost(r, g, p, res) - paid(g, p, res) > Fx::ZERO && set > Fx::ZERO && supplied(g, p, res) <= Fx::ZERO
    })
}

/// (466) A `fund` line's rates, each at most the most a day. The last to set a rate wins, per
/// resource: the line takes over every rate it names (`want`: the project's, or 470 the one of a
/// one-resource `up to N` line), whoever set it and at the same number too. With `up_to` they end
/// with that completion ([`complete`]); a plain line's (`None`) have no end. Whether any rate
/// changed.
pub fn fund_line(
    r: &Rules,
    g: &mut GameState,
    p: &Project,
    want: &[(String, Fx)],
    up_to: Option<u32>,
) -> Result<bool, String> {
    let mut changed = false;
    for (res, rate) in want {
        let now = rate_set(g, p, res);
        if now != *rate {
            set_rate(r, g, &p.id, res, *rate)?;
            changed = true;
        }
        clear_until(g, &p.id, res);
        if let Some(n) = up_to {
            g.run.project_until.entry(p.id.clone()).or_default().insert(res.clone(), n);
        }
    }
    Ok(changed)
}

/// (470, Matt) The completion at which an `up to N` line's funding of `res` ended, if it did and no
/// rate has been set on it since: a one-resource `fund` line with no `up to` then sets nothing.
pub fn ended_at(g: &GameState, p: &Project, res: &str) -> Option<u32> {
    let end = g.run.project_until.get(&p.id).and_then(|m| m.get(res)).copied();
    end.filter(|n| completions(g, p) >= *n)
}

/// (470) A one-resource `fund` line's rate with no `up to`, at most the most a day: that resource's
/// alone, its present end kept. Whether the rate changed.
pub fn fund_one(r: &Rules, g: &mut GameState, p: &Project, res: &str, rate: Fx) -> Result<bool, String> {
    let end = g.run.project_until.get(&p.id).and_then(|m| m.get(res)).copied();
    let now = rate_set(g, p, res);
    if now == rate {
        return Ok(false);
    }
    set_rate(r, g, &p.id, res, rate)?;
    if let Some(n) = end {
        g.run.project_until.entry(p.id.clone()).or_default().insert(res.to_string(), n);
    }
    Ok(true)
}

/// The rate on `res` no longer ends with a completion.
fn clear_until(g: &mut GameState, id: &str, res: &str) {
    if let Some(m) = g.run.project_until.get_mut(id) {
        m.remove(res);
        if m.is_empty() {
            g.run.project_until.remove(id);
        }
    }
}

/// Ends all funding set on a project done for good, whoever set it. Excess production is no rate.
pub(super) fn end_rates(g: &mut GameState, id: &str) {
    g.run.project_rates.remove(id);
    g.run.project_until.remove(id);
}

/// A `fund ... up to N` line run with N complete: ends the funding set on what it names (every
/// cost, or 470 `only` one), whoever set it, and holds it ended against a one-resource line
/// ([`ended_at`]). Whether any was set.
pub fn stop(g: &mut GameState, p: &Project, only: Option<&str>) -> bool {
    let done = completions(g, p);
    let mut stopped = false;
    for res in p.costs.keys().filter(|res| only.is_none_or(|x| x == *res)) {
        stopped |= remove_rate(g, &p.id, res);
        if ended_at(g, p, res).is_none() {
            g.run.project_until.entry(p.id.clone()).or_default().insert(res.clone(), done);
        }
    }
    stopped
}

/// (478) A `fund ... 0` line on a project not open now, which keeps the rates set while it was:
/// they stop, on every cost or `only` one (whose end stays, as [`fund_one`]'s does). Whether any
/// was set.
pub fn stop_closed(g: &mut GameState, p: &Project, only: Option<&str>) -> bool {
    let mut stopped = false;
    for res in p.costs.keys().filter(|res| only.is_none_or(|x| x == *res)) {
        stopped |= remove_rate(g, &p.id, res);
        if only.is_none() {
            clear_until(g, &p.id, res);
        }
    }
    stopped
}

/// No rate on `res`. Whether one was set.
fn remove_rate(g: &mut GameState, id: &str, res: &str) -> bool {
    let Some(m) = g.run.project_rates.get_mut(id) else { return false };
    let had = m.remove(res).is_some();
    if m.is_empty() {
        g.run.project_rates.remove(id);
    }
    had
}

/// Ends the rates a `fund ... up to N` line set on project `id` whose N is at most `n`; their
/// entries in `project_until` stay (470, [`ended_at`]).
pub(super) fn end_until(g: &mut GameState, id: &str, n: u32) {
    let Some(until) = g.run.project_until.get(id).cloned() else { return };
    for (res, _) in until.iter().filter(|(_, end)| **end <= n) {
        remove_rate(g, id, res);
    }
}

/// The resources `p` is set to take the most a day of ([`max_rate`]).
pub(super) fn rates_at_most(r: &Rules, g: &GameState, p: &Project) -> Vec<String> {
    let Some(rates) = g.run.project_rates.get(&p.id) else { return Vec::new() };
    rates.iter().filter(|(res, rate)| **rate == max_rate(r, g, p, res)).map(|(res, _)| res.clone()).collect()
}

/// (550) A copy just completed: the rates that stood at the last one's most a day and are still
/// set go to the next one's, which a grown price raises (`fund_days`).
pub(super) fn raise_kept(r: &Rules, g: &mut GameState, p: &Project, at_most: &[String]) {
    for res in at_most {
        let most = max_rate(r, g, p, res);
        if let Some(rate) = g.run.project_rates.get_mut(&p.id).and_then(|m| m.get_mut(res)) {
            *rate = most;
        }
    }
}

/// Sets how much of `resource` a project takes per day (0 stops it). The rate has no end: a
/// `fund ... up to N` line's on it goes (466).
pub fn set_rate(r: &Rules, g: &mut GameState, id: &str, resource: &str, rate: Fx) -> Result<(), String> {
    let p = content().project(id).ok_or_else(|| format!("project: unknown project {id:?}"))?;
    if !unlocked(r, g, p) {
        return Err(format!("project {}: not available", p.name));
    }
    if !p.costs.contains_key(resource) {
        let shown = content().resource(resource).map_or(resource, |x| x.name.as_str());
        return Err(format!("project {}: takes no {shown}", p.name));
    }
    let max = max_rate(r, g, p, resource);
    if rate.is_negative() || rate > max {
        return Err(format!("project {}: rate must be 0..={max}", p.name));
    }
    let rates = g.run.project_rates.entry(p.id.clone()).or_default();
    if rate == Fx::ZERO {
        rates.remove(resource);
    } else {
        rates.insert(resource.to_string(), rate);
    }
    if rates.is_empty() {
        g.run.project_rates.remove(&p.id);
    }
    clear_until(g, &p.id, resource);
    Ok(())
}

/// Sets "Send excess production to projects" (299; on by default, a career setting).
pub fn set_excess(g: &mut GameState, on: bool) {
    g.career.excess_off = !on;
    if !on {
        g.run.project_excess.clear();
    }
}
