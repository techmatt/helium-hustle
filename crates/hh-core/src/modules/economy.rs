//! **economy**: resources, storage caps, buildings (buy, sell, enable, the
//! multi-pass daily resolution with partial production and stall tracking), land
//! and the end-of-tick clamp (docs/rules/economy.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Amounts, Building, BuildingEffect, Requirement, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::state::{Flow, GameState, Holding, Short, Stall};

pub const ENERGY: &str = "energy";
pub const CREDITS: &str = "credits";
pub const LAND: &str = "land";
pub const PROCESSORS: &str = "processors";
pub const BOREDOM: &str = "boredom";
pub const SCIENCE: &str = "science";

pub static DEF: ModuleDef = ModuleDef {
    id: "economy",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param(
                "starting_resources",
                K::FxMap,
                Some(("0", "1000000000")),
                "resources at the start of every run, by id",
            ),
            param(
                "starting_buildings",
                K::IntMap,
                Some(("0", "1000")),
                "buildings owned (and active) at the start of every run",
            ),
            param("land_base_cost", K::Fx, Some(("0", "1000000000")), "credits for the first land purchase"),
            param(
                "land_cost_scaling",
                K::Fx,
                Some(("1", "10")),
                "each land purchase multiplies the next one's price by this",
            ),
            param(
                "building_growth_floor",
                K::Fx,
                Some(("1", "10")),
                "Earth Tech's flat growth cuts apply to buildings whose cost_scaling is above this, and never take one below it",
            ),
            param("land_per_purchase", K::Fx, Some(("0", "1000000")), "land gained per purchase"),
            param(
                "upkeep_epsilon",
                K::Fx,
                Some(("0", "1")),
                "a building pays full upkeep if short by no more than this",
            ),
            param(
                "flow_average_days",
                K::Int,
                Some(("1", "1000")),
                "days in the resource breakdown's rolling average (display only)",
            ),
            param(
                "sell_refund_share",
                K::Fx,
                Some(("0", "1")),
                "share of a type's average price paid that selling a bought copy refunds",
            ),
            param(
                "days_per_year",
                K::Int,
                Some(("1", "100000")),
                "days in a player-facing year (dates; boredom's yearly escalation)",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub starting_resources: BTreeMap<String, Fx>,
    pub starting_buildings: BTreeMap<String, u32>,
    pub land_base_cost: Fx,
    pub land_cost_scaling: Fx,
    pub building_growth_floor: Fx,
    pub land_per_purchase: Fx,
    pub upkeep_epsilon: Fx,
    pub flow_average_days: i64,
    pub sell_refund_share: Fx,
    pub days_per_year: i64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let c = content();
        let starting_resources = mc.fx_map("starting_resources");
        let starting_buildings: BTreeMap<String, u32> = mc
            .int_map("starting_buildings")
            .into_iter()
            .map(|(k, v)| (k, u32::try_from(v).expect("range-checked")))
            .collect();
        let mut bad: Vec<String> = starting_resources
            .keys()
            .filter(|r| c.resource(r).is_none())
            .map(|r| format!("modules.economy.params.starting_resources.{r}: unknown resource"))
            .collect();
        bad.extend(
            starting_buildings
                .keys()
                .filter(|b| c.building(b).is_none())
                .map(|b| format!("modules.economy.params.starting_buildings.{b}: unknown building")),
        );
        if !bad.is_empty() {
            return Err(format!("config: {}", bad.join("; ")));
        }
        Ok(Params {
            starting_resources,
            starting_buildings,
            land_base_cost: mc.fx("land_base_cost"),
            land_cost_scaling: mc.fx("land_cost_scaling"),
            building_growth_floor: mc.fx("building_growth_floor"),
            land_per_purchase: mc.fx("land_per_purchase"),
            upkeep_epsilon: mc.fx("upkeep_epsilon"),
            flow_average_days: mc.int("flow_average_days"),
            sell_refund_share: mc.fx("sell_refund_share"),
            days_per_year: mc.int("days_per_year"),
        })
    }
}

/// Whether every product is at or over its cap (nothing to make room for); never for
/// no products. A building so is "output at cap".
pub fn all_capped(r: &Rules, g: &GameState, products: &Amounts) -> bool {
    !products.is_empty() && products.keys().all(|res| cap(r, g, res).is_some_and(|c| g.amount(res) >= c))
}

/// Whether making `products` would put any capped one over its cap (held +
/// output > cap): a command so is skipped (commands.md).
pub fn would_overflow(r: &Rules, g: &GameState, products: &Amounts) -> bool {
    products.iter().any(|(res, &v)| v > Fx::ZERO && cap(r, g, res).is_some_and(|c| g.amount(res).saturating_add(v) > c))
}

