//! The Resources and Buildings panels: each resource's amount, cap and rates, and each building's price, state and action.

use serde::Serialize;

use std::collections::BTreeMap;

use super::breakdown::{short_view, ShortView};
use super::effects::EffectGroup;
use super::numbers::{capitalize, trimmed};
use super::{name, Shown, Text};
use crate::action::Action;
use crate::content::{content, Amounts, Building, BuildingEffect, Requirement};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::{GameState, Run, Stall};

#[derive(Debug, Clone, Serialize)]
pub struct ResourceView {
    pub id: Text,
    pub name: Text,
    pub amount: Fx,
    /// Most that can be held, if capped.
    pub cap: Option<Fx>,
    /// The next day's rate if nothing else is done (`programs::note_day_net`),
    /// before the cap's cut and with unmet demand counted.
    pub per_day: Fx,
    /// The stock's actual change over that day (after the cap, demand met
    /// only as far as it was): what an ETA wants.
    pub change_per_day: Fx,
    /// What the cap throws away that day (`per_day` reads this far past the change).
    pub overflow: Fx,
    /// What the day's surplus over the cap gives projects ("Send excess production to
    /// projects", `projects::fund_excess`): at its cap and not lost (329: it read a plain
    /// "+12/day" while it sat at 500/500).
    pub to_projects: Fx,
    /// (489) What the day's surplus over the cap sold for credits (`projects::sell_excess`: the
    /// Power Export Treaty's energy): not lost.
    pub sold: Fx,
    /// That day's demand left unmet (`per_day` reads this far below the change, the cap aside).
    pub unmet: Fx,
    pub visible: bool,
    /// (376) Shown now or at any point this career (`Career.unlocked`): the Programs
    /// editor's reading lists name it.
    pub known: bool,
    /// (663) What the player's reserve keeps of it now (`reserves::kept`); 0: none, or reserves are off.
    pub reserve: Fx,
}

/// One factor in a card line's math: `× value` (`+` when `add`: a flat
/// addition, applied where it is listed: to the base before the multipliers, or a price's
/// research surcharge last, 289), named by its source
/// ("Regolith Processing", "Nationalist rank 2", "1.5 per copy, 3 counted").
#[derive(Debug, Clone, Serialize)]
pub struct Factor {
    pub label: String,
    pub value: Fx,
    pub add: bool,
}

/// A card value and its math: `base`, each lasting factor in turn, = `value` (the
/// engine's own number, so it can't drift from the rules). No factors: unmodified.
#[derive(Debug, Clone, Serialize)]
pub struct LineMath {
    pub base: Fx,
    pub factors: Vec<Factor>,
    pub value: Fx,
}

