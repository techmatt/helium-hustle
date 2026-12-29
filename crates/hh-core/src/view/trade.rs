//! The Shipments panel: launch pads, the loading order and the markets.

use super::{DemandParts, DriverView, Factor, LineMath, MarketView, PadMathView, PadView, PayView, Shown};
use crate::content::{content, ProjectReward};
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// Each tradeable good with a market this run, its demand shown only once research reveals it.
/// `skip`: the sim players' view.
pub(super) fn markets(r: &Rules, g: &GameState, skip: bool) -> Vec<MarketView> {
    let c = content();
    let aware = research::reveals_demand(g);
    shipments::goods(r)
        .into_iter()
        .filter_map(|good| {
            let m = g.run.markets.get(&good)?;
            Some(MarketView {
                name: c.resource(&good).map_or(good.clone(), |x| x.name.clone()),
                demand: aware.then_some(m.demand),
                tier: demand::TIERS[demand::tier(r, m.demand)],
                speculators: speculators::landed(g).then_some(m.speculators),
                parts: aware.then(|| DemandParts {
                    level: m.level,
                    swing: m.swing,
                    kept: speculators::kept(r, m.speculators),
                    min: r.p.demand.min_demand,
                    max: r.p.demand.max_demand,
                }),
                pay: Shown::new(skip, "pay", || pay(r, g, &good, m, aware)),
                good,
            })
        })
        .collect()
}

/// What multiplies `good`'s launch pay past its demand, each by source (489).
fn pay_bonuses(r: &Rules, g: &GameState, good: &str) -> Vec<Factor> {
    let mut bonuses: Vec<Factor> = projects::live_rewards_of(g)
        .filter_map(|(p, x)| match x {
            ProjectReward::DemandMult { good: of, value } if of == good => {
                Some(Factor { label: p.name.clone(), value: *value, add: false })
            }
            _ => None,
        })
        .collect();
    bonuses.extend(super::stock::key_factors(r, g, &["shipment_credit_mult"]));
    bonuses.extend(super::stock::credit_factors(r, g));
    bonuses
}

/// (513) What a full launch of `cargo` of `good` pays while the run's first one sells at 100%
/// demand, and why; none once it has.
fn top_price(r: &Rules, g: &GameState, good: Option<&str>, cargo: Fx) -> Option<LineMath> {
    let good = good.filter(|_| g.run.top_price)?;
    let why = events::first_full_launch_quest().map_or("", |e| e.title.as_str());
    let mut factors = vec![Factor { label: format!("100% demand: {why}"), value: Fx::ONE, add: false }];
    factors.extend(pay_bonuses(r, g, good));
    Some(LineMath {
        base: r.p.shipments.base_values.get(good).copied().unwrap_or(Fx::ZERO) * cargo,
        factors,
        value: shipments::full_pay(r, g, good, cargo) * income::credit_factor(r, g),
    })
}

/// What one unit of `good` launched now pays and its parts (489).
fn pay(r: &Rules, g: &GameState, good: &str, m: &crate::state::Market, aware: bool) -> PayView {
    let clean = demand::without_speculators(r, m);
    let factor = income::credit_factor(r, g);
    PayView {
        base: r.p.shipments.base_values.get(good).copied().unwrap_or(Fx::ZERO),
        demand: aware.then_some(clean),
        tier: demand::TIERS[demand::tier(r, clean)],
        kept: m.demand.checked_div(clean).unwrap_or(Fx::ONE),
        bonus: projects::demand_mult(g, good) * crate::modifiers::modifier(r, g, "shipment_credit_mult") * factor,
        bonuses: pay_bonuses(r, g, good),
        unit: shipments::pay(r, g, good, Fx::ONE) * factor,
    }
}

/// A pad's capacity and what makes it up (`shipments::pad_capacity`).
fn capacity_math(r: &Rules, g: &GameState) -> LineMath {
    let factors = super::stock::key_factors(r, g, &["pad_capacity_mult"]);
    LineMath { base: r.p.shipments.pad_cargo_capacity, factors, value: shipments::pad_capacity(r, g) }
}

/// One Load's cargo and what makes it up (`shipments::load_amount`): the config's, what the
/// research adds, the multipliers.
pub(super) fn load_math(r: &Rules, g: &GameState) -> LineMath {
    let base = r.p.shipments.load_per_execution;
    let mut factors = Vec::new();
    if let (now, Some(x)) = shipments::load_base(r, g) {
        factors.push(Factor { label: x.name.clone(), value: now - base, add: true });
    }
    factors.extend(super::stock::key_factors(r, g, &["cargo_capacity_mult"]));
    LineMath { base, factors, value: shipments::load_amount(r, g) }
}