/// The fraction of `needs` the stock covers, at most 1: the scarcest input's (a
/// building's partial run; a command below 1 fails).
pub fn input_fraction(g: &GameState, needs: &Amounts) -> Fx {
    let mut frac = Fx::ONE;
    for (res, &need) in needs {
        if need > Fx::ZERO {
            frac = frac.min(g.amount(res).max(Fx::ZERO) / need);
        }
    }
    frac
}

/// Notes the demand a run of `needs` at `paid` (0 to 1) leaves unmet, for the
/// day's rate (`Run.day_net`): on each input held short of its full need, the need less
/// what is paid. An input held in full but left unused (another input ran
/// short) is no shortage of it and counts nothing. Call before paying.
pub fn note_unmet(g: &mut GameState, needs: &Amounts, paid: Fx) {
    for (res, &need) in needs {
        if need > Fx::ZERO && g.amount(res) < need {
            let left = need - need * paid;
            if left > Fx::ZERO {
                let u = g.run.today.unmet.entry(res.clone()).or_insert(Fx::ZERO);
                *u = u.saturating_add(left);
            }
        }
    }
}

/// The input that limits a run of `needs` to `ran` (its first scarcest, in id
/// order), for the breakdown's shortfalls.
pub fn scarcest(g: &GameState, needs: &Amounts, ran: Fx) -> Option<Short> {
    let mut best: Option<(Fx, Short)> = None;
    for (res, &need) in needs {
        if need > Fx::ZERO {
            let had = g.amount(res).max(Fx::ZERO);
            let f = had / need;
            if f < Fx::ONE && best.as_ref().is_none_or(|(b, _)| f < *b) {
                best = Some((f, Short { resource: res.clone(), need, had, ran }));
            }
        }
    }
    best.map(|(_, s)| s)
}

/// The Resources panel shows `res`: from the start, once a building making it is
/// or was owned, a command making it was ever used, or while some is held.
pub fn shown(g: &GameState, res: &crate::content::Resource) -> bool {
    let c = content();
    res.always_visible
        || c.buildings.iter().any(|b| {
            b.produces.contains_key(&res.id) && (g.owned(&b.id) > 0 || g.career.owned_buildings.contains(&b.id))
        })
        || c.commands.iter().any(|cmd| cmd.produces.contains_key(&res.id) && g.career.used_commands.contains(&cmd.id))
        || g.amount(&res.id) > Fx::ZERO
}

/// `resource`'s storage cap now: its base plus every working (active, upkeep-paid)
/// building's `store` effect, times `storage_cap_mult` for everything but energy.
/// Boredom's is the boredom module's. `None` is uncapped.
pub fn cap(r: &Rules, g: &GameState, resource: &str) -> Option<Fx> {
    if resource == BOREDOM {
        return Some(super::boredom::cap(r, g));
    }
    let base = content().resource(resource)?.cap?;
    let cap = base + stored(g, resource);
    Some(if cap_scales(resource) { cap * modifier(r, g, STORAGE_CAP_MULT) } else { cap })
}

/// What `resource`'s cap leaves room for now (never below 0; a stock may sit over its
/// cap), `None` uncapped: a sell refund adds only this far (267).
pub fn room(r: &Rules, g: &GameState, resource: &str) -> Option<Fx> {
    cap(r, g, resource).map(|c| (c - g.amount(resource)).max(Fx::ZERO))
}

/// The resources whose part of `cost` exceeds their cap, in id order: a building or
/// research costing one is refused even if the stock covers it, so storage comes first
/// (267; projects are exempt, Matt: their daily drain is paced by the caps already).
pub fn over_cap(r: &Rules, g: &GameState, cost: &Amounts) -> Vec<String> {
    // A price past `Fx`'s range (`Fx::MAX`) is never affordable, not a storage matter.
    cost.iter()
        .filter(|(res, &c)| c < Fx::MAX && cap(r, g, res).is_some_and(|cap| c > cap))
        .map(|(res, _)| res.clone())
        .collect()
}

/// The refusal message's tail for a cost over a cap: "more Titanium than storage holds".
pub fn over_cap_text(resources: &[String]) -> String {
    let names: Vec<&str> =
        resources.iter().map(|id| content().resource(id).map_or(id.as_str(), |x| x.name.as_str())).collect();
    format!("costs more {} than storage holds", names.join(" and "))
}

/// The modifier key scaling storage caps.
pub const STORAGE_CAP_MULT: &str = "storage_cap_mult";

