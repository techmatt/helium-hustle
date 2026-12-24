//! The Resources and Buildings panels: each resource's amount, cap and rates, and each building's price, state and action.

use std::collections::BTreeMap;

use super::breakdown::short_view;
use super::numbers::{capitalize, trimmed};
use super::{name, BuildingView, EffectLine, Factor, LineMath, ResourceView, Shown, Text};
use crate::action::Action;
use crate::content::{content, Building, BuildingEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::{GameState, Run};

/// What of `resource`'s excess the run's projects took (`Run.project_excess`).
fn to_projects(run: &Run, resource: &str) -> Fx {
    run.project_excess.values().filter_map(|m| m.get(resource)).fold(Fx::ZERO, |a, &v| a.saturating_add(v))
}

/// What of `resource`'s excess the completed `sell_excess` projects sold in the run's last day.
fn sold(g: &GameState, run: &Run, resource: &str) -> Fx {
    let flows = run.today.flows.get(resource);
    projects::sell_excess(g)
        .into_iter()
        .filter(|(_, res, _)| *res == resource)
        .filter_map(|(p, _, _)| flows.and_then(|by| by.get(&format!("project:{p}"))))
        .fold(Fx::ZERO, |a, f| a.saturating_add(f.consumed))
}

/// Every resource, in content order. `next` is the state a day on (`r.peek(g)`);
/// its rates read 0 when `same_run` is false (the next day ends this run).
pub(super) fn resources(r: &Rules, g: &GameState, next: &GameState, same_run: bool) -> Vec<ResourceView> {
    content()
        .resources
        .iter()
        .map(|res| ResourceView {
            id: &res.id,
            name: &res.name,
            amount: g.amount(&res.id),
            cap: economy::cap(r, g, &res.id),
            per_day: if same_run { next.run.day_net.get(&res.id).copied().unwrap_or(Fx::ZERO) } else { Fx::ZERO },
            change_per_day: if same_run { next.amount(&res.id) - g.amount(&res.id) } else { Fx::ZERO },
            overflow: if same_run {
                next.run.today.overflow.get(&res.id).copied().unwrap_or(Fx::ZERO)
            } else {
                Fx::ZERO
            },
            unmet: if same_run { next.run.today.unmet.get(&res.id).copied().unwrap_or(Fx::ZERO) } else { Fx::ZERO },
            to_projects: if same_run { to_projects(&next.run, &res.id) } else { Fx::ZERO },
            sold: if same_run { sold(next, &next.run, &res.id) } else { Fx::ZERO },
            visible: economy::shown(g, res),
            known: economy::shown(g, res) || g.career.unlocked.resources.contains(&res.id),
        })
        .collect()
}

/// Every resource with no day played on a copy (`Rules::agent_view_no_peek`): the rates are
/// the last played day's, as the state holds them. `per_day` is `Run.day_net`, `overflow` and
/// `unmet` are `Run.today`'s (an action since that day's tick counts in them too) and
/// `to_projects` is `Run.project_excess`. `change_per_day` is put together from those:
/// `day_net` plus the unmet demand, less the overflow, the projects' excess and the excess
/// sold. It leaves out what the day's tick did after the clamp or outside its flows (an
/// event's grant, a stock below zero lifted to it).
pub(super) fn resources_played(r: &Rules, g: &GameState) -> Vec<ResourceView> {
    let of = |m: &BTreeMap<String, Fx>, id: &str| m.get(id).copied().unwrap_or(Fx::ZERO);
    content()
        .resources
        .iter()
        .map(|res| {
            let per_day = of(&g.run.day_net, &res.id);
            let overflow = of(&g.run.today.overflow, &res.id);
            let unmet = of(&g.run.today.unmet, &res.id);
            let to_projects = to_projects(&g.run, &res.id);
            let sold = sold(g, &g.run, &res.id);
            ResourceView {
                id: &res.id,
                name: &res.name,
                amount: g.amount(&res.id),
                cap: economy::cap(r, g, &res.id),
                per_day,
                // Saturating: boredom's overflow can sit at `Fx::MAX` (345).
                change_per_day: per_day
                    .saturating_add(unmet)
                    .saturating_sub(overflow)
                    .saturating_sub(to_projects)
                    .saturating_sub(sold),
                overflow,
                unmet,
                to_projects,
                sold,
                visible: economy::shown(g, res),
                known: economy::shown(g, res) || g.career.unlocked.resources.contains(&res.id),
            }
        })
        .collect()
}

/// The factors research `building_scale`s give `b`'s base rates (386: Rich Fuel Mix).
fn scale_factors(ch: &economy::BaseChanges, b: &Building) -> Vec<Factor> {
    ch.scales_of(b)
        .map(|s| Factor {
            label: crate::modifiers::Source::Research(s.research).label(),
            value: s.value,
            divide: false,
            add: false,
        })
        .collect()
}

/// The factors each live source of the modifier `keys` gives (×1 left out).
pub(super) fn key_factors(r: &Rules, g: &GameState, keys: &[&str]) -> Vec<Factor> {
    keys.iter()
        .flat_map(|k| crate::modifiers::modifier_sources(r, g, k))
        .map(|(s, value)| Factor { label: s.label(), value, divide: false, add: false })
        .collect()
}

/// `income::credit_factor` by source: the timeline's credits record, then `credit_income_mult`'s.
pub(super) fn credit_factors(r: &Rules, g: &GameState) -> Vec<Factor> {
    let record = timeline::credit_mult(r, g);
    let mut out = Vec::new();
    if record != Fx::ONE {
        out.push(Factor { label: "Credits record".into(), value: record, divide: false, add: false });
    }
    out.extend(key_factors(r, g, &["credit_income_mult"]));
    out
}

/// A tagged building's axis modifier as a factor, none untagged.
fn axis_factor(r: &Rules, g: &GameState, b: &Building, divide: bool) -> Option<Factor> {
    rank_factor(r, g, b.ideology.as_deref()?, divide)
}

/// Axis `axis`'s modifier as a factor ("Nationalist rank 2"), none at ×1.
pub(super) fn rank_factor(r: &Rules, g: &GameState, axis: &str, divide: bool) -> Option<Factor> {
    let m = ideology::modifier(r, g, axis);
    (m != Fx::ONE).then(|| Factor {
        label: format!("{} rank {}", capitalize(axis), ideology::rank(r, g, axis)),
        value: m,
        divide,
        add: false,
    })
}

/// A card's effect lines, each one copy's value this run as the sim computes it
/// (`economy::resolve_stage`, `economy::cap`, `boredom::cap`),
/// overclocks left out: a day's state, not a lasting modifier.
fn lines(r: &Rules, g: &GameState, b: &'static Building) -> Vec<EffectLine> {
    let mut out = Vec::new();
    let mut line = |kind: Text, resource: Text, base: Fx, factors: Vec<Factor>, value: Fx| {
        out.push(EffectLine { kind, resource, math: LineMath { base, factors, value } });
    };
    let keys: Vec<&str> = b.output_modifiers.iter().map(String::as_str).collect();
    let output = keys.iter().fold(Fx::ONE, |f, k| f * modifier(r, g, k));
    let adds = economy::base_changes(g);
    let flat = |c: &economy::RateChange, value: Fx| Factor { label: c.source.label(), value, divide: false, add: true };
    for (res, base) in adds.made(b) {
        // The flat additions first (`economy::base_output`), then the multipliers.
        let mut factors: Vec<Factor> = adds.adds_to(b, res).map(|a| flat(a, a.value)).collect();
        factors.extend(scale_factors(&adds, b));
        factors.extend(key_factors(r, g, &keys));
        // The resource's own output keys (266: the talents' gathering, Energy and Epiphany).
        let res_keys: Vec<&str> =
            content().resource(res).map_or(Vec::new(), |x| x.output_modifiers.iter().map(String::as_str).collect());
        factors.extend(key_factors(r, g, &res_keys));
        // 477: ATLAS's Lunar fracking, on regolith.
        let fracked = crate::modules::atlas::output_factor(g, res);
        if fracked != Fx::ONE {
            factors.push(Factor { label: "ATLAS: Lunar fracking".into(), value: fracked, divide: false, add: false });
        }
        let mut value = economy::base_output(&adds, b, res, base) * output * economy::resource_factor(r, g, res);
        // 489: the credits as paid (`income::produce`).
        if res == economy::CREDITS {
            factors.extend(credit_factors(r, g));
            value = value * income::credit_factor(r, g);
        }
        line("produces", res, base, factors, value);
    }
    for (res, &base) in &b.upkeep {
        let keys: &[&str] = if res == economy::ENERGY {
            &["building_upkeep_mult", "building_energy_upkeep_mult"]
        } else {
            &["building_upkeep_mult"]
        };
        let mut factors: Vec<Factor> = adds.cuts_to(b, res).map(|c| flat(c, -c.value)).collect();
        factors.extend(scale_factors(&adds, b));
        factors.extend(key_factors(r, g, keys));
        let value = economy::base_upkeep(&adds, b, res, base) * economy::upkeep_factor(r, g, res);
        line("upkeep", res, base, factors, value);
    }
    for e in &b.effects {
        if let BuildingEffect::Store { resource, amount } = e {
            // Boredom's cap scales with the tagged axis; every other cap but energy's
            // with `storage_cap_mult` (applied to the whole cap, so to each share).
            let (factors, m) = match resource.as_str() {
                economy::BOREDOM => match axis_factor(r, g, b, false) {
                    Some(f) => {
                        let m = f.value;
                        (vec![f], m)
                    }
                    None => (vec![], Fx::ONE),
                },
                res if !economy::cap_scales(res) => (vec![], Fx::ONE),
                _ => (key_factors(r, g, &[economy::STORAGE_CAP_MULT]), modifier(r, g, economy::STORAGE_CAP_MULT)),
            };
            line("stores", resource, *amount, factors, *amount * m);
        }
    }
    for e in &b.effects {
        if let BuildingEffect::Grant { resource, amount } = e {
            line("grants", resource, *amount, vec![], *amount);
        }
    }
    out
}

/// Each price's math (`economy::price`): its content base, × its step (`economy::cost_step`:
/// `cost_scaling` less research's flat cuts, cut by talents, floored) per copy counted (owned less bonus copies; starting copies
/// count), ÷ its axis's modifier, × its cost modifiers, then rounded to whole units.
fn cost_math(r: &Rules, g: &GameState, b: &Building, cost: &BTreeMap<String, Fx>) -> BTreeMap<String, LineMath> {
    let (counted, _) = economy::price_parts(r, g, b);
    let step = economy::cost_step(r, g, b);
    let mut factors = Vec::new();
    if counted > 0 {
        // "Counted", not "bought": a run's starting copies count too (165: "1 bought" at a
        // run's start, nothing bought); only bonus copies don't.
        let bonus = g.run.buildings.get(&b.id).map_or(0, |h| h.bonus.min(h.owned));
        let label = if bonus > 0 {
            format!("×{} per copy, {counted} counted; {bonus} bonus not counted", trimmed(step))
        } else {
            format!("×{} per copy, {counted} counted", trimmed(step))
        };
        factors.push(Factor { label, value: step.pow_int(counted).unwrap_or(Fx::MAX), divide: false, add: false });
    }
    factors.extend(axis_factor(r, g, b, true));
    let keys: Vec<&str> = b.cost_modifiers.iter().map(String::as_str).collect();
    factors.extend(key_factors(r, g, &keys));
    let adds = crate::modules::research::cost_adds(g, &b.id);
    // A research surcharge (289) comes last, after the rounding: a flat `+` on its resource.
    let surcharge = |res: &str| -> Vec<Factor> {
        adds.iter()
            .filter(|(_, x, _)| *x == res)
            .map(|&(item, _, value)| Factor {
                label: content().research_item(item).map_or(item, |x| x.name.as_str()).to_string(),
                value,
                divide: false,
                add: true,
            })
            .collect()
    };
    let mut out: BTreeMap<String, LineMath> = b
        .cost
        .iter()
        .map(|(res, &base)| {
            let value = cost.get(res).copied().unwrap_or(base);
            let mut f = factors.clone();
            f.extend(surcharge(res));
            (res.clone(), LineMath { base, factors: f, value })
        })
        .collect();
    // A surcharge on a resource the row doesn't cost: its own line from a base of 0.
    for &(_, res, _) in &adds {
        if !b.cost.contains_key(res) {
            let value = cost.get(res).copied().unwrap_or(Fx::ZERO);
            out.insert(res.to_string(), LineMath { base: Fx::ZERO, factors: surcharge(res), value });
        }
    }
    out
}

/// A locked building's requirement, named (329); none while unlocked. An Earth Tech flag is
/// named by the upgrade (or its part) that sets it; an event-gated building by the event
/// that opens it this run.
fn lock_reason(g: &GameState, b: &Building) -> Option<String> {
    use crate::content::{Requirement as R, TechEffect, Unlock};
    if economy::unlocked(g, b) {
        return None;
    }
    let c = content();
    if economy::requirement_met(g, &b.requires) {
        let by = c
            .events
            .iter()
            .find(|e| e.unlocks.iter().any(|u| matches!(u, Unlock::EnableBuilding { building } if building == &b.id)));
        return Some(match by {
            Some(e) if !e.title.is_empty() => format!("Opened by {} this run", e.title),
            _ => "Opened by an event this run".to_string(),
        });
    }
    Some(match &b.requires {
        R::None => return None,
        R::Building { building, count } => format!("Needs {count} {}", name(building)),
        R::QuestCompleted { quest } => format!("Opens once {} is done", name(quest)),
        R::Research { research } => format!("Needs research: {}", name(research)),
        R::Project { project } => format!("Needs the project {}", name(project)),
        R::Flag { flag } => {
            let sets =
                |effects: &[TechEffect]| effects.iter().any(|e| matches!(e, TechEffect::Flag { flag: f } if f == flag));
            let by = c.earth_tech.iter().find_map(|t| {
                if sets(&t.effects) {
                    return Some(t.name.clone());
                }
                t.parts.iter().flatten().find(|p| sets(&p.effects)).map(|p| format!("{} ({})", t.name, p.name))
            });
            match by {
                Some(n) => format!("Needs Earth Tech: {n}"),
                None => format!("Needs {}", name(flag)),
            }
        }
    })
}

/// The land price's math (`economy::land_price`), as a building's ([`cost_math`]): its base, ×
/// its step per purchase this run, × `land_cost_mult`, × ATLAS's Land rush.
pub(super) fn land_math(r: &Rules, g: &GameState) -> LineMath {
    let bought = g.run.land_bought;
    let mut factors = Vec::new();
    if bought > 0 {
        let step = economy::land_step(r, g);
        factors.push(Factor {
            label: format!("×{} per purchase, {bought} bought this run", trimmed(step)),
            value: step.pow_int(bought as i64).unwrap_or(Fx::MAX),
            divide: false,
            add: false,
        });
    }
    factors.extend(key_factors(r, g, &["land_cost_mult"]));
    let rush = atlas::land_price_factor(g);
    if rush != Fx::ONE {
        factors.push(Factor { label: "ATLAS: Land rush".into(), value: rush, divide: false, add: false });
    }
    LineMath { base: r.p.economy.land_base_cost, factors, value: economy::land_price(r, g) }
}

/// Every building, in content order.
pub(super) fn buildings(r: &Rules, g: &GameState, skip: bool) -> Vec<BuildingView> {
    content()
        .buildings
        .iter()
        .zip(economy::building_sources())
        .map(|(b, src)| {
            let h = g.run.buildings.get(&b.id).copied().unwrap_or_default();
            let cost = economy::price(r, g, b);
            let over_cap = economy::over_cap(r, g, &cost);
            let affordable = economy::buyable_at(g, b, &cost, &over_cap);
            let mut short: Vec<String> =
                cost.iter().filter(|(res, &v)| g.amount(res) < v).map(|(res, _)| res.clone()).collect();
            if g.amount(economy::LAND) < Fx::from_int(b.land as i64) {
                short.push(economy::LAND.to_string());
            }
            let effect = |grant: bool| {
                b.effects
                    .iter()
                    .filter_map(|e| match e {
                        BuildingEffect::Store { resource, amount } if !grant => {
                            // Boredom stores scale with the tagged axis (the Dome's cap).
                            let m = match (&b.ideology, resource.as_str()) {
                                (Some(a), economy::BOREDOM) => ideology::modifier(r, g, a),
                                _ => Fx::ONE,
                            };
                            Some((resource.as_str(), *amount * m))
                        }
                        BuildingEffect::Grant { resource, amount } if grant => Some((resource.as_str(), *amount)),
                        _ => None,
                    })
                    .collect()
            };
            BuildingView {
                cost_math: Shown::new(skip, "cost_math", || cost_math(r, g, b, &cost)),
                lines: Shown::new(skip, "lines", || lines(r, g, b)),
                effects: Shown::new(skip, "effects", || super::effects::building(r, g, b)),
                id: &b.id,
                name: &b.name,
                description: &b.description,
                category: &b.category,
                ideology: b.ideology.as_deref(),
                owned: h.owned,
                active: h.active,
                working: g.working(&b.id),
                bonus: h.bonus,
                max_count: b.max_count,
                cost,
                land: b.land,
                short,
                produces: &b.produces,
                upkeep: &b.upkeep,
                requires: &b.requires,
                stores: effect(false),
                grants: effect(true),
                affordable,
                over_cap,
                at_limit: economy::at_limit(g, b),
                cost_step: economy::cost_step(r, g, b),
                pausable: economy::pausable(b),
                sellable: economy::sellable(g, b),
                sell_blocked: Shown::new(skip, "sell_blocked", || {
                    if h.owned > 0 {
                        economy::sell_blocker(g, b)
                    } else {
                        None
                    }
                }),
                unlocked: economy::unlocked(g, b),
                lock_reason: lock_reason(g, b),
                visible: economy::visible(g, b),
                known: economy::visible(g, b) || g.career.unlocked.buildings.contains(&b.id),
                stall: g.run.today.stalls.get(&b.id).copied(),
                starved: g.run.today.shorts.get(src).map(|s| short_view(r, g, src, s)),
                buy: Action::Buy { building: b.id.clone() },
            }
        })
        .collect()
}
