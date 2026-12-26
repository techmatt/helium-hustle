//! **shipments**: launch pads, loading, launching, payouts and pads' return timers
//! (docs/rules/shipments.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::state::{GameState, Pad};

use super::economy::CREDITS;

pub const LAUNCH_PAD: &str = "launch_pad";
pub const PROPELLANT: &str = "propellant";
/// 271: each copy is one segment of the Mass Driver's rail.
pub const MASS_DRIVER: &str = "mass_driver";

pub static DEF: ModuleDef = ModuleDef {
    id: "shipments",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param(
                "base_values",
                K::FxMap,
                Some(("0", "1000000")),
                "the tradeable goods and each one's credits per unit at demand 1",
            ),
            param("pad_cargo_capacity", K::Fx, Some(("1", "1000000")), "cargo a pad holds when full"),
            param("fuel_per_pad", K::Fx, Some(("0", "1000000")), "propellant burned per launch"),
            param("energy_per_pad", K::Fx, Some(("0", "1000000")), "energy one pad launch draws (Matt, Dec 18)"),
            param(
                "load_per_execution",
                K::Fx,
                Some(("0", "1000000")),
                "units Load Pads puts on each pad, before research",
            ),
            param(
                "launch_cooldown",
                K::Int,
                Some(("0", "100000")),
                "days a pad is returning after a launch: it neither loads nor launches",
            ),
            param(
                "driver_cargo_per_segment",
                K::Fx,
                Some(("0", "1000000")),
                "cargo each Mass Driver segment loads a day from its good's stockpile",
            ),
            param("driver_capacity", K::Fx, Some(("1", "1000000")), "cargo the Mass Driver launches at once"),
            param(
                "driver_energy",
                K::Fx,
                Some(("0", "1000000")),
                "energy one Mass Driver launch draws, before driver_energy_mult",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub base_values: BTreeMap<String, Fx>,
    pub pad_cargo_capacity: Fx,
    pub fuel_per_pad: Fx,
    pub energy_per_pad: Fx,
    pub load_per_execution: Fx,
    pub launch_cooldown: u32,
    pub driver_cargo_per_segment: Fx,
    pub driver_capacity: Fx,
    pub driver_energy: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let base_values = mc.fx_map("base_values");
        if let Some(g) = base_values.keys().find(|g| content().resource(g).is_none()) {
            return Err(format!("config: modules.shipments.params.base_values.{g}: unknown resource"));
        }
        if base_values.is_empty() {
            return Err("config: modules.shipments.params.base_values: no tradeable goods".into());
        }
        Ok(Params {
            base_values,
            pad_cargo_capacity: mc.fx("pad_cargo_capacity"),
            fuel_per_pad: mc.fx("fuel_per_pad"),
            energy_per_pad: mc.fx("energy_per_pad"),
            load_per_execution: mc.fx("load_per_execution"),
            launch_cooldown: mc.int("launch_cooldown") as u32,
            driver_cargo_per_segment: mc.fx("driver_cargo_per_segment"),
            driver_capacity: mc.fx("driver_capacity"),
            driver_energy: mc.fx("driver_energy"),
        })
    }
}

/// A pad may be set to `good` now: the active quest's `pad_goods`, if it
/// names any, hold every pad to them (docs/rules/shipments.md).
pub fn allowed(g: &GameState, good: &str) -> bool {
    super::events::active_quest(g)
        .and_then(|q| q.pad_goods.as_ref())
        .is_none_or(|goods| goods.iter().any(|x| x == good))
}

/// The tradeable goods, in content resource order.
pub fn goods(r: &Rules) -> Vec<String> {
    content()
        .resources
        .iter()
        .filter(|res| r.p.shipments.base_values.contains_key(&res.id))
        .map(|res| res.id.clone())
        .collect()
}

/// One pad per Launch Pad owned: new pads start with No cargo (the player
/// picks the good); selling drops the last pad (and its cargo).
pub fn sync_pads(g: &mut GameState) {
    let n = g.owned(LAUNCH_PAD) as usize;
    g.run.pads.truncate(n);
    while g.run.pads.len() < n {
        g.run.pads.push(Pad { good: None, paused: false, cargo: Fx::ZERO, cooldown: 0 });
    }
}

/// The good pad `i` carries, `None` for No cargo.
pub fn pad_good(g: &GameState, i: usize) -> Option<&str> {
    g.run.pads[i].good.as_deref()
}