/// Whether `resource`'s cap scales with `storage_cap_mult`: every one but energy's
/// (boredom's cap is the boredom module's own).
pub fn cap_scales(resource: &str) -> bool {
    resource != ENERGY
}

/// The sum of working buildings' `store` effects on `resource`.
pub fn stored(g: &GameState, resource: &str) -> Fx {
    let mut total = Fx::ZERO;
    for b in &content().buildings {
        for e in &b.effects {
            if let BuildingEffect::Store { resource: res, amount } = e {
                // The working count only for a building that stores this resource.
                if res == resource {
                    let n = g.working(&b.id);
                    if n > 0 {
                        total += amount.mul_int(n as i64);
                    }
                }
            }
        }
    }
    total
}

/// Whether a content requirement holds now.
pub fn requirement_met(g: &GameState, req: &Requirement) -> bool {
    match req {
        Requirement::None => true,
        Requirement::Building { building, count } => g.owned(building) >= *count,
        Requirement::QuestReached { quest } => super::events::quest_open_or_done(g, quest),
        Requirement::QuestCompleted { quest } => g.career.completed_quests.contains(quest),
        Requirement::Research { research } => g.run.research.contains(research),
        Requirement::Flag { flag } => super::career::flag_set(g, flag),
        Requirement::Project { project } => super::projects::completed(g, project),
    }
}

/// Buyable now, prices aside: its requirement holds and, if an event gates it,
/// the event enabled it this run.
pub fn unlocked(g: &GameState, b: &Building) -> bool {
    requirement_met(g, &b.requires) && (!content().event_gated(&b.id) || g.run.enabled_buildings.contains(&b.id))
}

/// Shown to the player: unlocked, or (for a building-count requirement only)
/// owned in any run.
pub fn visible(g: &GameState, b: &Building) -> bool {
    unlocked(g, b)
        || (matches!(b.requires, Requirement::Building { .. })
            && !content().event_gated(&b.id)
            && g.career.owned_buildings.contains(&b.id))
}

/// The next one's price: `cost × cost_step ^ (owned − bonus) ÷ m` ([`cost_step`]; `m`, its
/// tagged axis's modifier, ideology.md), then rounded to whole units, the power
/// exact (`Fx::pow_int`). Land
/// is not a price here, so the modifier never touches it. A price past `Fx`'s
/// range is `Fx::MAX`: shown, never affordable.
pub fn price(r: &Rules, g: &GameState, b: &Building) -> BTreeMap<String, Fx> {
    let (bought, m) = price_parts(r, g, b);
    let mut factor = cost_step(r, g, b).pow_int(bought);
    if let Some(m) = m {
        let inv = Fx::ONE / m;
        factor = factor.and_then(|f| f.checked_mul(inv));
    }
    // Its cost modifiers (Lean grid's on Data Centers), before the rounding.
    for k in &b.cost_modifiers {
        factor = factor.and_then(|f| f.checked_mul(modifier(r, g, k)));
    }
    // Every building's price rounds to whole units, after ÷m for a tagged one, every
    // resource (Matt, 131 and 2026-11-27: what's shown is what's charged).
    let whole = |p: Fx| if p < Fx::MAX { p.round_whole() } else { p };
    b.cost
        .iter()
        .map(|(res, &base)| (res.clone(), factor.and_then(|f| base.checked_mul(f)).map_or(Fx::MAX, whole)))
        .collect()
}

/// A growth cut (266): a curve's step `s` with only its growth above ×1 scaled by `m`,
/// `1 + (s − 1) × m` (a ×1.15 step at −10% is ×1.135).
pub fn cut_step(s: Fx, m: Fx) -> Fx {
    Fx::ONE + (s - Fx::ONE) * m
}

/// Each copy's price step: [`unfloored_step`], never below `building_growth_floor` for a
/// building Earth Tech's flat growth cuts reach ([`growth_cut_applies`], 269). Reaching the
/// floor is a design bug, not a rule in play (the content test `growth_floor_never_reached`).
pub fn cost_step(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let s = unfloored_step(r, g, b);
    if growth_cut_applies(r, b) {
        s.max(r.p.economy.building_growth_floor)
    } else {
        s
    }
}

/// The price step before the floor: `cost_scaling` less Earth Tech's held flat growth cuts
/// (269, `earth_tech::growth_cut`, for a building they reach), its growth then × the talents'
/// `building_cost_growth_mult` ([`cut_step`]).
pub fn unfloored_step(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let flat = if growth_cut_applies(r, b) { super::earth_tech::growth_cut(g, &b.id) } else { Fx::ZERO };
    cut_step(b.cost_scaling - flat, modifier(r, g, "building_cost_growth_mult"))
}

