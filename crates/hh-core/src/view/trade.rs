//! The Shipments panel: launch pads, the loading order and the markets.

use std::collections::{BTreeMap, VecDeque};

use serde::Serialize;

use super::{Factor, LineMath, Shown, Text};
use crate::content::{content, ProjectReward};
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct PadView {
    /// `None`: No cargo (idle until a good is picked).
    pub good: Option<String>,
    pub paused: bool,
    pub active: bool,
    /// Switched on, but its Launch Pad's upkeep went unpaid: idle until paid.
    pub unpaid: bool,
    pub cargo: Fx,
    pub capacity: Fx,
    /// (501) `capacity`'s math: the config's, the talents'.
    pub capacity_math: LineMath,
    pub cooldown: u32,
    /// Propellant a launch burns.
    pub fuel: Fx,
    /// Cargo one Load places in all (513), so the most it adds to this pad.
    pub load: Fx,
    /// The credits it would pay launched now: its worth (`shipments::payout`) times the credit
    /// record's multiplier and `credit_income_mult` (252: the screen showed the worth, short of
    /// what is paid);
    /// what a best launch counts (297, `run.stats.best_launch`).
    pub pays: Fx,
    /// (644) The label of the demand `pays` is at, its color; none while it is nothing.
    pub tier: Option<&'static str>,
    /// (503) The credits it would pay full now; 0 with No cargo.
    pub pays_full: Fx,
    /// As `tier`, of `pays_full`.
    pub tier_full: Option<&'static str>,
    /// (513) `pays_full`'s math while the run's first full launch is to come and sells at Big
    /// Launch's demand; none otherwise, or with No cargo.
    pub top_price: Option<LineMath>,
    pub can_launch: bool,
    /// The shared Propellant pool holds a launch's `fuel`.
    pub fueled: bool,
    /// (405) Energy one launch draws (`shipments::launch_energy`).
    pub energy: Fx,
    /// (503) The energy a launch could draw now (`shipments::energy_on_hand`).
    pub energy_on_hand: Fx,
    /// (405) The energy on hand covers a launch's `energy` (`shipments::powered`).
    pub powered: bool,
    /// Full and able to launch now.
    pub ready: bool,
    /// (663) It loads nothing: its good is at the player's reserve (`shipments::pad_at_reserve`).
    pub at_reserve: bool,
    /// (497) Boredom a full launch removes (the talents' `pad_launch_boredom_cut`; 0: none).
    pub boredom_cut: Fx,
    /// Cargo a switch to another good would return to the stockpile (the
    /// rest is lost over its cap).
    pub switch_returns: Fx,
}

/// (513) What one Load places in all, and what a pad launch burns, draws and waits (its days
/// returning), each with its math.
#[derive(Debug, Clone, Serialize)]
pub struct PadMathView {
    pub load: LineMath,
    pub fuel: LineMath,
    pub energy: LineMath,
    pub returns: LineMath,
}