/// A pad runs if it is among the first working Launch Pads (active, upkeep paid).
pub fn pad_active(g: &GameState, i: usize) -> bool {
    i < g.working(LAUNCH_PAD) as usize
}

/// A pad's cargo when full: (`pad_cargo_capacity` + the completed quests' `pad_capacity`, side
/// quest 1.a Big Launch's) × `pad_capacity_mult` (the talents').
pub fn pad_capacity(r: &Rules, g: &GameState) -> Fx {
    let added = super::events::pad_capacity_adds(g).fold(Fx::ZERO, |sum, (_, x)| sum + x);
    (r.p.shipments.pad_cargo_capacity + added) * modifier(r, g, "pad_capacity_mult")
}

/// Units one Load puts on a pad: the research value if bought, else the
/// config's, times `cargo_capacity_mult`.
pub fn load_amount(r: &Rules, g: &GameState) -> Fx {
    let mut per = r.p.shipments.load_per_execution;
    for effect in super::research::live_effects(g) {
        if let ResearchEffect::LoadPerExecution { value } = effect {
            per = *value;
        }
    }
    per * modifier(r, g, "cargo_capacity_mult")
}

/// Load Pads: each active, unpaused pad not returning takes up to the load amount
/// from its good's stockpile, to its capacity; pads load in loading-priority
/// order of their goods (pad order within a good), so a short stockpile goes
/// to the higher-priority good's pads first. A No-cargo pad loads nothing.
/// With `only`, just that good's pads (`load pads <good>`).
pub fn load(r: &Rules, g: &mut GameState, only: Option<&str>) {
    let per = load_amount(r, g);
    let cap = pad_capacity(r, g);
    let rank =
        |good: Option<&str>| g.run.loading_priority.iter().position(|x| Some(x.as_str()) == good).unwrap_or(usize::MAX);
    let mut order: Vec<usize> = (0..g.run.pads.len()).filter(|&i| on(g, i, only)).collect();
    order.sort_by_key(|&i| (rank(pad_good(g, i)), i));
    for i in order {
        let take = load_take(g, i, per, cap);
        if take > Fx::ZERO {
            let good = pad_good(g, i).expect("only a pad with a good loads").to_string();
            *g.run.resources.get_mut(&good).expect("content good") -= take;
            g.track("pads", &good, Fx::ZERO, take);
            g.run.pads[i].cargo += take;
        }
    }
}

/// What Load puts aboard pad `i` now (0 when No cargo, paused, inactive,
/// returning, full or out of the good).
fn load_take(g: &GameState, i: usize, per: Fx, cap: Fx) -> Fx {
    let Some(good) = pad_good(g, i) else { return Fx::ZERO };
    if !pad_active(g, i) || g.run.pads[i].paused || returning(g, i) {
        return Fx::ZERO;
    }
    per.min(cap - g.run.pads[i].cargo).min(g.amount(good)).max(Fx::ZERO)
}

/// Whether Load would put anything aboard `only`'s pads now (a `load pads`
/// line with nothing to load is done).
pub fn would_load(r: &Rules, g: &GameState, only: Option<&str>) -> bool {
    let (per, cap) = (load_amount(r, g), pad_capacity(r, g));
    (0..g.run.pads.len()).any(|i| on(g, i, only) && load_take(g, i, per, cap) > Fx::ZERO)
}

/// Whether Launch Pads would launch any of `only`'s pads now (a `launch
/// pads` line with none is done).
pub fn would_launch(r: &Rules, g: &GameState, only: Option<&str>) -> bool {
    (0..g.run.pads.len()).any(|i| launches(r, g, i, only))
}

/// Pad `i` launches under Launch Pads for `only`: its good, unpaused,
/// ready.
pub fn launches(r: &Rules, g: &GameState, i: usize, only: Option<&str>) -> bool {
    on(g, i, only) && !g.run.pads[i].paused && ready(r, g, i)
}

/// A pad can launch now: active, not returning, cargo aboard, fuel in stock and (405) the
/// launch's energy on hand (only a pad with a good holds cargo).
pub fn can_launch(r: &Rules, g: &GameState, i: usize) -> bool {
    let p = &g.run.pads[i];
    pad_active(g, i)
        && p.good.is_some()
        && p.cooldown == 0
        && p.cargo > Fx::ZERO
        && g.amount(PROPELLANT) >= fuel(r, g)
        && powered(r, g)
}