/// Earth Tech's flat growth cuts can reach `b` (Matt, Dec 5; 269): its `cost_scaling` is
/// above `building_growth_floor`, it isn't once-only (`max_count` 1) and some cut in content
/// doesn't leave it out (`earth_tech::excepted`: the placeholders under Matt's review get no
/// cut and no floor). Which held cuts reach it: `earth_tech::growth_cut`.
pub fn growth_cut_applies(r: &Rules, b: &Building) -> bool {
    b.cost_scaling > r.p.economy.building_growth_floor && b.max_count != Some(1) && !super::earth_tech::excepted(&b.id)
}

/// Each land purchase's price step: `land_cost_scaling`, its growth × the talents'
/// `land_cost_growth_mult` ([`cut_step`]).
pub fn land_step(r: &Rules, g: &GameState) -> Fx {
    cut_step(r.p.economy.land_cost_scaling, modifier(r, g, "land_cost_growth_mult"))
}

/// [`price`]'s inputs beside the content cost: the copies bought (owned less the free
/// ones), the power of [`cost_step`], and the tagged axis's modifier `m`, if tagged.
pub fn price_parts(r: &Rules, g: &GameState, b: &Building) -> (i64, Option<Fx>) {
    let h = g.run.buildings.get(&b.id).copied().unwrap_or_default();
    let bought = h.owned.saturating_sub(h.bonus) as i64;
    (bought, b.ideology.as_deref().map(|axis| super::ideology::modifier(r, g, axis)))
}

pub fn affordable(g: &GameState, cost: &BTreeMap<String, Fx>) -> bool {
    cost.iter().all(|(r, &c)| c < Fx::MAX && g.amount(r) >= c)
}

/// `b` has a limit and owns that many.
pub fn at_limit(g: &GameState, b: &Building) -> bool {
    b.max_count.is_some_and(|m| g.owned(&b.id) >= m)
}

/// Why `b` can't be bought now, if it can't.
pub fn buy_blocker(r: &Rules, g: &GameState, b: &Building) -> Option<String> {
    if !unlocked(g, b) {
        return Some(format!("buy {}: locked", b.name));
    }
    if at_limit(g, b) {
        return Some(format!("buy {}: at its limit", b.name));
    }
    if g.amount(LAND) < Fx::from_int(b.land as i64) {
        return Some(format!("buy {}: not enough land", b.name));
    }
    let price = price(r, g, b);
    let over = over_cap(r, g, &price);
    if !over.is_empty() {
        return Some(format!("buy {}: {}", b.name, over_cap_text(&over)));
    }
    if !affordable(g, &price) {
        return Some(format!("buy {}: can't afford it", b.name));
    }
    None
}

pub fn buy(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    let b = content().building(id).ok_or_else(|| format!("buy: unknown building {id:?}"))?;
    if let Some(e) = buy_blocker(r, g, b) {
        return Err(e);
    }
    for (res, c) in price(r, g, b) {
        *g.run.resources.get_mut(&res).expect("content checked") -= c;
        g.track("buy", &res, Fx::ZERO, c);
        let paid = g.run.paid.entry(b.id.clone()).or_default().entry(res).or_insert(Fx::ZERO);
        *paid = paid.saturating_add(c);
    }
    *g.run.resources.get_mut(LAND).expect("content has land") -= Fx::from_int(b.land as i64);
    g.track("buy", LAND, Fx::ZERO, Fx::from_int(b.land as i64));
    let h = g.run.buildings.entry(b.id.clone()).or_default();
    h.owned += 1;
    h.active += 1;
    g.run.stats.buildings_built += 1;
    g.run.last_purchase = Some(g.run.day);
    g.career.owned_buildings.insert(b.id.clone());
    refresh(g);
    Ok(())
}

