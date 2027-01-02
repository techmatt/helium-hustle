//! **projects**: big builds that drain resources over time at player-set
//! rates. A row's `scope` says where its progress and completions live: the
//! run, the timeline (the career) or forever (docs/rules/projects.md). Here: the books and the costs;
//! `projects/funding.rs` the rates and `fund` lines, `drain.rs` the day's drain and completion,
//! `rewards.rs` what a completed project gives, all re-exported.

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Amounts, Project, ProjectReward, Scope};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, ProjectBook};

use super::economy::{CREDITS, ENERGY, SCIENCE};

mod drain;
mod funding;
mod rewards;
pub use drain::*;
pub use funding::*;
pub use rewards::*;

pub static DEF: ModuleDef = ModuleDef {
    id: "projects",
    variants: &[VariantDef {
        name: "drain",
        params: &[
            param("credits_per_day", K::Fx, Some(("0.000001", "1000000")), "the most credits a project takes a day (a row with fund_days has its own)"),
            param("goods_per_day", K::Fx, Some(("0.000001", "1000000")), "the most of each other resource (not credits or energy) a project takes a day"),
            param("energy_per_day", K::Fx, Some(("0.000001", "1000000")), "the most energy a project takes a day"),
            param("limit_step", K::Fx, Some(("0.000001", "1000")), "each of a project's most a day is rounded up to the next multiple of this, last (War Footing's in it)"),
            param(
                "rank_fund_divisor",
                K::Int,
                Some(("1", "100")),
                "a project opened at ideology rank N funds at rank N over this, rounded down",
            ),
            param("reserve_stops", K::IntList, Some(("0", "1000000000")), "the stops of the slider for a reserve of a resource with no storage limit (credits, science), from 0 up"),
            param("reserve_step", K::Int, Some(("1", "100")), "the steps of every other reserve's slider, in percent of storage"),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub credits_per_day: Fx,
    pub goods_per_day: Fx,
    pub energy_per_day: Fx,
    pub limit_step: Fx,
    pub rank_fund_divisor: i64,
    pub reserve_stops: Vec<i64>,
    pub reserve_step: i64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let reserve_stops = mc.int_list("reserve_stops");
        if reserve_stops.first() != Some(&0)
            || reserve_stops.last() == Some(&0)
            || !reserve_stops.is_sorted_by(|a, b| a < b)
        {
            return Err("projects.reserve_stops: two stops or more, from 0, rising".into());
        }
        Ok(Params {
            credits_per_day: mc.fx("credits_per_day"),
            goods_per_day: mc.fx("goods_per_day"),
            energy_per_day: mc.fx("energy_per_day"),
            limit_step: mc.fx("limit_step"),
            rank_fund_divisor: mc.int("rank_fund_divisor"),
            reserve_stops,
            reserve_step: mc.int("reserve_step"),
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

/// Done for good in its scope: completed, and not repeatable (a repeatable one never is).
/// A `fund <project>` line then sets no rate.
pub fn finished(g: &GameState, p: &Project) -> bool {
    p.repeat.is_none() && completions(g, p) > 0
}

/// The game doesn't say yet that the project exists: an `act3` row before Chorus Tech opens, or
/// (666) an adversary's before that adversary is met. The view leaves it out, and a line naming it
/// waits without saying what for.
pub fn unsaid(g: &GameState, p: &Project) -> bool {
    let unmet = matches!(&p.unlock, crate::content::Condition::AdversaryHere { adversary, .. }
        if !super::adversaries::met(g, adversary));
    unmet || !exists(g, p)
}

/// An `act3` project is in the game once Chorus Tech is open, any other always.
pub fn exists(g: &GameState, p: &Project) -> bool {
    !p.act3 || super::chorus::open(g)
}

/// Fundable now: it is in the game, its `unlock` holds and it is not done (a repeatable one is
/// never done).
pub fn unlocked(r: &Rules, g: &GameState, p: &Project) -> bool {
    (p.repeat.is_some() || completions(g, p) == 0) && exists(g, p) && super::events::holds(r, g, &p.id, &p.unlock)
}

/// The warship classes fundable now (AEGIS, built once a timeline, aside), in content order.
fn open_classes<'a>(r: &'a Rules, g: &'a GameState) -> impl Iterator<Item = &'static Project> + 'a {
    content().projects.iter().filter(move |p| p.is_ship() && p.repeat.is_some() && unlocked(r, g, p))
}

/// The Ships group is open (625: Earth Tech has opened a class this timeline): some class is fundable now.
pub fn ships_open(r: &Rules, g: &GameState) -> bool {
    open_classes(r, g).next().is_some()
}

/// (635) The class of the Ships group opened first this timeline, in content order within a day (display only).
pub fn first_ship(r: &Rules, g: &GameState) -> Option<&'static Project> {
    open_classes(r, g).min_by_key(|p| match &p.unlock {
        crate::content::Condition::EarthBuilds { ship } => super::earth_tech::ship_opened(g, ship),
        _ => None,
    })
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

/// The first completion's cost of one resource: the row's, or the debug override's
/// (`Cheat::ProjectCosts`).
fn base_cost(g: &GameState, p: &Project, resource: &str) -> Fx {
    g.cost_overrides.get(&p.id).and_then(|m| m.get(resource)).copied().unwrap_or_else(|| row_cost(p, resource))
}

/// The row's cost of one resource.
fn row_cost(p: &Project, resource: &str) -> Fx {
    p.costs.get(resource).copied().unwrap_or(Fx::ZERO)
}

/// One resource's cost of the completion that follows `done` completions:
/// the row's cost times `cost_growth` once per completion before it, ÷
/// [`contribution_mult`].
pub fn cost_after(r: &Rules, g: &GameState, p: &Project, resource: &str, done: u32) -> Fx {
    let c = grown(p, base_cost(g, p, resource), done);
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

/// Progress toward the next completion, by resource.
pub fn progress<'a>(g: &'a GameState, p: &Project) -> Option<&'a BTreeMap<String, Fx>> {
    book(g, p.scope).progress.get(&p.id)
}

fn paid(g: &GameState, p: &Project, resource: &str) -> Fx {
    progress(g, p).and_then(|m| m.get(resource)).copied().unwrap_or(Fx::ZERO)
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

/// A scenario's start: the project counts as completed (once) in its scope,
/// with no note and no grants (the caller grants starting research).
pub(crate) fn mark_completed(g: &mut GameState, id: &str) {
    let p = content().project(id).expect("a scenario's projects are checked");
    let n = book_mut(g, p.scope).completions.entry(p.id.clone()).or_insert(0);
    *n = (*n).max(1);
}