/// (405) Energy one pad launch draws: `energy_per_pad`, the full amount however little cargo
/// is aboard.
pub fn launch_energy(r: &Rules) -> Fx {
    r.p.shipments.energy_per_pad
}

/// (405) The energy on hand covers a pad launch's draw ([`energy_on_hand`]).
pub fn powered(r: &Rules, g: &GameState) -> bool {
    energy_on_hand(r, g) >= launch_energy(r)
}

/// Propellant one pad launch burns now: `fuel_per_pad` × `launch_fuel_mult` (271: Momentum
/// Tether).
pub fn fuel(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.fuel_per_pad * modifier(r, g, "launch_fuel_mult")
}

/// A pad is ready: full and able to launch now. The one rule behind Launch
/// Pads (unpaused pads: [`launches`]) and the view's Ready badge.
pub fn ready(r: &Rules, g: &GameState, i: usize) -> bool {
    g.run.pads[i].cargo >= pad_capacity(r, g) && can_launch(r, g, i)
}

/// Pad `i` carries `only` (`None`: every pad, No cargo included).
pub fn on(g: &GameState, i: usize, only: Option<&str>) -> bool {
    only.is_none_or(|good| pad_good(g, i) == Some(good))
}

/// Launch Pads: every active, unpaused, full pad that can launch does, in
/// pad order. With `only`, just that good's pads (`launch pads <good>`).
pub fn launch_full(r: &Rules, g: &mut GameState, only: Option<&str>) {
    for i in 0..g.run.pads.len() {
        if launches(r, g, i, only) {
            launch(r, g, i);
        }
    }
}

/// Pad `i` is idle: no cargo aboard and not returning (a No-cargo pad not
/// returning always is; 403: an empty pad waiting out its return is not idle).
/// The `idle pads` reading counts them.
pub fn idle(g: &GameState, i: usize) -> bool {
    g.run.pads[i].cargo == Fx::ZERO && !returning(g, i)
}

/// Pad `i` is returning (403): its `launch_cooldown` days after a launch, when it neither
/// loads nor launches. The `returning pads` reading counts these.
pub fn returning(g: &GameState, i: usize) -> bool {
    g.run.pads[i].cooldown > 0
}

/// Pads carrying `good` now.
pub fn pads_on(g: &GameState, good: &str) -> u32 {
    (0..g.run.pads.len()).filter(|&i| on(g, i, Some(good))).count() as u32
}

/// `set pads <good> up to N` (468): while fewer than `n` pads carry `good`, others switch to it
/// as by hand ([`set_pad_good`]: cargo back to its stockpile, the return timer and the pause
/// kept), No cargo first, then empty, then returning, then loaded, least cargo first, ties in
/// pad order. `Err`: still fewer than `n` once every pad that can has switched, and why, as the
/// player reads it.
pub fn point_pads(r: &Rules, g: &mut GameState, good: &str, n: u32) -> Result<(), String> {
    let short = n.saturating_sub(pads_on(g, good)) as usize;
    if short == 0 {
        return Ok(());
    }
    if !allowed(g, good) {
        let name = content().resource(good).map_or(good, |x| x.name.as_str());
        return Err(format!("the active quest doesn't allow {name} on a pad"));
    }
    let mut others: Vec<usize> = (0..g.run.pads.len()).filter(|&i| !on(g, i, Some(good))).collect();
    // `false` sorts first, and the sort is stable: ties stay in pad order.
    others.sort_by_key(|&i| {
        let p = &g.run.pads[i];
        let set = p.good.is_some();
        (set, set && !idle(g, i), set && !returning(g, i), p.cargo)
    });
    for &i in others.iter().take(short) {
        set_pad_good(r, g, i as u32, Some(good))?;
    }
    match g.run.pads.len() {
        have if have >= n as usize => Ok(()),
        0 => Err(format!("you have no pads, and this line needs {n}")),
        1 => Err(format!("you have 1 pad, and this line needs {n}")),
        have => Err(format!("you have {have} pads, and this line needs {n}")),
    }
}

/// The credits a pad's cargo fetches now.
pub fn payout(r: &Rules, g: &GameState, i: usize) -> Fx {
    let Some(good) = pad_good(g, i) else { return Fx::ZERO };
    pay(r, g, good, g.run.pads[i].cargo)
}