/// (513) What a Load places and a pad launch takes now, each with its math.
pub(super) fn pad_math(r: &Rules, g: &GameState) -> PadMathView {
    let s = &r.p.shipments;
    let of = |base, key: &str, value| LineMath { base, factors: super::stock::key_factors(r, g, &[key]), value };
    let days = |n: u32| crate::fx::Fx::from_int(i64::from(n));
    PadMathView {
        load: load_math(r, g),
        fuel: of(s.fuel_per_pad, "launch_fuel_mult", shipments::fuel(r, g)),
        energy: of(s.energy_per_pad, "launch_energy_mult", shipments::launch_energy(r, g)),
        returns: of(days(s.launch_cooldown), "pad_return_mult", days(shipments::return_days(r, g))),
    }
}

/// Every launch pad, in pad order.
pub(super) fn pads(r: &Rules, g: &GameState) -> Vec<PadView> {
    let credit = crate::modules::income::credit_factor(r, g);
    let capacity = shipments::pad_capacity(r, g);
    (0..g.run.pads.len())
        .map(|i| {
            let p = &g.run.pads[i];
            let full = p.good.as_deref().map_or(crate::fx::Fx::ZERO, |x| shipments::full_pay(r, g, x, capacity));
            PadView {
                good: p.good.clone(),
                paused: p.paused,
                active: shipments::pad_active(g, i),
                unpaid: i < g.active(shipments::LAUNCH_PAD) as usize && !shipments::pad_active(g, i),
                cargo: p.cargo,
                capacity,
                capacity_math: capacity_math(r, g),
                cooldown: p.cooldown,
                fuel: shipments::fuel(r, g),
                load: shipments::load_amount(r, g),
                pays: shipments::payout(r, g, i) * credit,
                pays_full: full * credit,
                top_price: top_price(r, g, p.good.as_deref(), capacity),
                can_launch: shipments::can_launch(r, g, i),
                fueled: g.amount(shipments::PROPELLANT) >= shipments::fuel(r, g),
                energy: shipments::launch_energy(r, g),
                energy_on_hand: shipments::energy_on_hand(r, g),
                powered: shipments::powered(r, g),
                ready: shipments::ready(r, g, i),
                boredom_cut: cortex::bonus(g, "pad_launch_boredom_cut"),
                switch_returns: shipments::switch_returns(g, i),
            }
        })
        .collect()
}

/// The Mass Driver (271), once a segment is owned.
pub(super) fn driver(r: &Rules, g: &GameState) -> Option<DriverView> {
    let segments = g.owned(shipments::MASS_DRIVER);
    if segments == 0 {
        return None;
    }
    let d = &g.run.driver;
    let capacity = r.p.shipments.driver_capacity;
    let energy = shipments::driver_energy(r, g);
    let pays = d.good.as_deref().map_or(crate::fx::Fx::ZERO, |good| {
        shipments::full_pay(r, g, good, capacity) * crate::modules::income::credit_factor(r, g)
    });
    let working = g.working(shipments::MASS_DRIVER);
    let mut load = load_math(r, g);
    if working != 1 {
        let label = format!("{working} segments working");
        let value = crate::fx::Fx::from_int(i64::from(working));
        load.factors.push(Factor { label, value, add: false });
    }
    load.value = shipments::driver_per_day(r, g);
    Some(DriverView {
        good: shipments::driver_good(g).map(str::to_string),
        aboard: d.good.clone().filter(|_| d.cargo > crate::fx::Fx::ZERO),
        load_math: load,
        segments,
        cargo: d.cargo,
        capacity,
        per_day: shipments::driver_per_day(r, g),
        energy,
        energy_math: LineMath {
            base: r.p.shipments.driver_energy,
            factors: super::stock::key_factors(r, g, &["driver_energy_mult"]),
            value: energy,
        },
        powered: shipments::energy_on_hand(r, g) >= energy,
        storage_short: economy::cap(r, g, economy::ENERGY).is_some_and(|cap| cap < energy),
        idle: working == 0,
        ready: shipments::driver_ready(r, g),
        pays,
        top_price: top_price(r, g, shipments::driver_good(g), capacity),
    })
}

/// The loading order's goods a pad may take now.
pub(super) fn pad_goods(g: &GameState) -> Vec<String> {
    g.run.loading_priority.iter().filter(|x| shipments::allowed(g, x)).cloned().collect()
}
