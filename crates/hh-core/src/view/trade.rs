//! The Shipments panel: launch pads, the loading order and the markets.

use super::{DemandParts, DriverView, MarketView, PadView};
use crate::content::content;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// Each tradeable good with a market this run, its demand shown only once research reveals it.
pub(super) fn markets(r: &Rules, g: &GameState) -> Vec<MarketView> {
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
                good,
            })
        })
        .collect()
}

/// Every launch pad, in pad order.
pub(super) fn pads(r: &Rules, g: &GameState) -> Vec<PadView> {
    (0..g.run.pads.len())
        .map(|i| {
            let p = &g.run.pads[i];
            PadView {
                good: p.good.clone(),
                paused: p.paused,
                active: shipments::pad_active(g, i),
                unpaid: i < g.active(shipments::LAUNCH_PAD) as usize && !shipments::pad_active(g, i),
                cargo: p.cargo,
                capacity: crate::modules::shipments::pad_capacity(r, g),
                cooldown: p.cooldown,
                fuel: shipments::fuel(r, g),
                load: shipments::load_amount(r, g),
                pays: shipments::payout(r, g, i) * crate::modules::income::credit_factor(r, g),
                can_launch: shipments::can_launch(r, g, i),
                fueled: g.amount(shipments::PROPELLANT) >= shipments::fuel(r, g),
                energy: shipments::launch_energy(r),
                powered: shipments::powered(r, g),
                ready: shipments::ready(r, g, i),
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
        shipments::pay(r, g, good, capacity) * crate::modules::income::credit_factor(r, g)
    });
    Some(DriverView {
        good: d.good.clone(),
        segments,
        cargo: d.cargo,
        capacity,
        per_day: shipments::driver_per_day(r, g),
        energy,
        powered: shipments::energy_on_hand(r, g) >= energy,
        ready: shipments::driver_ready(r, g),
        pays,
    })
}

/// The loading order's goods a pad may take now.
pub(super) fn pad_goods(g: &GameState) -> Vec<String> {
    g.run.loading_priority.iter().filter(|x| shipments::allowed(g, x)).cloned().collect()
}