/// `good`'s demand as a launch reads it: the market's, × completed projects' `demand_mult`
/// for it (271: the Fusion Accord's Helium-3), past the demand ceiling.
pub fn demand_at_launch(g: &GameState, good: &str) -> Fx {
    let demand = g.run.markets.get(good).map_or(Fx::ZERO, |m| m.demand);
    demand * super::projects::demand_mult(g, good)
}

/// What `cargo` of `good` fetches launched now: `base value × demand at launch × cargo ×
/// shipment_credit_mult` (a pad's launch and the Mass Driver's alike), the same in every act
/// (489, Matt). What is paid is this × `income::credit_factor`.
pub fn pay(r: &Rules, g: &GameState, good: &str, cargo: Fx) -> Fx {
    let base = r.p.shipments.base_values.get(good).copied().unwrap_or(Fx::ZERO);
    base * demand_at_launch(g, good) * cargo * modifier(r, g, "shipment_credit_mult")
}

/// Launches pad `i` (checked by the caller): burns fuel, draws its energy (405), pays `base
/// value × demand × cargo × shipment_credit_mult`, lowers the good's demand level and starts its
/// return timer (403). A full pad's also eases boredom ([`ease_boredom`]).
pub fn launch(r: &Rules, g: &mut GameState, i: usize) {
    let fuel = fuel(r, g);
    g.consume("launch", PROPELLANT, fuel);
    g.consume("launch", super::economy::ENERGY, launch_energy(r));
    let good = pad_good(g, i).expect("a pad with cargo has a good").to_string();
    let cargo = g.run.pads[i].cargo;
    let cap = pad_capacity(r, g);
    let p = &mut g.run.pads[i];
    p.cargo = Fx::ZERO;
    p.cooldown = r.p.shipments.launch_cooldown;
    record_launch(r, g, "launch", &good, cargo, cap);
    if cargo >= cap {
        ease_boredom(g);
    }
}

/// The boredom source of [`ease_boredom`].
pub const FULL_LAUNCH_SOURCE: &str = "full_launch";

/// (497) A full pad's launch, a program's or by hand, takes the talents'
/// `pad_launch_boredom_cut` off boredom: flat, no ideology or Dream multiplier, never below
/// zero. Nothing in Sandbox, where boredom is frozen (a launch by hand falls between days,
/// past `cheat::sandbox_hold`).
fn ease_boredom(g: &mut GameState) {
    if g.run.sandbox {
        return;
    }
    let cut = super::cortex::bonus(g, "pad_launch_boredom_cut").min(g.amount(super::economy::BOREDOM));
    if cut > Fx::ZERO {
        g.add(super::economy::BOREDOM, -cut);
        g.track(FULL_LAUNCH_SOURCE, super::economy::BOREDOM, Fx::ZERO, cut);
    }
}

/// A launch's pay and its marks, a pad's or the Mass Driver's (`src`, the credits' flow
/// source): pays [`pay`] (into `produce`, which applies the credit factor), counts a shipment for the run and (270) the timeline, weighted by
/// how full it was against `cap` (at most 1; not in Sandbox, which counts nothing toward the
/// timeline: cheats.md, *Sandbox*), raises the run's bests, lowers the good's demand level and
/// checks the shipment achievements. Every mark reads the credits paid: the pay times the
/// credit factor (the credit record, Fringe Dividends; 297), taken before they land.
fn record_launch(r: &Rules, g: &mut GameState, src: &str, good: &str, cargo: Fx, cap: Fx) {
    let pay = pay(r, g, good, cargo);
    let paid = pay * super::income::credit_factor(r, g);
    let demand = g.run.markets.get(good).map_or(Fx::ZERO, |m| m.demand);
    super::income::produce(r, g, src, CREDITS, pay);
    g.run.stats.shipments += 1;
    let full = if cap > Fx::ZERO { (cargo / cap).min(Fx::ONE) } else { Fx::ONE };
    // 363: a `quest_launches` quest (Feed the Yards) counts only the launches made while open.
    let quest = super::events::active_quest(g)
        .is_some_and(|e| matches!(e.condition, crate::content::Condition::QuestLaunches { .. }));
    if let Some(t) = g.counted_timeline() {
        t.launches = t.launches.saturating_add(full);
        if quest {
            t.quest_launches = t.quest_launches.saturating_add(full);
        }
    }
    g.run.stats.best_launch = g.run.stats.best_launch.max(paid);
    g.run.stats.trade_credits = g.run.stats.trade_credits.saturating_add(paid);
    g.run.stats.year_pay = g.run.stats.year_pay.saturating_add(paid);
    // 310's read: what the speculators took off this launch (its pay with none on the market,
    // less what it paid; the demand multipliers cancel).
    let clean = g.run.markets.get(good).map_or(Fx::ZERO, |m| super::demand::without_speculators(r, m));
    if demand > Fx::ZERO && clean > demand {
        let take = (paid * clean / demand - paid).max(Fx::ZERO);
        g.run.stats.speculator_take = g.run.stats.speculator_take.saturating_add(take);
        g.run.stats.year_take = g.run.stats.year_take.saturating_add(take);
    }
    let best = crate::state::slot(&mut g.run.stats.best_cargo, good);
    *best = (*best).max(cargo);
    let sent = crate::state::slot(&mut g.run.stats.shipped, good);
    *sent = sent.saturating_add(cargo);
    let today = crate::state::slot(&mut g.run.today.shipped, good);
    *today = today.saturating_add(cargo);
    if src == MASS_DRIVER {
        g.run.stats.driver_cargo = g.run.stats.driver_cargo.saturating_add(cargo);
    }
    g.activity("shipment", good, Some(paid), Some(cargo));
    super::demand::on_launch(r, g, good, paid);
    super::achievements::on_shipment(r, g, good, paid);
}

