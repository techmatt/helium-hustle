//! **projects**: big builds that drain resources over time at player-set
//! rates. A row's `scope` says where its progress and completions live: the
//! run, the timeline (the career) or forever (docs/rules/projects.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Amounts, Project, ProjectReward, Scope};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, ProjectBook};

use super::economy::{CREDITS, ENERGY, SCIENCE};

pub static DEF: ModuleDef = ModuleDef {
    id: "projects",
    variants: &[VariantDef {
        name: "drain",
        params: &[
            param("credits_per_day", K::Fx, Some(("0.000001", "1000000")), "the most credits a project takes a day"),
            param(
                "other_divisor",
                K::Int,
                Some(("1", "1000")),
                "the most of each other resource (not credits or energy) a project takes a day is the most credits (War Footing's in it) over this",
            ),
            param("energy_per_day", K::Fx, Some(("0.000001", "1000000")), "the most energy a project takes a day"),
            param(
                "rank_fund_divisor",
                K::Int,
                Some(("1", "100")),
                "a project opened at ideology rank N funds at rank N over this, rounded down",
            ),
            param(
                "ship_price_mult",
                K::Fx,
                Some(("0.000001", "1000")),
                "every Ships-group project's every cost is its row's times this (327: one price per strength for the player's ships)",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub credits_per_day: Fx,
    pub other_divisor: i64,
    pub energy_per_day: Fx,
    pub rank_fund_divisor: i64,
    pub ship_price_mult: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            credits_per_day: mc.fx("credits_per_day"),
            other_divisor: mc.int("other_divisor"),
            energy_per_day: mc.fx("energy_per_day"),
            rank_fund_divisor: mc.int("rank_fund_divisor"),
            ship_price_mult: mc.fx("ship_price_mult"),
        })
    }
}

/// The book a scope's progress and completions live in.
pub fn book(g: &GameState, scope: Scope) -> &ProjectBook {
    match scope {
        Scope::Timeline => &g.career.projects,
        Scope::Forever => &g.career.forever_projects,
    }
}

fn book_mut(g: &mut GameState, scope: Scope) -> &mut ProjectBook {
    match scope {
        Scope::Timeline => &mut g.career.projects,
        Scope::Forever => &mut g.career.forever_projects,
    }
}

/// How many times the project has completed in its scope.
pub fn completions(g: &GameState, p: &Project) -> u32 {
    book(g, p.scope).completions.get(&p.id).copied().unwrap_or(0)
}

/// Completed at least once in its scope (an unknown id: no).
pub fn completed(g: &GameState, id: &str) -> bool {
    content().project(id).is_some_and(|p| completions(g, p) > 0)
}

/// The rewards of every completed project, in content order (the order their
/// multipliers apply in, so the products floor the same way everywhere).
pub fn live_rewards(g: &GameState) -> impl Iterator<Item = &'static ProjectReward> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, _)| p.rewards.iter())
}

/// Every project completed in its scope, with its completions, in content order (305: read
/// from the books' entries, a few, not looked up for every project on every ask).
fn completed_in_order(g: &GameState) -> Vec<(&'static Project, u32)> {
    let c = content();
    let mut done: Vec<(usize, u32)> = Vec::new();
    for scope in [Scope::Timeline, Scope::Forever] {
        for (id, &n) in &book(g, scope).completions {
            // A project's count is its own scope's book's (`completions`).
            if let Some(i) = c.project_position(id).filter(|&i| n > 0 && c.projects[i].scope == scope) {
                done.push((i, n));
            }
        }
    }
    done.sort_unstable();
    done.into_iter().map(|(i, n)| (&c.projects[i], n)).collect()
}

/// A completed project's multiplier reward, stacked per completion by the
/// bonus-stacking ruling: one source's bonuses add, so `n` completions of a
/// ×`v` reward give `1 + (v − 1) × n` (a one-off row: `v`).
pub fn stacked(v: Fx, n: u32) -> Fx {
    (Fx::ONE + (v - Fx::ONE).mul_int(i64::from(n))).max(Fx::ZERO)
}

/// Like [`live_rewards`], with each reward's project.
pub fn live_rewards_of(g: &GameState) -> impl Iterator<Item = (&'static Project, &'static ProjectReward)> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, _)| p.rewards.iter().map(move |r| (p, r)))
}