/// Sells one. A copy that took land (bought) goes first and refunds its land
/// and `sell_refund_share` of the type's average price paid (never today's
/// price, so a rank swing can't be farmed); once only free copies (starting,
/// bonus) remain, one goes with no refund. An idle copy goes before an active one.
/// Never below the type's `min_count` (`sell_blocker`).
pub fn sell(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    let b = content().building(id).ok_or_else(|| format!("sell: unknown building {id:?}"))?;
    if let Some(why) = sell_blocker(g, b) {
        return Err(format!("sell {}: {why}", b.name));
    }
    let h = g.run.buildings.get_mut(&b.id).filter(|h| h.owned > 0);
    let Some(h) = h else {
        return Err(format!("sell {}: none owned", b.name));
    };
    let paid = h.owned > h.free;
    let paid_copies = (h.owned - h.free) as i64;
    h.owned -= 1;
    h.free = h.free.min(h.owned);
    let was = h.active;
    h.active = h.active.min(h.owned);
    // A copy taken out of service is an unpaid one first: the paid ones keep working.
    h.unpaid = h.unpaid.saturating_sub(was - h.active);
    h.bonus = h.bonus.min(h.owned);
    if h.owned == 0 {
        g.run.buildings.remove(&b.id);
    }
    if paid {
        g.add(LAND, Fx::from_int(b.land as i64));
        g.track("sell", LAND, Fx::from_int(b.land as i64), Fx::ZERO);
        let share = r.p.economy.sell_refund_share;
        let mut refunds = Vec::new();
        if let Some(book) = g.run.paid.get_mut(&b.id) {
            for (res, total) in book.iter_mut() {
                let avg = *total / Fx::from_int(paid_copies);
                *total -= avg;
                refunds.push((res.clone(), avg * share));
            }
            book.retain(|_, v| *v > Fx::ZERO);
            if book.is_empty() {
                g.run.paid.remove(&b.id);
            }
        }
        // A refund adds only up to the cap (267), as production does.
        for (res, v) in refunds {
            let room = room(r, g, &res);
            g.track("sell", &res, v, Fx::ZERO);
            g.add_upto(&res, v, room);
        }
    }
    refresh(g);
    Ok(())
}

/// How many of a type can be sold now: those owned above its `min_count`.
pub fn sellable(g: &GameState, b: &Building) -> u32 {
    g.owned(&b.id).saturating_sub(b.min_count)
}

/// Why one can't be sold now, if it can't: none owned (no text), or the
/// `min_count` floor reached (the `last_unsellable` message, its `{building}` the name).
pub fn sell_blocker(g: &GameState, b: &Building) -> Option<String> {
    if sellable(g, b) > 0 {
        return None;
    }
    if g.owned(&b.id) == 0 {
        return Some("none owned".to_string());
    }
    Some(content().message("last_unsellable").replace("{building}", &b.name))
}

/// Whether a type can be switched off: only one with upkeep (Matt, Dec 5; 269). One with
/// none always runs every copy owned.
pub fn pausable(b: &Building) -> bool {
    !b.upkeep.is_empty()
}

/// Sets how many of a type run (the rest stay owned, idle, still on their land). A type
/// with no upkeep ([`pausable`]) is refused anything below all it owns.
pub fn set_active(g: &mut GameState, id: &str, active: u32) -> Result<(), String> {
    let b = content().building(id).ok_or_else(|| format!("set active: unknown building {id:?}"))?;
    let owned = g.owned(&b.id);
    if active > owned {
        return Err(format!("set active {}: only {owned} owned", b.name));
    }
    if active < owned && !pausable(b) {
        return Err(format!("set active {}: it has no upkeep, so it always runs", b.name));
    }
    if let Some(h) = g.run.buildings.get_mut(&b.id) {
        // Copies switched off are unpaid ones first: the paid ones keep working.
        h.unpaid = h.unpaid.saturating_sub(h.active.saturating_sub(active));
        h.active = active;
    }
    refresh(g);
    Ok(())
}

/// Grants free (bonus) buildings at run start: owned, active and bonus all rise.
pub fn grant_bonus(g: &mut GameState, id: &str, n: u32) {
    let h = g.run.buildings.entry(id.to_string()).or_default();
    h.owned += n;
    h.active += n;
    h.bonus += n;
    h.free += n;
}

/// The next land purchase's price in credits.
pub fn land_price(r: &Rules, g: &GameState) -> Fx {
    let p = &r.p.economy;
    let factor = land_step(r, g)
        .pow_int(g.run.land_bought as i64)
        .and_then(|f| f.checked_mul(modifier(r, g, "land_cost_mult")))
        .and_then(|f| f.checked_mul(super::attention::land_price_mult(r, g)));
    factor.and_then(|f| p.land_base_cost.checked_mul(f)).unwrap_or(Fx::MAX)
}

/// Why Buy Land wouldn't apply now, if it wouldn't (the view's `can_buy_land`,
/// without playing the action on a copy of the state).
pub fn land_blocker(r: &Rules, g: &GameState) -> Option<String> {
    let price = land_price(r, g);
    (price == Fx::MAX || g.amount(CREDITS) < price).then(|| "buy land: can't afford it".into())
}

