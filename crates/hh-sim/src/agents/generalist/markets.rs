//! What the goods sell for (each market's price, demand and a launch's numbers) and what the owned
//! buildings make and eat (docs/generalist-growth.md).

use super::*;
use hh_core::content::Amounts;

/// Days a pad waits past its return for each launch, at least: the looks' lag (strategy).
const PAD_LAG: i64 = 7;
/// Equally likely market swings, percent: 20,000 days of the shipped noise in five parts (576; strategy).
const SWINGS: [i64; 5] = [78, 92, 100, 108, 122];

/// How a market pays, off the rules: each pad good's credits a unit at full demand, and what
/// moves its demand level.
#[derive(Debug, Clone, Default)]
pub(super) struct Markets {
    /// Credits a unit at a demand level of 1, less the cut the speculators on it take now.
    pub price: BTreeMap<String, Fx>,
    pub rest: Fx,
    pub drift: Fx,
    /// The share of its level a launch takes off.
    pub dip: Fx,
    /// The share of its gap to `promote_to` one Promote closes.
    pub promote: Fx,
    /// The level a Promote pulls toward, and the most demand pays.
    pub promote_to: Fx,
    pub most: Fx,
    /// What the speculators leave of each good's demand now.
    pub kept: BTreeMap<String, Fx>,
    /// A pad's cargo, and the propellant and energy a launch burns.
    pub cargo: Fx,
    pub fuel: Fx,
    pub energy: Fx,
    /// Days a pad is away or being filled for each launch, at least: its return and [`PAD_LAG`].
    pub pad_days: Fx,
    /// Cargo one Load places in all, a Mass Driver segment's a day too (513).
    pub load: Fx,
    /// The energy a Load costs, its command row's.
    pub load_energy: Fx,
    /// What multiplies a Load's size (Heavy Lift's; a research's new size is before it).
    pub load_mult: Fx,
    /// The share of the day's energy ATLAS's Grid disruption takes now.
    pub drained: Fx,
    /// What a copy of each building makes and eats a day now, by its id (519).
    pub rates: BTreeMap<&'static str, (Amounts, Amounts)>,
}

/// What a copy of each building makes and eats a day under this run's research, talents and ranks:
/// its card's numbers.
fn rates(r: &Rules, g: &hh_core::GameState) -> BTreeMap<&'static str, (Amounts, Amounts)> {
    use hh_core::modules::economy;
    let changes = economy::base_changes(g);
    let row = |b: &'static hh_core::content::Building| {
        let made = changes
            .made(b)
            .map(|(res, x)| {
                (res.to_string(), economy::as_produced(r, g, res, economy::base_output(&changes, b, res, x)))
            })
            .collect();
        let eaten = b
            .upkeep
            .iter()
            .map(|(res, x)| {
                let x = economy::base_upkeep(&changes, b, res, *x)
                    * economy::upkeep_factor(r, g, res)
                    * economy::upkeep_overclock(r, g, b, res);
                (res.clone(), x)
            })
            .collect();
        (b.id.as_str(), (made, eaten))
    };
    content().buildings.iter().map(row).collect()
}

/// The energy one run of command `id` costs, by its row.
pub(super) fn energy_cost(id: &str) -> Fx {
    content().command(id).and_then(|c| c.costs.get("energy")).copied().unwrap_or(Fx::ZERO)
}

impl Markets {
    pub(super) fn read(r: &Rules, g: &hh_core::GameState) -> Markets {
        use hh_core::modules::{demand, shipments, speculators};
        let fx = |m: &str, k: &str| r.config.module(m).map_or(Fx::ZERO, |x| x.fx(k));
        let price = g
            .run
            .markets
            .iter()
            .filter_map(|(good, m)| {
                let full = shipments::pay(r, g, good, Fx::ONE).checked_div(m.demand)?;
                Some((good.clone(), full * speculators::kept(r, m.speculators)))
            })
            .collect();
        Markets {
            price,
            rest: fx("demand", "rest_level"),
            drift: fx("demand", "level_drift"),
            dip: Fx::ONE - fx("demand", "launch_level_mult"),
            promote: demand::promote_share(r, g),
            promote_to: fx("demand", "promote_level_max"),
            most: fx("demand", "max_demand"),
            kept: g.run.markets.iter().map(|(good, m)| (good.clone(), speculators::kept(r, m.speculators))).collect(),
            cargo: shipments::pad_capacity(r, g).max(Fx::ONE),
            fuel: shipments::fuel(r, g),
            energy: shipments::launch_energy(r, g),
            pad_days: Fx::from_int(i64::from(shipments::return_days(r, g)) + PAD_LAG),
            load: shipments::load_amount(r, g),
            load_energy: energy_cost(roles::load()),
            load_mult: hh_core::modifiers::modifier(r, g, "cargo_capacity_mult"),
            drained: hh_core::modules::atlas::effect(g, hh_core::modules::atlas::GRID_DISRUPTION).min(Fx::ONE),
            rates: rates(r, g),
        }
    }

    /// The credits a day `units` of `good` a day sell for: at the level where the drift and
    /// `promotes` a day make up what the launches take off.
    pub(super) fn sale(&self, good: &str, units: Fx, promotes: Fx) -> Fx {
        let price = self.price.get(good).copied().unwrap_or(Fx::ZERO);
        units * price * self.level(units, promotes)
    }

    /// The level `units` a day and `promotes` a day hold a good at.
    fn level(&self, units: Fx, promotes: Fx) -> Fx {
        let push = self.promote * promotes;
        (self.drift * self.rest + push * self.promote_to)
            / (self.drift + push + self.dip * units / self.cargo).max(Fx::EPSILON)
    }

    /// [`Self::sale`] with what the demand cap takes off the market's high swings
    /// (`promote_costs`, 576; strategy): the mean over [`SWINGS`].
    pub(super) fn sale_capped(&self, good: &str, units: Fx, promotes: Fx) -> Fx {
        let price = self.price.get(good).copied().unwrap_or(Fx::ZERO);
        let kept = self.kept.get(good).copied().unwrap_or(Fx::ONE).max(Fx::EPSILON);
        let level = self.level(units, promotes);
        let paid = SWINGS.iter().fold(Fx::ZERO, |a, &s| a + (level * Fx::ONE.mul_ratio(s, 100)).min(self.most / kept));
        units * price * paid / Fx::from_int(SWINGS.len() as i64)
    }
}

impl Generalist {
    /// What a copy of `b` makes a day, as its card shows it (519).
    pub(super) fn made<'a>(&'a self, b: &BuildingView) -> &'a Amounts {
        self.markets.rates.get(b.id).map_or(b.produces, |x| &x.0)
    }

    /// What a copy of `b` eats a day, as its card shows it (519).
    pub(super) fn eaten<'a>(&'a self, b: &BuildingView) -> &'a Amounts {
        self.markets.rates.get(b.id).map_or(b.upkeep, |x| &x.1)
    }

    /// What owned buildings make of each resource a day less what they eat of it.
    pub(super) fn balance(&self, v: &View) -> BTreeMap<&str, Fx> {
        let mut f: BTreeMap<&str, Fx> = BTreeMap::new();
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            let n = i64::from(b.owned);
            for (r, x) in self.made(b) {
                *f.entry(r.as_str()).or_default() += x.mul_int(n);
            }
            for (r, x) in self.eaten(b) {
                *f.entry(r.as_str()).or_default() -= x.mul_int(n);
            }
        }
        f
    }
}