/// What completed projects add to Earth's own research a day (444, `earth_research_per_day`),
/// each with its amount times its completions, in content order.
pub fn earth_research(g: &GameState) -> Vec<(&'static Project, Fx)> {
    amounts(g, |r| match r {
        ProjectReward::EarthResearchPerDay { amount } => Some(*amount),
        _ => None,
    })
}

/// What completed projects add to Focus's share (448, `focus_add`), each with its amount
/// times its completions, in content order.
pub fn focus_added(g: &GameState) -> Vec<(&'static Project, Fx)> {
    amounts(g, |r| match r {
        ProjectReward::FocusAdd { amount } => Some(*amount),
        _ => None,
    })
}

/// Each completed project's reward `amount` picks, times its completions, in content order.
fn amounts(g: &GameState, amount: impl Fn(&ProjectReward) -> Option<Fx>) -> Vec<(&'static Project, Fx)> {
    let mut v = Vec::new();
    for (p, n) in completed_in_order(g) {
        v.extend(p.rewards.iter().filter_map(&amount).map(|a| (p, a.mul_int(i64::from(n)))));
    }
    v
}

/// Like [`live_rewards`], with each reward's project's completion count.
pub fn live_rewards_counted(g: &GameState) -> impl Iterator<Item = (&'static ProjectReward, u32)> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, n)| p.rewards.iter().map(move |r| (r, n)))
}

/// Done for good in its scope: completed, and not repeatable (a repeatable one never is).
/// A `fund <project>` line then sets no rate.
pub fn finished(g: &GameState, p: &Project) -> bool {
    p.repeat.is_none() && completions(g, p) > 0
}

/// Fundable now: its `unlock` holds and it is not done (a repeatable one is
/// never done).
pub fn unlocked(r: &Rules, g: &GameState, p: &Project) -> bool {
    (p.repeat.is_some() || completions(g, p) == 0) && super::events::holds(r, g, &p.id, &p.unlock)
}

/// The next completion's cost of one resource: the row's cost times
/// `cost_growth` once per completion so far, ÷ the talents' contribution factor.
pub fn cost(r: &Rules, g: &GameState, p: &Project, resource: &str) -> Fx {
    cost_after(r, g, p, resource, completions(g, p))
}

/// The talents' factor on what each unit of `resource` contributes to a project
/// (`project_titanium_mult`, `project_science_mult`, `project_circuits_mult`; 1 for the rest):
/// a cost is ÷ it, so a unit pays for that many units of the row's cost.
pub fn contribution_mult(r: &Rules, g: &GameState, resource: &str) -> Fx {
    match resource {
        "titanium" => crate::modifiers::modifier(r, g, "project_titanium_mult"),
        SCIENCE => crate::modifiers::modifier(r, g, "project_science_mult"),
        "circuits" => crate::modifiers::modifier(r, g, "project_circuits_mult"),
        _ => Fx::ONE,
    }
}

/// The first completion's cost of one resource: the row's (a Ships-group row's times
/// `ship_price_mult`, 327), or the debug override's (`Cheat::ProjectCosts`).
fn base_cost(r: &Rules, g: &GameState, p: &Project, resource: &str) -> Fx {
    let row = || {
        let c = p.costs.get(resource).copied().unwrap_or(Fx::ZERO);
        if p.is_ship() {
            c * r.p.projects.ship_price_mult
        } else {
            c
        }
    };
    g.cost_overrides.get(&p.id).and_then(|m| m.get(resource)).copied().unwrap_or_else(row)
}

/// One resource's cost of the completion that follows `done` completions:
/// the row's cost times `cost_growth` once per completion before it, ÷
/// [`contribution_mult`].
pub fn cost_after(r: &Rules, g: &GameState, p: &Project, resource: &str, done: u32) -> Fx {
    let c = grown(p, base_cost(r, g, p, resource), done);
    let m = contribution_mult(r, g, resource);
    if m == Fx::ONE || c == Fx::MAX {
        c
    } else {
        c / m
    }
}

fn grown(p: &Project, base: Fx, done: u32) -> Fx {
    let Some(rep) = &p.repeat else { return base };
    rep.cost_growth.pow_int(i64::from(done)).and_then(|f| base.checked_mul(f)).unwrap_or(Fx::MAX)
}