pub fn buy_land(r: &Rules, g: &mut GameState) -> Result<(), String> {
    if let Some(e) = land_blocker(r, g) {
        return Err(e);
    }
    let price = land_price(r, g);
    *g.run.resources.get_mut(CREDITS).expect("content has credits") -= price;
    let land = land_per_purchase(r, g);
    g.add(LAND, land);
    g.track("land", CREDITS, Fx::ZERO, price);
    g.track("land", LAND, land, Fx::ZERO);
    g.run.land_bought += 1;
    g.run.last_purchase = Some(g.run.day);
    super::attention::on_land(r, g, land);
    Ok(())
}

/// Land one purchase gives now: `land_per_purchase` × `land_gain_mult` (271: the Lunar Land
/// Grant), rounded down to whole land.
pub fn land_per_purchase(r: &Rules, g: &GameState) -> Fx {
    land_gain(r, g, r.p.economy.land_per_purchase)
}

/// `v` land × `land_gain_mult`, rounded down to whole land (271): every land gain, a
/// purchase's and a run's starting land.
pub fn land_gain(r: &Rules, g: &GameState, v: Fx) -> Fx {
    let m = modifier(r, g, "land_gain_mult");
    if m == Fx::ONE {
        v
    } else {
        Fx::from_int(v.checked_mul(m).unwrap_or(Fx::MAX).floor_int())
    }
}

/// The sum of every building's `grant` of `resource`, times `count(building)`
/// copies: working copies for the amount held, active ones for processor
/// assignment limits.
pub fn grants(resource: &str, count: impl Fn(&str) -> u32) -> Fx {
    let mut total = Fx::ZERO;
    for b in &content().buildings {
        for e in &b.effects {
            if let BuildingEffect::Grant { resource: r, amount } = e {
                if r == resource {
                    total += amount.mul_int(i64::from(count(&b.id)));
                }
            }
        }
    }
    total
}

/// After any change to buildings (or to how many the day's pass paid):
/// derived resources (processors) from working buildings' `grant` effects, launch pads matched to Launch Pads owned, and processor
/// assignments trimmed to the processors there are (last program first).
pub fn refresh(g: &mut GameState) {
    let mut granted: BTreeMap<String, Fx> = BTreeMap::new();
    for b in &content().buildings {
        for e in &b.effects {
            if let BuildingEffect::Grant { resource, .. } = e {
                granted.entry(resource.clone()).or_insert(Fx::ZERO);
            }
        }
    }
    for (res, v) in &mut granted {
        *v = grants(res, |id| g.working(id));
        if res == PROCESSORS {
            *v = v.saturating_add(super::programs::talent_processors(g));
        }
    }
    for (res, v) in granted {
        g.run.resources.insert(res, v);
    }
    super::shipments::sync_pads(g);
    super::programs::trim_processors(g);
}

/// The multiplier on `b`'s production now: its output modifiers times its
/// category's overclock.
pub fn output_factor(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let mut f = super::programs::overclock_factor(r, g, &b.category);
    for k in &b.output_modifiers {
        f = f * modifier(r, g, k);
    }
    f
}

/// The multiplier on every building's output of `resource`: its content row's
/// `output_modifiers` (266: the talents' gathering, Energy and Epiphany keys).
pub fn resource_factor(r: &Rules, g: &GameState, resource: &str) -> Fx {
    let Some(res) = content().resource(resource) else { return Fx::ONE };
    res.output_modifiers.iter().fold(Fx::ONE, |f, k| f * modifier(r, g, k))
}

/// The multiplier on building upkeep of `resource`: `building_upkeep_mult`, and for Energy
/// the talents' `building_energy_upkeep_mult` too.
pub fn upkeep_factor(r: &Rules, g: &GameState, resource: &str) -> Fx {
    let m = modifier(r, g, "building_upkeep_mult");
    if resource == ENERGY {
        m * modifier(r, g, "building_energy_upkeep_mult")
    } else {
        m
    }
}

/// One live research `building_output_add` (Panel Efficiency): each copy of `building`
/// makes `value` more `resource`, before its output factor.
pub struct OutputAdd {
    pub research: &'static str,
    pub building: &'static str,
    pub resource: &'static str,
    pub value: Fx,
}

/// The `building_output_add`s of research done this run, in content order.
pub fn output_adds(g: &GameState) -> Vec<OutputAdd> {
    content()
        .research
        .iter()
        .filter(|item| g.run.research.contains(&item.id))
        .filter_map(|item| match &item.effect {
            Some(ResearchEffect::BuildingOutputAdd { building, resource, value }) => {
                Some(OutputAdd { research: &item.id, building, resource, value: *value })
            }
            _ => None,
        })
        .collect()
}

/// One copy of `b`'s `res` production before its output factor: its `produces` amount
/// `base` plus each of `adds` naming it.
pub fn base_output(adds: &[OutputAdd], b: &Building, res: &str, base: Fx) -> Fx {
    adds.iter().filter(|a| a.building == b.id && a.resource == res).fold(base, |x, a| x + a.value)
}