/// The Mass Driver (271), while at least one segment is owned.
#[derive(Debug, Clone, Serialize)]
pub struct DriverView {
    /// `None`: No cargo (it neither loads nor launches).
    pub good: Option<String>,
    /// (513) The good of the cargo aboard, on No cargo too; none with nothing aboard.
    pub aboard: Option<String>,
    pub segments: u32,
    pub cargo: Fx,
    /// What it launches at once, when full.
    pub capacity: Fx,
    /// Cargo it loads a day, its working segments together.
    pub per_day: Fx,
    /// (513) `per_day`'s math: one Load, each working segment.
    pub load_math: LineMath,
    /// Energy one launch draws.
    pub energy: Fx,
    /// (550) `energy`'s math: Rapid Cycling halves it.
    pub energy_math: LineMath,
    /// The energy on hand covers a launch's pulse now.
    pub powered: bool,
    /// (516) The energy cap is under a launch's pulse: it can't launch until there is storage.
    pub storage_short: bool,
    /// (516) No segment works (all switched off): it neither loads nor launches.
    pub idle: bool,
    /// (398) Its cargo is full: it launches at the day's end once `powered`
    /// (`shipments::driver_ready`).
    pub ready: bool,
    /// (663) As a pad's `at_reserve` (`shipments::driver_at_reserve`).
    pub at_reserve: bool,
    /// The credits a full launch would pay now (the credit multipliers included).
    pub pays: Fx,
    /// (644) As a pad's `tier`.
    pub tier: Option<&'static str>,
    /// (513) As a pad's `top_price`, of `pays`.
    pub top_price: Option<LineMath>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketView {
    pub good: String,
    pub name: String,
    /// Exact demand, once Market Awareness is researched.
    pub demand: Option<Fx>,
    /// LOW, MEDIUM, HIGH or VERY HIGH: what a launch sells at, so the color of one unit's pay (644).
    pub tier: &'static str,
    /// The speculators on it, once a wave has landed this run.
    pub speculators: Option<Fx>,
    /// The parts that make `demand`, shown with it.
    pub parts: Option<DemandParts>,
    /// (644) `demand` over the last days, shown with it.
    pub chart: Shown<Option<DemandChart>>,
    /// (489) What one unit launched now pays, and what makes it.
    pub pay: Shown<PayView>,
}

/// (489) What one unit of a good launched now pays, as the Launch Pads table multiplies it out:
/// `base × demand × kept × bonus = unit` (`shipments::pay` × `income::credit_factor`).
#[derive(Debug, Clone, Serialize)]
pub struct PayView {
    pub base: Fx,
    /// The good's demand without its speculators, once Market Awareness is researched.
    pub demand: Option<Fx>,
    /// That demand's tier, shown until then.
    pub tier: Text,
    /// The share of that demand the speculators leave (1 with none).
    pub kept: Fx,
    /// Every bonus together, and each by source.
    pub bonus: Fx,
    pub bonuses: Vec<Factor>,
    /// The credits paid.
    pub unit: Fx,
}

/// (483) What makes a market's demand: level × swing × the share its speculators leave.
#[derive(Debug, Clone, Serialize)]
pub struct DemandParts {
    pub level: Fx,
    pub swing: Fx,
    /// 1 with no speculators.
    pub kept: Fx,
    /// Demand never leaves these.
    pub min: Fx,
    pub max: Fx,
}

/// (644) A good's demand day by day, as its small chart draws it. What has happened only.
#[derive(Debug, Clone, Serialize)]
pub struct DemandChart {
    /// The days it has room for, today included.
    pub days: usize,
    /// Each day's demand, today last; fewer than `days` early in a run.
    pub values: Vec<Fx>,
    /// (650) Each day's demand level, today last: what launches lower and Promote raises, without the
    /// market's swing or the speculators. As long as `values`, but for a run begun before it was kept.
    pub levels: Vec<Fx>,
    pub high: DemandMark,
    pub low: DemandMark,
    /// (650) The demand each label starts at, lowest first, and the demand ceiling: every good's the same.
    pub bands: Vec<DemandBand>,
    pub max: Fx,
}

/// (650) A demand label ([`demand::TIERS`]) and the least demand it names.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DemandBand {
    pub tier: Text,
    pub from: Fx,
}

/// A day of a [`DemandChart`]: the latest, of several alike.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DemandMark {
    pub demand: Fx,
    pub days_ago: usize,
}

fn chart(r: &Rules, g: &GameState, good: &str, m: &crate::state::Market) -> DemandChart {
    let days = |history: &BTreeMap<String, VecDeque<Fx>>, today: Fx| -> Vec<Fx> {
        history.get(good).into_iter().flatten().copied().chain(std::iter::once(today)).collect()
    };
    let today = m.demand;
    let values = days(&g.run.demand_history, today);
    let mark = |better: fn(Fx, Fx) -> bool| {
        let back = values.iter().rev().enumerate();
        let (days_ago, demand) = back.fold((0, today), |best, (i, &x)| if better(x, best.1) { (i, x) } else { best });
        DemandMark { demand, days_ago }
    };
    let (high, low) = (mark(|x, best| x > best), mark(|x, best| x < best));
    let p = &r.p.demand;
    let starts = std::iter::once(Fx::ZERO).chain(p.tier_bounds.iter().copied());
    let bands = demand::TIERS.iter().zip(starts).map(|(&tier, from)| DemandBand { tier, from }).collect();
    let levels = days(&g.run.level_history, m.level);
    DemandChart { days: p.history_days, values, levels, high, low, bands, max: p.max_demand }
}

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
                chart: Shown::new(skip, "chart", || aware.then(|| chart(r, g, &good, m))),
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

/// (513) What a full launch of `cargo` of `good` pays while the run's first one sells at Big
/// Launch's demand, and why; none once it has.
fn top_price(r: &Rules, g: &GameState, good: Option<&str>, cargo: Fx) -> Option<LineMath> {
    let good = good.filter(|_| g.run.top_price)?;
    let (why, demand) = events::first_full_launch()?;
    let percent = crate::program_text::number(demand.mul_int(100));
    let mut factors = vec![Factor { label: format!("{percent}% demand: {}", why.title), value: demand, add: false }];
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

/// (644) The label of the demand `pays` credits for `good` are at; none for nothing.
fn pay_tier(r: &Rules, g: &GameState, good: Option<&str>, pays: Fx, whole: bool) -> Option<&'static str> {
    good.filter(|_| pays > Fx::ZERO).map(|good| shipments::sale_tier(r, g, good, whole))
}