/// One effect line of a building card, per working copy, with every lasting modifier
/// (research, achievements, projects, quests, Earth techs, its axis's rank) and its live overclock
/// in (577), and the day's transient states (shortages, caps) out.
#[derive(Debug, Clone, Serialize)]
pub struct EffectLine {
    /// `produces`, `upkeep`, `stores` (a cap), or `grants`.
    pub kind: Text,
    pub resource: Text,
    #[serde(flatten)]
    pub math: LineMath,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildingView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub category: Text,
    /// The ideology axis whose boredom tool it is (the Recreation Dome), if any.
    pub ideology: Option<Text>,
    pub owned: u32,
    /// Switched on (the player's setting).
    pub active: u32,
    /// Active copies whose upkeep the last pass paid: the ones giving effects.
    pub working: u32,
    /// (587) The Meditation Garden's: the effectiveness all its copies share, 0 to 1
    /// (`dream::effectiveness`); none for the rest.
    pub effectiveness: Option<Fx>,
    /// (587) Below 100%, that in words, with which way it is moving ("Gardens at 62%, rising to
    /// 100% while powered"); none at 100%.
    pub effectiveness_note: Shown<Option<String>>,
    pub bonus: u32,
    /// Price of the next one (`Fx::MAX` past the number range).
    pub cost: BTreeMap<String, Fx>,
    /// Each copy's price step now (`economy::cost_step`: `cost_scaling` after research's
    /// and the talents' growth cuts).
    pub cost_step: Fx,
    /// Each price's math: its base, the per-copy scaling, its axis's discount.
    pub cost_math: Shown<BTreeMap<String, LineMath>>,
    pub land: u32,
    /// What the next one needs that there isn't enough of now: cost
    /// resources, and `land`.
    pub short: Vec<String>,
    /// What one active copy makes and uses per day (content rates, before
    /// modifiers and overclocks).
    pub produces: &'static Amounts,
    pub upkeep: &'static Amounts,
    /// The caps it raises: content amounts, before `storage_cap_mult`; boredom's alone has
    /// its axis's rank in. `lines` has each as it counts.
    pub stores: BTreeMap<Text, Fx>,
    /// The card's effect lines at what one copy gives this run, with their math:
    /// produces, upkeep, stores, then grants, each in resource order.
    pub lines: Shown<Vec<EffectLine>>,
    /// What one copy does beyond those lines, as effect lines (289, `effects::building`): a
    /// command it upgrades (the Meditation Garden's Dream), a system, what owning one opens.
    pub effects: Shown<Vec<EffectGroup>>,
    /// What unlocks it (content).
    pub requires: &'static Requirement,
    /// Buyable now (unlocked, land, price, no cost over a cap).
    pub affordable: bool,
    /// Resources whose price exceeds their cap: refused until storage grows (267).
    pub over_cap: Vec<String>,
    /// It can be switched off (it has upkeep, 269): the card's run-fewer/run-more buttons.
    pub pausable: bool,
    /// How many can be sold now (owned above its `min_count`).
    pub sellable: u32,
    /// Why none can be sold, the Sell buttons' hover (`economy::sell_blocker`), if owned
    /// and at its floor ("Your last Solar Panel can't be sold."); none while any can.
    pub sell_blocked: Shown<Option<String>>,
    pub unlocked: bool,
    /// Locked: what it still needs, named ("Needs research: Advanced Blueprints"; 329: a
    /// building owned but locked, Foundation Grant's copies, said "Locked" with no why).
    pub lock_reason: Option<String>,
    pub visible: bool,
    /// (376) Unlocked now or at any point this career (`Career.unlocked`): the Programs
    /// editor lists it, grayed while not `unlocked`.
    pub known: bool,
    /// Its stall today, if any.
    pub stall: Option<Stall>,
    /// Ran below full capacity today: the input it was short of and the
    /// fraction it ran at.
    pub starved: Option<ShortView>,
    /// The action that buys one.
    pub buy: Action,
}

/// What of `resource`'s excess the run's projects took (`Run.project_excess`).
fn to_projects(run: &Run, resource: &str) -> Fx {
    run.project_excess.values().filter_map(|m| m.get(resource)).fold(Fx::ZERO, |a, &v| a.saturating_add(v))
}

/// (613) A completed project that sells a resource past its cap before projects get any.
#[derive(Debug, Clone, Serialize)]
pub struct ExcessSaleView {
    pub project: Text,
    pub resource: Text,
}

/// Each completed `sell_excess` project and what it sells, by name.
pub(super) fn excess_sales(g: &GameState) -> Vec<ExcessSaleView> {
    let c = content();
    projects::sell_excess(g)
        .into_iter()
        .filter_map(|(p, res, _)| {
            Some(ExcessSaleView { project: &c.project(p)?.name, resource: &c.resource(res)?.name })
        })
        .collect()
}

/// What of `resource`'s excess the completed `sell_excess` projects sold in the run's last day.
fn sold(g: &GameState, resource: &str) -> Fx {
    let flows = g.run.today.flows.get(resource);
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
            sold: if same_run { sold(next, &res.id) } else { Fx::ZERO },
            visible: economy::shown(g, res),
            known: economy::known(g, res),
            reserve: crate::modules::reserves::kept(r, g, &res.id),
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
            let sold = sold(g, &res.id);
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
                known: economy::known(g, res),
                reserve: crate::modules::reserves::kept(r, g, &res.id),
            }
        })
        .collect()
}