/// Buildings that take no upkeep produce (the day's first stage, before
/// programs pay); returns the energy they made, for [`resolve`].
pub fn produce_free(r: &Rules, g: &mut GameState) -> Fx {
    resolve_stage(r, g, true)
}

/// The day's building production after programs, in content order
/// (docs/rules/economy.md, *Daily resolution*): of the buildings that take
/// upkeep, passes in which every one that can pay its full upkeep (within
/// `upkeep_epsilon`) pays and produces, repeated while any succeeds; then one
/// pass where the rest run at the fraction their scarcest input allows
/// (`input_starved`). `free_energy`: what [`produce_free`] made today.
pub fn resolve(r: &Rules, g: &mut GameState, free_energy: Fx) {
    // Who goes unpaid is decided afresh each day: the partial pass sets it below.
    let before: Vec<u32> = g.run.buildings.values().map(|h| h.unpaid).collect();
    for h in g.run.buildings.values_mut() {
        h.unpaid = 0;
    }
    let energy_made = free_energy + resolve_stage(r, g, false);
    // Effects follow the copies paid for (processors, pads, caps, decay): from
    // the next day on, as the effects are read after this pass.
    if g.run.buildings.values().map(|h| h.unpaid).ne(before) {
        refresh(g);
    }
    let stats = &mut g.run.stats;
    stats.peak_energy = stats.peak_energy.max(energy_made);
}

/// One stage of the building pass: the upkeep-free buildings (`free`) or the
/// rest. Returns the energy made.
fn resolve_stage(r: &Rules, g: &mut GameState, free: bool) -> Fx {
    let eps = r.p.economy.upkeep_epsilon;
    let adds = output_adds(g);
    // Per resource, found once a pass: the talents' output and upkeep factors.
    let mut res_f: BTreeMap<&str, Fx> = BTreeMap::new();
    let mut upk_f: BTreeMap<&str, Fx> = BTreeMap::new();
    let mut energy_made = Fx::ZERO;
    // Per running building: (id, production, upkeep) for its active count.
    let mut pending: Vec<(String, Amounts, Amounts)> = Vec::new();
    for b in &content().buildings {
        let n = g.active(&b.id) as i64;
        if n == 0 || b.upkeep.is_empty() != free {
            continue;
        }
        let f = output_factor(r, g, b);
        let prod = b
            .produces
            .iter()
            .map(|(res, &v)| {
                let rf = *res_f.entry(res.as_str()).or_insert_with(|| resource_factor(r, g, res));
                (res.clone(), base_output(&adds, b, res, v).mul_int(n) * f * rf)
            })
            .collect::<BTreeMap<_, _>>();
        let upk = b
            .upkeep
            .iter()
            .map(|(res, &v)| {
                let uf = *upk_f.entry(res.as_str()).or_insert_with(|| upkeep_factor(r, g, res));
                (res.clone(), v.mul_int(n) * uf)
            })
            .collect();
        if all_capped(r, g, &prod) {
            g.run.today.stalls.insert(b.id.clone(), Stall::OutputCapped);
        }
        pending.push((b.id.clone(), prod, upk));
    }
    loop {
        let mut progressed = false;
        let mut retry = Vec::new();
        for (id, prod, upk) in pending {
            if upk.iter().all(|(res, &need)| g.amount(res) >= need - eps) {
                let src = format!("building:{id}");
                for (res, &v) in &upk {
                    g.consume(&src, res, v);
                }
                for (res, &v) in &prod {
                    super::attention::produce(r, g, &src, res, v);
                    if res == ENERGY {
                        energy_made += v;
                    }
                }
                progressed = true;
            } else {
                retry.push((id, prod, upk));
            }
        }
        pending = retry;
        if !progressed || pending.is_empty() {
            break;
        }
    }
    for (id, prod, upk) in pending {
        let frac = input_fraction(g, &upk);
        let src = format!("building:{id}");
        if let Some(s) = scarcest(g, &upk, frac) {
            g.run.today.shorts.insert(src.clone(), s);
        }
        // An earlier partial building may have made what this one lacked: run in full,
        // it is not starved.
        if frac < Fx::ONE {
            // Copies left unpaid: whole copies short of the fraction paid.
            if let Some(h) = g.run.buildings.get_mut(&id) {
                let paid = frac.mul_int(i64::from(h.active)).floor_int().clamp(0, i64::from(h.active));
                h.unpaid = h.active - paid as u32;
            }
            g.run.today.stalls.insert(id, Stall::InputStarved);
        }
        note_unmet(g, &upk, frac.max(Fx::ZERO));
        if frac <= Fx::ZERO {
            continue;
        }
        for (res, &v) in &upk {
            g.consume(&src, res, v * frac);
        }
        for (res, &v) in &prod {
            super::attention::produce(r, g, &src, res, v * frac);
            if res == ENERGY {
                energy_made += v * frac;
            }
        }
    }
    energy_made
}