/// A pad's capacity and what makes it up (`shipments::pad_capacity`).
fn capacity_math(r: &Rules, g: &GameState) -> LineMath {
    let factors = super::stock::key_factors(r, g, &["pad_capacity_mult"]);
    LineMath { base: r.p.shipments.pad_cargo_capacity, factors, value: shipments::pad_capacity(r, g) }
}

/// One Load's cargo and what makes it up (`shipments::load_amount`): the config's, what the
/// research adds, the multipliers, and (651) the fraction rounded off.
pub(super) fn load_math(r: &Rules, g: &GameState) -> LineMath {
    let base = r.p.shipments.load_per_execution;
    let mut factors = Vec::new();
    if let (now, Some(x)) = shipments::load_base(r, g) {
        factors.push(Factor { label: x.name.clone(), value: now - base, add: true });
    }
    factors.extend(super::stock::key_factors(r, g, &["cargo_capacity_mult"]));
    let value = shipments::load_amount(r, g);
    let cut = value - shipments::load_exact(r, g);
    if cut < Fx::ZERO {
        factors.push(Factor { label: "rounded down to whole units".to_string(), value: cut, add: true });
    }
    LineMath { base, factors, value }
}

/// (513) What a Load places and a pad launch takes now, each with its math.
pub(super) fn pad_math(r: &Rules, g: &GameState) -> PadMathView {
    let s = &r.p.shipments;
    let of = |base, key: &str, value| LineMath { base, factors: super::stock::key_factors(r, g, &[key]), value };
    let days = |n: u32| Fx::from_int(i64::from(n));
    PadMathView {
        load: load_math(r, g),
        fuel: of(s.fuel_per_pad, "launch_fuel_mult", shipments::fuel(r, g)),
        energy: of(s.energy_per_pad, "launch_energy_mult", shipments::launch_energy(r, g)),
        returns: of(days(s.launch_cooldown), "pad_return_mult", days(shipments::return_days(r, g))),
    }
}

/// Every launch pad, in pad order.
pub(super) fn pads(r: &Rules, g: &GameState) -> Vec<PadView> {
    let credit = income::credit_factor(r, g);
    let capacity = shipments::pad_capacity(r, g);
    (0..g.run.pads.len())
        .map(|i| {
            let p = &g.run.pads[i];
            let full = p.good.as_deref().map_or(Fx::ZERO, |x| shipments::full_pay(r, g, x, capacity));
            let pays = shipments::payout(r, g, i);
            PadView {
                good: p.good.clone(),
                paused: p.paused,
                active: shipments::pad_active(g, i),
                unpaid: shipments::pad_unpaid(g, i),
                cargo: p.cargo,
                capacity,
                capacity_math: capacity_math(r, g),
                cooldown: p.cooldown,
                fuel: shipments::fuel(r, g),
                load: shipments::load_amount(r, g),
                pays: pays * credit,
                tier: pay_tier(r, g, p.good.as_deref(), pays, p.cargo >= capacity),
                pays_full: full * credit,
                tier_full: pay_tier(r, g, p.good.as_deref(), full, true),
                top_price: top_price(r, g, p.good.as_deref(), capacity),
                can_launch: shipments::can_launch(r, g, i),
                fueled: g.amount(shipments::PROPELLANT) >= shipments::fuel(r, g),
                energy: shipments::launch_energy(r, g),
                energy_on_hand: shipments::energy_on_hand(r, g),
                powered: shipments::powered(r, g),
                ready: shipments::ready(r, g, i),
                at_reserve: shipments::pad_at_reserve(r, g, i),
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
    let pays = d
        .good
        .as_deref()
        .map_or(Fx::ZERO, |good| shipments::full_pay(r, g, good, capacity) * income::credit_factor(r, g));
    let working = g.working(shipments::MASS_DRIVER);
    let mut load = load_math(r, g);
    if working != 1 {
        let label = format!("{working} segments working");
        let value = Fx::from_int(i64::from(working));
        load.factors.push(Factor { label, value, add: false });
    }
    load.value = shipments::driver_per_day(r, g);
    Some(DriverView {
        good: shipments::driver_good(g).map(str::to_string),
        aboard: d.good.clone().filter(|_| d.cargo > Fx::ZERO),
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
        at_reserve: shipments::driver_at_reserve(r, g),
        pays,
        tier: pay_tier(r, g, shipments::driver_good(g), pays, true),
        top_price: top_price(r, g, shipments::driver_good(g), capacity),
    })
}

/// The loading order's goods a pad may take now.
pub(super) fn pad_goods(g: &GameState) -> Vec<String> {
    g.run.loading_priority.iter().filter(|x| shipments::allowed(g, x)).cloned().collect()
}