/// The factors research `building_scale`s give `b`'s base rates (386: Rich Fuel Mix).
fn scale_factors(ch: &economy::BaseChanges, b: &Building) -> Vec<Factor> {
    ch.scales_of(b)
        .map(|s| Factor { label: crate::modifiers::Source::Research(s.research).label(), value: s.value, add: false })
        .collect()
}

/// The factors each live source of the modifier `keys` gives (×1 left out).
pub(super) fn key_factors(r: &Rules, g: &GameState, keys: &[&str]) -> Vec<Factor> {
    keys.iter()
        .flat_map(|k| crate::modifiers::modifier_sources(r, g, k))
        .map(|(s, value)| Factor { label: s.label(), value, add: false })
        .collect()
}

/// `income::credit_factor` by source: the timeline's credits record, `credit_income_mult`'s, then
/// ATLAS's Land tax (594).
pub(super) fn credit_factors(r: &Rules, g: &GameState) -> Vec<Factor> {
    let record = timeline::credit_mult(r, g);
    let mut out = Vec::new();
    if record != Fx::ONE {
        out.push(Factor { label: "Credits record".into(), value: record, add: false });
    }
    out.extend(key_factors(r, g, &["credit_income_mult"]));
    let taxed = atlas::credit_factor(g);
    if taxed != Fx::ONE {
        out.push(Factor { label: LAND_TAX.into(), value: taxed, add: false });
    }
    out
}

/// ATLAS's Land tax as a factor and as a breakdown's row (594).
pub(super) const LAND_TAX: &str = "ATLAS: Land tax";

/// Axis `axis`'s rank as a factor, `value` what it does here ("Nationalist rank 2"), none at ×1.
fn rank_factor(r: &Rules, g: &GameState, axis: &str, value: Fx) -> Option<Factor> {
    (value != Fx::ONE).then(|| Factor { label: rank_label(axis, ideology::rank(r, g, axis)), value, add: false })
}

/// An axis's rank as a label, "Nationalist rank 2".
pub(super) fn rank_label(axis: &str, rank: i64) -> String {
    format!("{} rank {}", capitalize(axis), signed_rank(rank))
}

/// A rank in a label, a negative one with a minus sign ("−3").
pub(super) fn signed_rank(rank: i64) -> String {
    if rank < 0 {
        format!("−{}", rank.unsigned_abs())
    } else {
        rank.to_string()
    }
}

/// (376) Unlocked now or at any point this career.
pub(super) fn building_known(g: &GameState, b: &Building) -> bool {
    economy::visible(g, b) || g.career.unlocked.buildings.contains(&b.id)
}

/// The rank of the axis whose boredom tool this is, as a factor (`ideology::tool_factor`).
pub(super) fn tool_factor(r: &Rules, g: &GameState, axis: &str) -> Option<Factor> {
    rank_factor(r, g, axis, ideology::tool_factor(r, g, axis))
}

/// The rank on what is made of `resource`, as a factor (515, `ideology::output_factor`).
pub(super) fn output_factor(r: &Rules, g: &GameState, resource: &str) -> Option<Factor> {
    rank_factor(r, g, ideology::output_axis(resource)?, ideology::output_factor(r, g, resource))
}