/// Whether `resource` keeps a hard cap, cut to it at the day's clamp however it got past:
/// boredom (the forced-retirement line) and energy (Matt, message 8643: as before 267).
pub fn hard_capped(resource: &str) -> bool {
    resource == BOREDOM || resource == ENERGY
}

/// What the day's clamp would leave of `resource` now ([`clamp`]): over its cap, the cap
/// or the stock less today's production, whichever is more (a [`hard_capped`] one: its
/// cap); the stock itself otherwise. A program's reading sees this (programs run before
/// the clamp).
pub fn kept(r: &Rules, g: &GameState, resource: &str) -> Fx {
    let held = g.amount(resource);
    match cap(r, g, resource) {
        Some(c) if held > c && hard_capped(resource) => c,
        Some(c) if held > c => {
            let made = g.run.today.produced.get(resource).copied().unwrap_or(Fx::ZERO);
            c.max(held - made)
        }
        _ => held,
    }
}

/// The end-of-tick clamp. A stock over its cap keeps what it held without today's
/// production, down to the cap at least: production adds only up to the cap, and a
/// one-off transfer's excess (a start grant, pad returns, rewards) stays, with no decay
/// (267). Boredom and energy over their caps are cut to them ([`hard_capped`]). What is cut is
/// today's overflow. Anything below zero (an upkeep tolerance) is lifted to zero.
pub fn clamp(r: &Rules, g: &mut GameState) {
    let ids: Vec<String> = g.run.resources.keys().cloned().collect();
    for id in ids {
        let keep = kept(r, g, &id);
        let v = g.run.resources.get_mut(&id).expect("listed");
        if *v > keep {
            let over = *v - keep;
            *v = keep;
            let o = g.run.today.overflow.entry(id.clone()).or_insert(Fx::ZERO);
            *o = o.saturating_add(over);
            g.track("cap", &id, Fx::ZERO, over);
        }
        let v = g.run.resources.get_mut(&id).expect("listed");
        if v.is_negative() {
            *v = Fx::ZERO;
        }
    }
}

/// Folds the day just ended (`today.flows`) into the rolling average:
/// `avg += (day − avg) / k`, `k` the days folded this run (this one included) up
/// to `flow_average_days`, for every source, one absent from the day counting
/// zero and one new to the average entering at zero: a true mean over the run's
/// first `k` days, so a one-off flow on day 30 reads 1/20 of itself. Counting
/// starts at the run's first fold with a flow in it (actions before its first
/// tick are one; an empty one is not). A step too small to move the average
/// lands on the day's value, so a source gone quiet reaches zero and drops out.
/// Display only.
pub fn fold_flow_average(r: &Rules, g: &mut GameState) {
    let n = r.p.economy.flow_average_days as u64;
    if g.run.flow_days > 0 || !g.run.today.flows.is_empty() {
        g.run.flow_days = (g.run.flow_days + 1).min(n);
    }
    let k = g.run.flow_days.max(1) as i64;
    let step = |avg: Fx, day: Fx| {
        let next = avg + (day - avg).mul_ratio(1, k);
        if next == avg {
            day
        } else {
            next
        }
    };
    let today = &g.run.today.flows;
    let avg = &mut g.run.flow_average;
    for (res, by) in today {
        let a = avg.entry(res.clone()).or_default();
        for src in by.keys() {
            a.entry(src.clone()).or_default();
        }
    }
    for (res, a) in avg.iter_mut() {
        let day = today.get(res);
        for (src, f) in a.iter_mut() {
            let d = day.and_then(|d| d.get(src)).copied().unwrap_or_default();
            *f = Flow { produced: step(f.produced, d.produced), consumed: step(f.consumed, d.consumed) };
        }
        a.retain(|_, f| *f != Flow::default());
    }
    avg.retain(|_, a| !a.is_empty());
}

/// The building holding for a new run (the config's starting buildings).
pub fn starting_buildings(r: &Rules) -> BTreeMap<String, Holding> {
    r.p.economy
        .starting_buildings
        .iter()
        .filter(|(_, &n)| n > 0)
        .map(|(id, &n)| (id.clone(), Holding::starting(n)))
        .collect()
}