/// Energy one Mass Driver launch draws now: `driver_energy` × `driver_energy_mult` (271).
pub fn driver_energy(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.driver_energy * modifier(r, g, "driver_energy_mult")
}

/// The energy a launch can draw (the Mass Driver's pulse; 405, a pad's): on hand, but no more
/// than the energy cap holds (the day's production past the cap is cut at the clamp), so the
/// pulse needs storage for it and the view's reading after the day agrees with the launch.
pub fn energy_on_hand(r: &Rules, g: &GameState) -> Fx {
    let e = g.amount(super::economy::ENERGY);
    super::economy::cap(r, g, super::economy::ENERGY).map_or(e, |c| e.min(c))
}

/// Cargo the Mass Driver loads a day now: `driver_cargo_per_segment` × its working segments.
pub fn driver_per_day(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.driver_cargo_per_segment.mul_int(i64::from(g.working(MASS_DRIVER)))
}

/// (398) The Mass Driver's cargo is full (`driver_capacity`): it launches once the energy on
/// hand covers its pulse.
pub fn driver_ready(r: &Rules, g: &GameState) -> bool {
    g.run.driver.cargo >= r.p.shipments.driver_capacity
}

/// The Mass Driver's day (271; after the buildings' day, so today's energy is in): with a
/// good and a segment working, it loads [`driver_per_day`] from the good's stockpile up to
/// `driver_capacity`; once full ([`driver_ready`]), it launches if the energy on hand covers its pulse
/// ([`driver_energy`]), paying as a pad launch does (a full launch for the timeline's count).
/// No pad, no Load, no propellant.
pub fn driver_day(r: &Rules, g: &mut GameState) {
    let Some(good) = g.run.driver.good.clone() else { return };
    if g.working(MASS_DRIVER) == 0 {
        return;
    }
    let cap = r.p.shipments.driver_capacity;
    let take = driver_per_day(r, g).min(cap - g.run.driver.cargo).min(g.amount(&good)).max(Fx::ZERO);
    if take > Fx::ZERO {
        g.consume(MASS_DRIVER, &good, take);
        g.run.driver.cargo += take;
    }
    let pulse = driver_energy(r, g);
    if driver_ready(r, g) && energy_on_hand(r, g) >= pulse {
        g.consume(MASS_DRIVER, super::economy::ENERGY, pulse);
        let cargo = std::mem::take(&mut g.run.driver.cargo);
        record_launch(r, g, MASS_DRIVER, &good, cargo, cap);
    }
}

