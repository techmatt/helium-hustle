//! Buildings and land (docs/rules/buildings.md): what is unlocked and shown, prices and
//! their steps, buying, selling, switching off, bonus copies and land. Split from
//! `economy.rs` (resources, caps and the day's resolution), whose names it shares.

use super::*;

/// Whether a content requirement holds now.
pub fn requirement_met(g: &GameState, req: &Requirement) -> bool {
    match req {
        Requirement::None => true,
        Requirement::Building { building, count } => g.owned(building) >= *count,
        Requirement::QuestReached { quest } => crate::modules::events::quest_open_or_done(g, quest),
        Requirement::QuestCompleted { quest } => g.career.completed_quests.contains(quest),
        Requirement::Research { research } => g.run.research.contains(research),
        Requirement::Flag { flag } => crate::modules::career::flag_set(g, flag),
        Requirement::Project { project } => crate::modules::projects::completed(g, project),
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
    let mut out: BTreeMap<String, Fx> = b
        .cost
        .iter()
        .map(|(res, &base)| (res.clone(), factor.and_then(|f| base.checked_mul(f)).map_or(Fx::MAX, whole)))
        .collect();
    // Research surcharges (289, Grid Recalibration's on power plants): flat, after the
    // growth, the factors and the rounding, the same on every copy.
    for (_, res, add) in crate::modules::research::cost_adds(g, &b.id) {
        let p = crate::state::slot(&mut out, res);
        *p = p.saturating_add(add);
    }
    out
}

/// A growth cut (266): a curve's step `s` with only its growth above ×1 scaled by `m`,
/// `1 + (s − 1) × m` (a ×1.15 step at −10% is ×1.135).
pub fn cut_step(s: Fx, m: Fx) -> Fx {
    Fx::ONE + (s - Fx::ONE) * m
}

/// Each copy's price step: [`unfloored_step`], never below `building_growth_floor` for a
/// building the flat growth cuts reach ([`growth_cut_applies`], 269). Reaching the
/// floor is a design bug, not a rule in play (the content test `growth_floor_never_reached`).
pub fn cost_step(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let s = unfloored_step(r, g, b);
    if growth_cut_applies(r, b) {
        s.max(r.p.economy.building_growth_floor)
    } else {
        s
    }
}

/// The price step before the floor: `cost_scaling` less the flat growth cuts done this run
/// (269, `research::growth_cut`, for a building they reach), its growth then × the talents'
/// `building_cost_growth_mult` ([`cut_step`]).
pub fn unfloored_step(r: &Rules, g: &GameState, b: &Building) -> Fx {
    let flat = if growth_cut_applies(r, b) { crate::modules::research::growth_cut(g, &b.id) } else { Fx::ZERO };
    cut_step(b.cost_scaling - flat, modifier(r, g, "building_cost_growth_mult"))
}

/// The flat growth cuts (Modular Construction since 350) can reach `b` (Matt, Dec 5; 269): its `cost_scaling` is
/// above `building_growth_floor`, it isn't once-only (`max_count` 1) and some cut in content
/// doesn't leave it out (`research::growth_cut_excepted`: the Act 3+ placeholders get no
/// cut and no floor). Which cuts done reach it: `research::growth_cut`.
pub fn growth_cut_applies(r: &Rules, b: &Building) -> bool {
    b.cost_scaling > r.p.economy.building_growth_floor
        && b.max_count != Some(1)
        && !crate::modules::research::growth_cut_excepted(&b.id)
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
    (bought, b.ideology.as_deref().map(|axis| crate::modules::ideology::modifier(r, g, axis)))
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
    Some(match buy_blocked(r, g, b)? {
        Blocked::Locked => format!("buy {}: locked", b.name),
        Blocked::AtLimit => format!("buy {}: at its limit", b.name),
        Blocked::Land => format!("buy {}: not enough land", b.name),
        Blocked::OverCap(over) => format!("buy {}: {}", b.name, over_cap_text(&over)),
        Blocked::Afford => format!("buy {}: can't afford it", b.name),
    })
}

/// [`buy_blocker`] is `None`, for one whose price and over-cap list are in hand (the view's
/// card, 305: worked out once a card).
pub fn buyable_at(g: &GameState, b: &Building, price: &Amounts, over: &[String]) -> bool {
    blocked_before_price(g, b).is_none() && blocked_at_price(g, price, over).is_none()
}

/// Why `b` can't be bought now, if it can't: [`buy_blocker`]'s reason before it is worded
/// (`action::classify` maps it to a `Refusal`).
pub(crate) fn buy_blocked(r: &Rules, g: &GameState, b: &Building) -> Option<Blocked> {
    blocked_before_price(g, b).or_else(|| {
        let price = price(r, g, b);
        let over = over_cap(r, g, &price);
        blocked_at_price(g, &price, &over)
    })
}

/// Why [`buy_blocker`] refuses, in the order it checks.
pub(crate) enum Blocked {
    Locked,
    AtLimit,
    Land,
    OverCap(Vec<String>),
    Afford,
}

fn blocked_before_price(g: &GameState, b: &Building) -> Option<Blocked> {
    if !unlocked(g, b) {
        return Some(Blocked::Locked);
    }
    if at_limit(g, b) {
        return Some(Blocked::AtLimit);
    }
    if g.amount(LAND) < Fx::from_int(b.land as i64) {
        return Some(Blocked::Land);
    }
    None
}

fn blocked_at_price(g: &GameState, price: &Amounts, over: &[String]) -> Option<Blocked> {
    if !over.is_empty() {
        return Some(Blocked::OverCap(over.to_vec()));
    }
    if !affordable(g, price) {
        return Some(Blocked::Afford);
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
    if b.id == crate::modules::shipments::MASS_DRIVER {
        crate::modules::shipments::driver_sold(g);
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
    let h = crate::state::slot(&mut g.run.buildings, id);
    h.owned += n;
    h.active += n;
    h.bonus += n;
    h.free += n;
}

/// The next land purchase's price in credits: the base × the step per purchase this run ×
/// `land_cost_mult`, plus ATLAS's Land rush extra (306).
pub fn land_price(r: &Rules, g: &GameState) -> Fx {
    let p = &r.p.economy;
    let factor =
        land_step(r, g).pow_int(g.run.land_bought as i64).and_then(|f| f.checked_mul(modifier(r, g, "land_cost_mult")));
    factor
        .and_then(|f| p.land_base_cost.checked_mul(f))
        .map(|v| v.saturating_add(crate::modules::attention::land_price_add(g)))
        .unwrap_or(Fx::MAX)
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
    crate::modules::attention::atlas::on_land_price(g, price);
    Ok(())
}

/// Land owned now (307: ATLAS's notice and strength): the free land plus the land under
/// the paid copies of every building (free and bonus copies take none).
pub fn land_owned(g: &GameState) -> Fx {
    let c = content();
    let built: i64 = g
        .run
        .buildings
        .iter()
        .map(|(id, h)| c.building(id).map_or(0, |b| i64::from(h.owned.saturating_sub(h.free)) * b.land as i64))
        .sum();
    g.amount(LAND).saturating_add(Fx::from_int(built))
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
        v.checked_mul(m).unwrap_or(Fx::MAX).floor_whole()
    }
}