/// Every cost of the next completion.
pub fn costs(r: &Rules, g: &GameState, p: &Project) -> Amounts {
    p.costs.keys().map(|res| (res.clone(), cost(r, g, p, res))).collect()
}

/// The modifier key on the most a project takes a day (War Footing's).
pub const RATE_KEY: &str = "project_rate_mult";

/// The funding cap at multiplier `mult`: `credits_per_day` for credits, `energy_per_day` for
/// energy (300), and for every other resource the credits' most over `other_divisor`. Divided
/// last (499), so 40 / 3 a day at +50% is 20 exactly, not a step under.
pub fn funding_cap(r: &Rules, resource: &str, mult: Fx) -> Fx {
    match resource {
        CREDITS => r.p.projects.credits_per_day * mult,
        ENERGY => r.p.projects.energy_per_day * mult,
        _ => (r.p.projects.credits_per_day * mult).mul_ratio(1, r.p.projects.other_divisor),
    }
}

/// The most of a resource the project may take a day: the funding cap
/// ([`funding_cap`] × `project_rate_mult`: War Footing), and on a row with `min_days` at most its cost over those
/// days, rounded up a step when inexact, so funding at the most takes no fewer than
/// `min_days`.
pub fn max_rate(r: &Rules, g: &GameState, p: &Project, resource: &str) -> Fx {
    let cap = funding_cap(r, resource, crate::modifiers::modifier(r, g, RATE_KEY));
    let Some(min_days) = p.min_days else { return cap };
    let cost = cost(r, g, p, resource);
    let days = i64::from(min_days);
    let floor = cost.mul_ratio(1, days);
    cap.min(if floor.mul_int(days) < cost { floor.plus_steps(1) } else { floor })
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

/// Progress toward the next completion, by resource.
pub fn progress<'a>(g: &'a GameState, p: &Project) -> Option<&'a BTreeMap<String, Fx>> {
    book(g, p.scope).progress.get(&p.id)
}

fn paid(g: &GameState, p: &Project, resource: &str) -> Fx {
    progress(g, p).and_then(|m| m.get(resource)).copied().unwrap_or(Fx::ZERO)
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
        let rate = supplied(g, p, res).saturating_add(excess_rate(g, p, res));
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

/// (409) The cost lines already paid in full toward the next completion, in cost order: each
/// draws nothing (its rate is kept for the next completion) and excess production skips it;
/// the card shows "✓ Funded" on it in place of its rate.
pub fn funded_lines<'a>(r: &Rules, g: &GameState, p: &'a Project) -> Vec<&'a str> {
    p.costs.keys().map(String::as_str).filter(|res| funded(r, g, p, res)).collect()
}

/// One cost is paid in full toward the next completion.
pub fn funded(r: &Rules, g: &GameState, p: &Project, resource: &str) -> bool {
    paid(g, p, resource) >= cost(r, g, p, resource)
}