/// A card's effect lines, each one copy's value this run as the sim computes it
/// (`economy::upkeep`, `economy::cap`, `boredom::cap`),
/// what its live overclock makes of its output and its materials included (577).
fn lines(r: &Rules, g: &GameState, b: &'static Building) -> Vec<EffectLine> {
    let mut out = Vec::new();
    let mut line = |kind: Text, resource: Text, base: Fx, factors: Vec<Factor>, value: Fx| {
        out.push(EffectLine { kind, resource, math: LineMath { base, factors, value } });
    };
    let keys: Vec<&str> = b.output_modifiers.iter().map(String::as_str).collect();
    // Its category's overclock, by its command's name.
    let clocked = programs::overclock_factor(r, g, &b.category);
    let overclock =
        |value: Fx| (value != Fx::ONE).then(|| Factor { label: super::overclock_name(&b.category), value, add: false });
    let output = keys.iter().fold(clocked, |f, k| f * modifier(r, g, k));
    let adds = economy::base_changes(g);
    let flat = |c: &economy::RateChange, value: Fx| Factor { label: c.source.label(), value, add: true };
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
            factors.push(Factor { label: "ATLAS: Lunar fracking".into(), value: fracked, add: false });
        }
        // 515: its ideology axis's rank.
        factors.extend(output_factor(r, g, res));
        factors.extend(overclock(clocked));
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
        factors.extend(overclock(economy::upkeep_overclock(r, g, b, res)));
        line("upkeep", res, base, factors, economy::upkeep_each(r, g, &adds, b, res, base));
    }
    for e in &b.effects {
        if let BuildingEffect::Store { resource, amount } = e {
            // The Dome's boredom cap scales with its axis's rank; every other cap but energy's
            // with `storage_cap_mult` (applied to the whole cap, so to each share).
            let (factors, m) = match resource.as_str() {
                economy::BOREDOM => {
                    let factor = b.ideology.as_deref().and_then(|a| tool_factor(r, g, a));
                    (factor.into_iter().collect(), boredom::tool_factor(r, g, b))
                }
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
/// count), × its cost modifiers, then rounded to whole units.
fn cost_math(r: &Rules, g: &GameState, b: &Building, cost: &BTreeMap<String, Fx>) -> BTreeMap<String, LineMath> {
    let counted = economy::copies_counted(g, b);
    let step = economy::cost_step(r, g, b);
    let mut factors = Vec::new();
    if counted > 0 {
        // "Counted", not "bought": a run's starting copies count too (165: "1 bought" at a
        // run's start, nothing bought); only bonus copies don't.
        let bonus = g.run.buildings.get(&b.id).map_or(0, |h| h.bonus.min(h.owned));
        // 664: what takes a flat cut off the step is named beside it.
        let cuts: Vec<String> = if economy::growth_cut_applies(r, b) {
            let held = crate::modules::chorus::growth_cuts(g);
            held.iter()
                .map(|(p, v)| format!(" (−{} {})", trimmed(*v), crate::modifiers::chorus_label(&p.name)))
                .collect()
        } else {
            Vec::new()
        };
        let (step_text, cuts) = (trimmed(step), cuts.concat());
        let label = if bonus > 0 {
            format!("×{step_text} per copy{cuts}, {counted} counted; {bonus} free, not counted")
        } else {
            format!("×{step_text} per copy{cuts}, {counted} counted")
        };
        factors.push(Factor { label, value: step.pow_int(counted).unwrap_or(Fx::MAX), add: false });
    }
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
/// named by the upgrade (or its part) that sets it.
fn lock_reason(g: &GameState, b: &Building) -> Option<String> {
    use crate::content::Requirement as R;
    if economy::unlocked(g, b) {
        return None;
    }
    Some(match economy::waits_on(g, &b.requires) {
        R::None | R::AllOf { .. } => return None,
        R::Building { building, count } => format!("Needs {count} {}", name(building)),
        R::QuestCompleted { quest } => format!("Opens once {} is done", name(quest)),
        R::Research { research } => format!("Needs research: {}", name(research)),
        R::Flag { flag } => match super::requires::tech_granting(flag) {
            Some((_, Some(p))) => format!("Needs Earth Tech: {}", p.name),
            Some((t, None)) => format!("Needs Earth Tech: {}", t.name),
            None => format!("Needs {}", name(flag)),
        },
    })
}

/// The land price's math (`economy::land_price`), as a building's ([`cost_math`]): its base, ×
/// its step per purchase this run, × `land_cost_mult`, × the Humanist rank's cut (515).
pub(super) fn land_math(r: &Rules, g: &GameState) -> LineMath {
    let bought = g.run.land_bought;
    let mut factors = Vec::new();
    if bought > 0 {
        let step = economy::land_step(r, g);
        factors.push(Factor {
            label: format!("×{} per purchase, {bought} bought this run", trimmed(step)),
            value: step.pow_int(bought as i64).unwrap_or(Fx::MAX),
            add: false,
        });
    }
    factors.extend(key_factors(r, g, &["land_cost_mult"]));
    factors.extend(rank_factor(r, g, ideology::LAND_AXIS, ideology::land_factor(r, g)));
    LineMath { base: r.p.economy.land_base_cost, factors, value: economy::land_price(r, g) }
}

/// The Gardens' effectiveness below 100% in words (587, Matt), `gardens` naming them ("4 Meditation
/// Gardens"): the percentage and which way the day ahead (`next`) moves it. None at 100%.
/// Below 100% it never reads as 100%.
pub(super) fn gardens_note(g: &GameState, next: Option<&GameState>, gardens: &str) -> Option<String> {
    let percent = |x: Fx| if x == Fx::ONE { 100 } else { x.mul_int(100).round_whole().floor_int().min(99) };
    let e = dream::effectiveness(g);
    if e == Fx::ONE {
        return None;
    }
    let now = percent(e);
    // A run's last day has no day ahead: the Gardens on now, at the fraction the last day paid.
    let to = next.and_then(dream::paid_share).or_else(|| dream::paid_share(g)).map_or(now, percent);
    let id = match to.cmp(&now) {
        std::cmp::Ordering::Greater => "gardens_rising",
        std::cmp::Ordering::Less => "gardens_falling",
        std::cmp::Ordering::Equal => "gardens_steady",
    };
    let text = content().message(id).replace("{gardens}", gardens);
    Some(text.replace("{now}", &format!("{now}%")).replace("{to}", &format!("{to}%")))
}

/// [`gardens_note`] for the card of `b` ("Gardens at 62%, ..."); none for a building that adds
/// nothing to a Dream.
pub(super) fn card_note(g: &GameState, next: Option<&GameState>, b: &Building) -> Option<String> {
    dream::garden_amount(b)?;
    gardens_note(g, next, &format!("{}s", capitalize(&super::effects::short_name(b))))
}

/// Every building, in content order; `next`: the day ahead, in this run.
pub(super) fn buildings(r: &Rules, g: &GameState, next: Option<&GameState>, skip: bool) -> Vec<BuildingView> {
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
            let stores = b
                .effects
                .iter()
                .filter_map(|e| match e {
                    BuildingEffect::Store { resource, amount } => {
                        // The Dome's boredom cap scales with its axis's rank.
                        let scales = resource == economy::BOREDOM;
                        let m = if scales { boredom::tool_factor(r, g, b) } else { Fx::ONE };
                        Some((resource.as_str(), *amount * m))
                    }
                    _ => None,
                })
                .collect();
            BuildingView {
                cost_math: Shown::new(skip, "cost_math", || cost_math(r, g, b, &cost)),
                lines: Shown::new(skip, "lines", || lines(r, g, b)),
                effects: Shown::new(skip, "effects", || super::effects::building(r, g, next, b)),
                id: &b.id,
                name: &b.name,
                description: &b.description,
                category: &b.category,
                ideology: b.ideology.as_deref(),
                owned: h.owned,
                active: h.active,
                working: g.working(&b.id),
                effectiveness: dream::garden_amount(b).map(|_| dream::effectiveness(g)),
                effectiveness_note: Shown::new(skip, "effectiveness_note", || card_note(g, next, b)),
                bonus: h.bonus,
                cost,
                land: b.land,
                short,
                produces: &b.produces,
                upkeep: &b.upkeep,
                requires: &b.requires,
                stores,
                affordable,
                over_cap,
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
                known: building_known(g, b),
                stall: g.run.today.stalls.get(&b.id).copied(),
                starved: g.run.today.shorts.get(src).map(|s| short_view(r, g, src, s)),
                buy: Action::Buy { building: b.id.clone() },
            }
        })
        .collect()
}