/// Sets the good the Mass Driver carries (`None`: none): refused without a Mass Driver
/// segment owned, for a good that isn't tradeable or that the active quest holds pads off.
/// Its cargo returns to the old good's stockpile, past the cap if need be (as a pad's).
pub fn set_driver_good(r: &Rules, g: &mut GameState, good: Option<&str>) -> Result<(), String> {
    if g.owned(MASS_DRIVER) == 0 {
        return Err("set mass driver good: no Mass Driver built".into());
    }
    if let Some(good) = good {
        if !r.p.shipments.base_values.contains_key(good) {
            return Err(format!("set mass driver good: {good:?} is not a tradeable good"));
        }
        if !allowed(g, good) {
            return Err(format!("set mass driver good: the active quest holds launches off {good:?}"));
        }
    }
    if g.run.driver.good.as_deref() == good {
        return Ok(());
    }
    if let Some(old) = g.run.driver.good.clone() {
        let cargo = std::mem::take(&mut g.run.driver.cargo);
        if cargo > Fx::ZERO {
            g.add(&old, cargo);
            g.track(MASS_DRIVER, &old, cargo, Fx::ZERO);
        }
    }
    g.run.driver.good = good.map(str::to_string);
    Ok(())
}

/// The last Mass Driver segment sold (290): the cargo aboard returns to its good's stockpile,
/// past the cap if need be, as a change of good does.
pub fn driver_sold(g: &mut GameState) {
    if g.owned(MASS_DRIVER) > 0 {
        return;
    }
    let cargo = std::mem::take(&mut g.run.driver.cargo);
    if let (Some(good), true) = (g.run.driver.good.clone(), cargo > Fx::ZERO) {
        g.add(&good, cargo);
        g.track(MASS_DRIVER, &good, cargo, Fx::ZERO);
    }
}

/// A player's manual launch: works on a paused pad, needs only some cargo.
pub fn launch_action(r: &Rules, g: &mut GameState, pad: u32) -> Result<(), String> {
    let i = pad as usize;
    if i >= g.run.pads.len() {
        return Err(format!("launch: no pad {}", pad + 1));
    }
    if !can_launch(r, g, i) {
        return Err(format!(
            "launch: pad {} can't launch (inactive, returning, empty, no fuel or short of energy)",
            pad + 1
        ));
    }
    launch(r, g, i);
    Ok(())
}

/// Sets the good a pad carries (`None`: No cargo). A loaded pad switching
/// goods returns all its cargo to the stockpile, past its cap if need be (267: an
/// unload is a one-off transfer).
pub fn set_pad_good(r: &Rules, g: &mut GameState, pad: u32, good: Option<&str>) -> Result<(), String> {
    if let Some(good) = good.filter(|x| !r.p.shipments.base_values.contains_key(*x)) {
        return Err(format!("pad {}: {good:?} is not a tradeable good", pad + 1));
    }
    if let Some(good) = good.filter(|x| !allowed(g, x)) {
        return Err(format!("pad {}: {good:?} can't be picked during this quest", pad + 1));
    }
    let p = g.run.pads.get_mut(pad as usize).ok_or_else(|| format!("pad {}: no such pad", pad + 1))?;
    if p.good.as_deref() == good {
        return Ok(());
    }
    let old = p.good.clone();
    let back = switch_returns(g, pad as usize);
    let p = &mut g.run.pads[pad as usize];
    p.good = good.map(str::to_string);
    p.cargo = Fx::ZERO;
    // A No-cargo pad holds no cargo: nothing to return.
    if let Some(old) = old {
        g.add(&old, back);
        g.track("pads", &old, back, Fx::ZERO);
    }
    Ok(())
}

/// How much of pad `i`'s cargo a switch to another good returns to the
/// stockpile: all of it, past the stockpile's cap if need be (267).
pub fn switch_returns(g: &GameState, i: usize) -> Fx {
    let p = &g.run.pads[i];
    if p.good.is_none() {
        return Fx::ZERO;
    }
    p.cargo
}

pub fn set_pad_paused(g: &mut GameState, pad: u32, paused: bool) -> Result<(), String> {
    let p = g.run.pads.get_mut(pad as usize).ok_or_else(|| format!("pad {}: no such pad", pad + 1))?;
    p.paused = paused;
    Ok(())
}

/// Sets the loading priority: every tradeable good once.
pub fn set_loading_priority(r: &Rules, g: &mut GameState, order: &[String]) -> Result<(), String> {
    let mut sorted = order.to_vec();
    sorted.sort();
    let mut want = goods(r);
    want.sort();
    if sorted != want {
        return Err(format!("loading priority: list each tradeable good once ({})", want.join(", ")));
    }
    g.run.loading_priority = order.to_vec();
    Ok(())
}

/// Each day, returning pads' timers run down.
pub fn tick(g: &mut GameState) {
    for p in &mut g.run.pads {
        p.cooldown = p.cooldown.saturating_sub(1);
    }
}