/// (470) What a project costs, by resource id, in content's resource order.
pub fn cost_ids(p: &Project) -> Vec<&'static str> {
    content().resources.iter().map(|x| x.id.as_str()).filter(|id| p.costs.contains_key(*id)).collect()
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
fn end_rates(g: &mut GameState, id: &str) {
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
fn end_until(g: &mut GameState, id: &str, n: u32) {
    let Some(until) = g.run.project_until.get(id).cloned() else { return };
    for (res, _) in until.iter().filter(|(_, end)| **end <= n) {
        remove_rate(g, id, res);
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

/// One project's claim on a resource: the most it may take of it today (its rate) and all it
/// still owes. It asks for the smaller.
struct Ask {
    project: &'static Project,
    rate: Fx,
    owed: Fx,
}

impl Ask {
    fn ask(&self) -> Fx {
        self.rate.min(self.owed)
    }
}

/// What `asks` ask for in all.
fn asked(asks: &[Ask]) -> Fx {
    asks.iter().fold(Fx::ZERO, |s, a| s.saturating_add(a.ask()))
}

/// (504, Matt; 516) What each of `asks` gets of `stock`, and the share of its rate that is when
/// the stock is short (`None`: all it asked for). A short stock pays every project the same share
/// of its rate, at most what it still owes: one that owes less is paid off, and what it leaves is
/// shared among the rest by the same rule. (Shared by what is asked, a project's last days would
/// each pay the same part of a shrinking remainder, and never end.) No project comes before
/// another. Shares round down; the steps that leaves go first to lines otherwise one step short
/// of paid (from the largest take once they run out), then one each in the order given, which
/// callers make the projects' ids. Never over `stock`, and under it only by steps that would
/// leave a line one short.
fn share(asks: &[Ask], stock: Fx) -> (Vec<Fx>, Option<Fx>) {
    let stock = stock.max(Fx::ZERO);
    if asked(asks) <= stock {
        return (asks.iter().map(Ask::ask).collect(), None);
    }
    // Paid off, those that owe no more than their share: each raises the rest's share, so until
    // a pass finds none.
    let mut paid_off = vec![false; asks.len()];
    let (left, rates) = loop {
        let (mut left, mut rates) = (stock, Fx::ZERO);
        for (a, done) in asks.iter().zip(&paid_off) {
            if *done {
                left -= a.owed;
            } else {
                rates = rates.saturating_add(a.rate);
            }
        }
        let mut found = false;
        for (a, done) in asks.iter().zip(&mut paid_off) {
            if !*done && a.owed <= a.rate.mul_ratio(left.steps(), rates.steps()) {
                *done = true;
                found = true;
            }
        }
        if !found {
            break (left, rates);
        }
    };
    let part = |a: &Ask| a.rate.mul_ratio(left.steps(), rates.steps());
    let mut out: Vec<Fx> = asks.iter().zip(&paid_off).map(|(a, done)| if *done { a.owed } else { part(a) }).collect();
    let mut left_over = out.iter().fold(stock, |s, x| s - *x);
    for i in 0..asks.len() {
        if asks[i].owed - out[i] != Fx::EPSILON {
            continue;
        }
        if left_over > Fx::ZERO {
            left_over -= Fx::EPSILON;
        } else {
            let spare = |j: &usize| out[*j] > Fx::ZERO && asks[*j].owed - out[*j] > Fx::EPSILON;
            let Some(j) = (0..asks.len()).filter(spare).max_by_key(|j| out[*j]) else { break };
            out[j] -= Fx::EPSILON;
        }
        out[i] += Fx::EPSILON;
    }
    let two = Fx::EPSILON + Fx::EPSILON;
    for (a, x) in asks.iter().zip(&mut out) {
        if left_over > Fx::ZERO && *x < a.ask() && a.owed - *x > two {
            *x += Fx::EPSILON;
            left_over -= Fx::EPSILON;
        }
    }
    (out, Some(left / rates))
}

/// Every project by id: the order the day's funding goes through them in, so where a row
/// stands in the content file changes nothing (504).
pub(crate) fn by_id() -> &'static [&'static Project] {
    static SORTED: std::sync::OnceLock<Vec<&'static Project>> = std::sync::OnceLock::new();
    SORTED.get_or_init(|| {
        let mut all: Vec<&'static Project> = content().projects.iter().collect();
        all.sort_by(|a, b| a.id.cmp(&b.id));
        all
    })
}

/// Each day (after programs): every funded, unlocked project asks for its rate of each
/// resource, at most what it still owes; a stock that can't cover all it is asked for is
/// shared by those rates ([`share`]). Then each whose every cost is met completes. (425) So does an unlocked
/// one with progress and no rate set: a new run (rates are the run's) or a cost that fell
/// under what is paid (a talent's contribution factor) can leave every line paid with nothing
/// to drain. What is open and owed is read before anything is taken, and what is paid up
/// before anything completes (504).
pub fn drain(r: &Rules, g: &mut GameState) {
    g.run.project_short.clear();
    g.run.project_share.clear();
    let begun = |p: &Project| g.run.project_rates.contains_key(&p.id) || progress(g, p).is_some_and(|m| !m.is_empty());
    let open: Vec<&'static Project> = by_id().iter().copied().filter(|p| begun(p) && unlocked(r, g, p)).collect();
    let mut asks: BTreeMap<String, Vec<Ask>> = BTreeMap::new();
    for &project in &open {
        for (res, &rate) in g.run.project_rates.get(&project.id).into_iter().flatten() {
            let owed = cost(r, g, project, res) - paid(g, project, res);
            if rate.min(owed) > Fx::ZERO {
                asks.entry(res.clone()).or_default().push(Ask { project, rate, owed });
            }
        }
    }
    let mut took: BTreeMap<String, BTreeMap<String, Fx>> = BTreeMap::new();
    for (res, asks) in asks {
        let stock = g.amount(&res).max(Fx::ZERO);
        let total = asked(&asks);
        let (takes, part) = share(&asks, stock);
        if let Some(part) = part {
            // Funding the stock couldn't cover counts as unmet demand (the day's rate).
            let u = g.run.today.unmet.entry(res.clone()).or_insert(Fx::ZERO);
            *u = u.saturating_add(total - stock);
            g.run.project_share.insert(res.clone(), part);
        }
        for (a, take) in asks.iter().zip(takes) {
            if take < a.ask() {
                g.run.project_short.entry(a.project.id.clone()).or_default().insert(res.clone(), take);
            }
            if take > Fx::ZERO {
                pay_in(g, a.project, &res, take);
                took.entry(a.project.id.clone()).or_default().insert(res.clone(), take);
            }
        }
    }
    for p in finish_paid(r, g, &open) {
        if let Some(m) = took.remove(&p.id) {
            g.run.today.project_took.insert(p.id.clone(), m);
        }
    }
}

/// Each of `projects` whose progress meets every cost completes: which do is read before the
/// first one completes, so none changes another's. Gives those that did.
fn finish_paid(r: &Rules, g: &mut GameState, projects: &[&'static Project]) -> Vec<&'static Project> {
    let done: Vec<&'static Project> =
        projects.iter().copied().filter(|p| p.costs.keys().all(|res| funded(r, g, p, res))).collect();
    for p in &done {
        complete(g, p);
    }
    done
}

/// `take` of `res` paid into `p`: consumed under `projects` and added to its progress.
fn pay_in(g: &mut GameState, p: &Project, res: &str, take: Fx) {
    g.consume("projects", res, take);
    let book = book_mut(g, p.scope);
    *book.progress.entry(p.id.clone()).or_default().entry(res.to_string()).or_insert(Fx::ZERO) += take;
}

/// (299) At the day's clamp, with "Send excess production to projects" on: what the clamp
/// would cut of each resource (`over`: the stock past `keep`, `economy::kept` read before
/// any take) goes to open projects that still owe it, each asking for what it may still take
/// today: its most a day less what its set rate took (the actual rate; 516: or, completed by
/// today's drain, all that drain took), at most what it owes.
/// The funded ones (any rate set, on whatever resource) come first, and only what is past all
/// they ask for goes on to the rest (506, Matt); too little for either group is shared in it as
/// the drain shares a short stock ([`share`]). Never below `keep`, so never below the cap;
/// credits and science have no cap and get none. A project paid in full completes here.
/// Returns what was taken of each resource.
pub fn fund_excess(r: &Rules, g: &mut GameState, over: &BTreeMap<String, Fx>) -> BTreeMap<String, Fx> {
    g.run.project_excess.clear();
    let mut taken: BTreeMap<String, Fx> = BTreeMap::new();
    if g.career.excess_off || over.values().all(|v| *v <= Fx::ZERO) {
        return taken;
    }
    let excess = |res: &str| over.get(res).copied().unwrap_or(Fx::ZERO);
    // A project that costs none of today's excess is passed over before its unlock (a
    // condition, the dear part) is read (305).
    let open: Vec<&'static Project> = by_id()
        .iter()
        .copied()
        .filter(|p| p.costs.keys().any(|res| excess(res) > Fx::ZERO) && unlocked(r, g, p))
        .collect();
    let mut asks: BTreeMap<&'static str, Vec<Ask>> = BTreeMap::new();
    for &project in &open {
        for res in project.costs.keys().filter(|res| excess(res) > Fx::ZERO) {
            let owed = cost(r, g, project, res) - paid(g, project, res);
            let took = g.run.today.project_took.get(&project.id).and_then(|m| m.get(res)).copied();
            let used = actual_rate(g, project, res).max(took.unwrap_or(Fx::ZERO));
            let rate = max_rate(r, g, project, res) - used;
            if rate.min(owed) > Fx::ZERO {
                asks.entry(res).or_default().push(Ask { project, rate, owed });
            }
        }
    }
    for (res, asks) in asks {
        let (funded, rest): (Vec<Ask>, Vec<Ask>) =
            asks.into_iter().partition(|a| g.run.project_rates.contains_key(&a.project.id));
        // Less all they ask for, not all they took: a step `share` leaves over isn't passed on.
        let left = excess(res) - asked(&funded);
        for (group, stock) in [(funded, excess(res)), (rest, left)] {
            for (a, take) in group.iter().zip(share(&group, stock).0) {
                if take > Fx::ZERO {
                    pay_in(g, a.project, res, take);
                    g.run.project_excess.entry(a.project.id.clone()).or_default().insert(res.to_string(), take);
                    *taken.entry(res.to_string()).or_insert(Fx::ZERO) += take;
                }
            }
        }
    }
    let fed: Vec<&'static Project> = open.into_iter().filter(|p| g.run.project_excess.contains_key(&p.id)).collect();
    finish_paid(r, g, &fed);
    taken
}

/// Sets "Send excess production to projects" (299; on by default, a career setting).
pub fn set_excess(g: &mut GameState, on: bool) {
    g.career.excess_off = !on;
    if !on {
        g.run.project_excess.clear();
    }
}

/// One more completion: the count rises, progress starts over, a project done
/// for good drops its rates (a repeatable one keeps them, but 466 for those a `fund ... up to
/// N` line set, which end with the N-th), and its starting research counts as bought at once.
fn complete(g: &mut GameState, p: &Project) {
    let book = book_mut(g, p.scope);
    *book.completions.entry(p.id.clone()).or_insert(0) += 1;
    book.progress.remove(&p.id);
    if p.repeat.is_none() {
        end_rates(g, &p.id);
    } else {
        end_until(g, &p.id, completions(g, p));
    }
    grant_starting_research(g);
    grant_ships(g, p);
    grant_land(g, p);
    g.note("project", &p.id);
}

/// (515) A completed project's `land_owned_add` rewards, once a completion: that share of the
/// land owned now (free plus built on), rounded down to whole land, as free land.
fn grant_land(g: &mut GameState, p: &Project) {
    for rw in &p.rewards {
        if let ProjectReward::LandOwnedAdd { share } = rw {
            let land = (super::economy::land_owned(g) * *share).floor_whole();
            g.add(super::economy::LAND, land);
            g.track(&format!("project:{}", p.id), super::economy::LAND, land, Fx::ZERO);
        }
    }
}

/// A completed project's `ship` rewards join the timeline's fleet at Earth, one each a
/// completion (248: AEGIS; 299: a Ships-group row's every completion adds one). Not rebuilt
/// if lost; a fall takes it with the fleet.
fn grant_ships(g: &mut GameState, p: &Project) {
    for rw in &p.rewards {
        if let ProjectReward::Ship { ship } = rw {
            add_ship(g, ship);
        }
    }
}

/// One warship of `kind` joins the timeline's fleet at Earth, at full hull, today.
fn add_ship(g: &mut GameState, kind: &str) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    let ship = super::scouts::new_ship(kind.to_string(), t.day);
    t.swarm.ships.push(ship);
}

/// Ships-group completions this timeline (299; the `ship_built` condition).
pub fn ships_built(g: &GameState) -> u32 {
    content().projects.iter().filter(|p| p.is_ship()).map(|p| completions(g, p)).sum()
}

/// (299, A Ship of Your Own's reward, once) A second ship of the class of this timeline's
/// first Ships-group completion (the career log's, since the timeline's start) joins the
/// fleet. A class Earth's yards can't build (AEGIS, opened by no "-class" row) gives the
/// strongest class open instead (`battle::unit_strength`; the first in config order on a tie).
pub fn bonus_ship(g: &mut GameState) {
    let start = g.career.log.iter().rposition(|e| e.kind == "timeline_end").map_or(0, |i| i + 1);
    let first = g.career.log[start..]
        .iter()
        .filter(|e| e.kind == "project")
        .find_map(|e| content().project(&e.id).filter(|p| p.is_ship()));
    let Some(kind) = first.and_then(|p| {
        p.rewards.iter().find_map(|r| if let ProjectReward::Ship { ship } = r { Some(ship.clone()) } else { None })
    }) else {
        return;
    };
    let open = super::earth_tech::open_ships(g);
    let kind = if open.contains(&kind) {
        kind
    } else {
        let rules = crate::battle::shipped();
        let mut best: Option<(Fx, String)> = None;
        for s in open {
            let v = crate::battle::unit_strength(rules, &s);
            if best.as_ref().is_none_or(|(b, _)| v > *b) {
                best = Some((v, s));
            }
        }
        let Some((_, s)) = best else { return };
        s
    };
    add_ship(g, &kind);
}

/// A scenario's start: the project counts as completed (once) in its scope,
/// with no note and no grants (the caller grants starting research).
pub(crate) fn mark_completed(g: &mut GameState, id: &str) {
    let p = content().project(id).expect("a scenario's projects are checked");
    let n = book_mut(g, p.scope).completions.entry(p.id.clone()).or_insert(0);
    *n = (*n).max(1);
}

/// A live project reward holds the flag (a `flag` reward lives only while
/// its project counts as completed).
pub fn flag_live(g: &GameState, flag: &str) -> bool {
    // The projects rewarding each flag, found once (content is fixed for the process):
    // `career::flag_set` asks many times a day, each ask a scan of every project's rewards
    // before (262).
    static INDEX: std::sync::OnceLock<BTreeMap<&'static str, Vec<&'static Project>>> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut ix: BTreeMap<&'static str, Vec<&'static Project>> = BTreeMap::new();
        for p in &content().projects {
            for r in &p.rewards {
                if let ProjectReward::Flag { flag, .. } = r {
                    ix.entry(flag.as_str()).or_default().push(p);
                }
            }
        }
        ix
    });
    index.get(flag).is_some_and(|ps| ps.iter().any(|p| completions(g, p) > 0))
}

/// Every live `starting_research` reward's items count as bought this run
/// (and known to the career): at completion and at a scenario's start (a run's start grants
/// them itself, `career::new_run`).
pub fn grant_starting_research(g: &mut GameState) {
    for (_, id) in starting_research(g) {
        grant_research(g, id);
    }
}

/// The items live `starting_research` rewards give, each with its project, in content order.
pub fn starting_research(g: &GameState) -> Vec<(&'static Project, &'static str)> {
    live_rewards_of(g)
        .filter_map(
            |(p, r)| if let ProjectReward::StartingResearch { research } = r { Some((p, research)) } else { None },
        )
        .flat_map(|(p, research)| research.iter().map(move |id| (p, id.as_str())))
        .collect()
}

/// Item `id` counts as bought this run, and is known to the career.
pub(super) fn grant_research(g: &mut GameState, id: &str) {
    g.run.research.insert(id.to_string());
    g.career.researched.insert(id.to_string());
}

/// Completed projects' `command_costs` on `command` (283), summed by resource: each
/// execution's extra price.
pub fn command_costs(g: &GameState, command: &str) -> Vec<(String, Fx)> {
    // Each command's `command_costs` rewards (project, costs) in content order, found once
    // (305: asked at every command a program runs).
    type Ix = BTreeMap<&'static str, Vec<(&'static Project, &'static Amounts)>>;
    static INDEX: std::sync::OnceLock<Ix> = std::sync::OnceLock::new();
    let ix = INDEX.get_or_init(|| {
        let mut ix = Ix::new();
        for p in &content().projects {
            for r in &p.rewards {
                if let ProjectReward::CommandCosts { command: c, costs } = r {
                    ix.entry(c.as_str()).or_default().push((p, costs));
                }
            }
        }
        ix
    });
    let mut out: Vec<(String, Fx)> = Vec::new();
    for &(p, costs) in ix.get(command).map_or(&[][..], Vec::as_slice) {
        if completions(g, p) > 0 {
            out.extend(costs.iter().map(|(res, &v)| (res.clone(), v)));
        }
    }
    out
}

/// The completed project whose `replace_command` stands in for `command` (513), with the costs
/// and output it gives; the last in content order, if several did.
pub fn replaced_command(
    g: &GameState,
    command: &str,
) -> Option<(&'static Project, &'static Amounts, &'static Amounts)> {
    static GIVERS: std::sync::OnceLock<Vec<(&'static Project, &'static ProjectReward)>> = std::sync::OnceLock::new();
    let givers = GIVERS.get_or_init(|| {
        let all = content().projects.iter().flat_map(|p| p.rewards.iter().map(move |r| (p, r)));
        all.filter(|(_, r)| matches!(r, ProjectReward::ReplaceCommand { .. })).collect()
    });
    givers.iter().rev().find_map(|&(p, r)| match r {
        ProjectReward::ReplaceCommand { command: c, costs, produces } if c == command && completions(g, p) > 0 => {
            Some((p, costs, produces))
        }
        _ => None,
    })
}

/// Completed projects' `sell_excess` rewards (283), content order: (project, resource,
/// credits a unit past its cap).
pub fn sell_excess(g: &GameState) -> Vec<(&'static str, &'static str, Fx)> {
    let mut out = Vec::new();
    for (p, _) in completed_in_order(g) {
        for r in &p.rewards {
            if let ProjectReward::SellExcess { resource, credits } = r {
                out.push((p.id.as_str(), resource.as_str(), *credits));
            }
        }
    }
    out
}

/// What completed projects make this day (486, `produce_per_day`), each its amount times its
/// completions through a building's multipliers (`economy::as_produced`), as production under
/// the project's name (`project:<id>`). Energy passes ATLAS's Grid disruption as buildings'
/// does. After the buildings, so from the day after the completion; a retirement's gap plays no
/// days.
pub fn day(r: &Rules, g: &mut GameState) {
    for (p, n) in completed_in_order(g) {
        for reward in &p.rewards {
            let ProjectReward::ProducePerDay { resource, amount } = reward else { continue };
            let made = super::economy::as_produced(r, g, resource, amount.mul_int(i64::from(n)));
            super::income::produce(r, g, &format!("project:{}", p.id), resource, made);
            if resource == ENERGY {
                super::atlas::drain(g, made);
            }
        }
    }
}

/// The completed projects whose reward keeps research across runs (`starting_research`), in
/// content order, each once (429: the Research header names them).
pub fn research_keepers(g: &GameState) -> Vec<&'static Project> {
    let mut out: Vec<&'static Project> = Vec::new();
    for (p, r) in live_rewards_of(g) {
        if matches!(r, ProjectReward::StartingResearch { .. }) && !out.iter().any(|x| x.id == p.id) {
            out.push(p);
        }
    }
    out
}

/// Resources added at the start of every run from completed projects' `starting_resources`
/// (271), once each (a project done for good has one completion).
pub fn starting_resources(g: &GameState) -> Vec<(&'static Project, String, Fx)> {
    let mut out = Vec::new();
    for (p, r) in live_rewards_of(g) {
        if let ProjectReward::StartingResources { resources } = r {
            out.extend(resources.iter().map(|(res, &v)| (p, res.clone(), v)));
        }
    }
    out
}

/// Every completed project's `demand_nudge` (271), summed: each market's demand level
/// rises by it a day.
pub fn demand_nudge(g: &GameState) -> Fx {
    live_rewards(g).fold(Fx::ZERO, |s, r| if let ProjectReward::DemandNudge { amount } = r { s + *amount } else { s })
}

/// `good`'s demand factor at launch from completed projects' `demand_mult` (271), multiplied.
pub fn demand_mult(g: &GameState, good: &str) -> Fx {
    live_rewards(g).fold(Fx::ONE, |m, r| match r {
        ProjectReward::DemandMult { good: x, value } if x == good => m * *value,
        _ => m,
    })
}

/// Free buildings at the start of every run from completed projects.
pub fn starting_bonus(g: &GameState) -> Vec<(&'static Project, String, u32)> {
    // Stacked per completion (bonus stacking): n completions give n × each.
    let mut out = Vec::new();
    for (p, times) in completed_in_order(g) {
        for reward in &p.rewards {
            if let ProjectReward::StartingBuildings { buildings } = reward {
                out.extend(buildings.iter().map(|(b, &n)| (p, b.clone(), n.saturating_mul(times))));
            }
        }
    }
    out
}
