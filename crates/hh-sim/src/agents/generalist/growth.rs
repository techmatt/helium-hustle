//! Act 2's growth (484): the next building is the one whose sales pay back soonest, priced with
//! what it needs beside it (the makers of its inputs, energy, land, a share of a pad), and each
//! empty pad takes the good that pays most for the days it takes to fill.

use super::*;

/// Days a pad waits past its return for each launch, at least: the looks' lag (strategy).
const PAD_LAG: i64 = 7;
/// (501) A loading pad this many days or more from full, at what the run makes of its good,
/// picks its good again (`resteer`).
pub(super) const SLOW_FILL: i64 = 100;
/// Program steps' energy counted as needed while growing: the steps past these run on what the
/// buildings leave (strategy).
pub(super) const FED_STEPS: u32 = 2;

/// Days of its use an input's stock covers before its makers rest (strategy).
const STOCKED_DAYS: i64 = 20;
/// Credits a point of Earth Tech is worth against a maker's goods when energy is short, and a
/// unit of an input the makers eat (strategy).
const TECH_VALUE: i64 = 3;
const INPUT_VALUE: i64 = 4;
/// Credits a day a unit of energy costs a new purchase when it comes from what earns least now,
/// not from a new power maker (strategy).
const DISPLACED: i64 = 3;
/// Days goods piled up past a pad's cargo should clear in (strategy).
const CLEAR_DAYS: i64 = 200;
/// Credits past the next purchase's at which a run counts as rich, a program step's worth then
/// (it buys what the projects take), and the days a purchase may take to pay back (strategy).
const RICH: i64 = 2500;
const RICH_STEP: i64 = 15;
const RICH_PAYBACK: i64 = 400;
/// Days a pad's good is kept for the next building (strategy).
const KEEP_DAYS: i64 = 30;
/// Labs a growing run builds for its research (strategy).
pub(super) const LABS: u32 = 3;
/// Credits a unit of energy is worth while goods wait on it to be sold, and days ahead a pad's
/// return is planned for (strategy).
const WAITING_VALUE: i64 = 30;
const RETURN_DAYS: u32 = 8;
/// Credits a unit of energy is worth to a maker that starves for it (strategy).
const STARVED_VALUE: i64 = 4;
/// Of its processors, one in this many buys propellant for the Fuel Cells while credits pile up
/// (strategy).
const BUYERS: i64 = 3;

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
    /// The share of its gap to 1 one Promote closes.
    pub promote: Fx,
    /// A pad's cargo, and the propellant and energy a launch burns.
    pub cargo: Fx,
    pub fuel: Fx,
    pub energy: Fx,
    /// Days a pad is away or being filled for each launch, at least: its return and [`PAD_LAG`].
    pub pad_days: Fx,
    /// What multiplies a Load's size (Heavy Lift's; a research's new size is before it).
    pub load_mult: Fx,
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
            cargo: shipments::pad_capacity(r, g).max(Fx::ONE),
            fuel: shipments::fuel(r, g),
            energy: shipments::launch_energy(r),
            pad_days: Fx::from_int(r.config.module("shipments").map_or(0, |x| x.int("launch_cooldown")) + PAD_LAG),
            load_mult: hh_core::modifiers::modifier(r, g, "cargo_capacity_mult"),
        }
    }

    /// The credits a day `units` of `good` a day sell for: at the level where the drift and
    /// `promotes` a day make up what the launches take off.
    pub(super) fn sale(&self, good: &str, units: Fx, promotes: Fx) -> Fx {
        let price = self.price.get(good).copied().unwrap_or(Fx::ZERO);
        let push = self.promote * promotes;
        let level =
            (self.drift * self.rest + push) / (self.drift + push + self.dip * units / self.cargo).max(Fx::EPSILON);
        units * price * level
    }
}

/// What owned buildings make of each resource a day less what they eat of it (content rates).
pub(super) fn balance(v: &View) -> BTreeMap<&str, Fx> {
    let mut f: BTreeMap<&str, Fx> = BTreeMap::new();
    for b in v.buildings.iter().filter(|b| b.owned > 0) {
        let n = i64::from(b.owned);
        for (r, x) in b.produces {
            *f.entry(r.as_str()).or_default() += x.mul_int(n);
        }
        for (r, x) in b.upkeep {
            *f.entry(r.as_str()).or_default() -= x.mul_int(n);
        }
    }
    f
}

/// One choice of growth: what to buy first toward it, and the days it pays back in.
pub(super) struct Growth {
    pub id: String,
    pub days: Fx,
    /// It waits on a power maker first.
    pub power: bool,
}

impl Generalist {
    /// Whether the growth rule plays now: Act 2 with `grow` on.
    pub(super) fn grows(&self, v: &View) -> bool {
        self.grow > 0 && Self::act2(v)
    }

    /// The goods this player sells: with `steer=0` the loading order's first only.
    pub(super) fn goods<'v>(&self, v: &'v View) -> &'v [String] {
        &v.pad_goods[..if self.steer { v.pad_goods.len() } else { v.pad_goods.len().min(1) }]
    }

    /// Before the run's first launch (with the growth rule): nothing but the export line is
    /// paid for.
    pub(super) fn opening(&self, v: &View) -> bool {
        self.grows(v) && v.run_stats.shipments == 0
    }

    /// Credits the launches' propellant still costs: every active pad's, less what is on hand.
    pub(super) fn fuel_due(&self, v: &View) -> Fx {
        if !self.grows(v) || (v.run_stats.shipments == 0 && !v.pads.iter().any(|x| x.cargo.mul_int(2) >= x.capacity)) {
            return Fx::ZERO;
        }
        let fuel = crate::agents::planner::model::FUEL;
        (self.fuel_stock(v) - amount(v, fuel)).max(Fx::ZERO) * unit_price(fuel)
    }

    /// A pad stands full and home (with the growth rule): the launch's energy comes first.
    pub(super) fn launch_due(&self, v: &View) -> bool {
        // (Each unit of propellant still to buy is a step eating 1 energy.)
        let buys = (self.markets.fuel - amount(v, crate::agents::planner::model::FUEL)).max(Fx::ZERO);
        self.grows(v)
            && v.pads.iter().any(|x| x.active && x.cooldown == 0 && x.cargo >= x.capacity)
            && amount(v, "energy") < self.markets.energy + buys
    }

    /// The pad goods `target` costs more of than is on hand, made within [`KEEP_DAYS`]. (Not one
    /// a pad has begun to load: half full of titanium the next building also wanted, a run's
    /// one pad launched nothing for 300 days.)
    pub(super) fn kept_goods<'v>(&self, v: &'v View, target: Option<&str>) -> Vec<&'v str> {
        let Some(b) = target.and_then(|t| v.building(t)) else { return Vec::new() };
        let bal = balance(v);
        self.goods(v)
            .iter()
            .map(String::as_str)
            .filter(|g| {
                let begun = v.pads.iter().any(|x| x.active && x.cargo > Fx::ZERO && x.good.as_deref() == Some(*g));
                if begun {
                    return false;
                }
                let short = b.cost.get(*g).copied().unwrap_or(Fx::ZERO) - amount(v, g);
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO).max(Fx::ZERO);
                short > Fx::ZERO && (!roles::buy(g).is_empty() || short <= made.mul_int(KEEP_DAYS))
            })
            .collect()
    }

    /// Propellant to keep on hand: a launch's for each active pad, and what the Fuel Cells
    /// burn to the next look and a few days past it.
    pub(super) fn fuel_stock(&self, v: &View) -> Fx {
        let fuel = crate::agents::planner::model::FUEL;
        let pads = v.pads.iter().filter(|x| x.active).count() as i64;
        let burnt = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0 && b.produces.contains_key("energy"))
            .filter_map(|b| b.upkeep.get(fuel).map(|x| x.mul_int(i64::from(b.owned))))
            .fold(Fx::ZERO, |a, x| a + x);
        self.markets.fuel.mul_int(pads) + burnt.mul_int(self.gap.max(1) as i64 + 5)
    }

    /// Credits on hand past `target`'s, the launches' propellant and the research saved for.
    pub(super) fn idle_credits(&self, v: &View, target: Option<&str>) -> Fx {
        amount(v, "credits") - held_credits(v, target) - self.fuel_due(v) - self.research_credits(v)
    }

    /// Credits pile up (with the growth rule): slower purchases and every project are paid for.
    pub(super) fn rich(&self, v: &View) -> bool {
        self.grows(v) && self.idle_credits(v, self.target.as_deref()) > Fx::from_int(RICH)
    }

    /// The days a purchase past the growing may take to pay back.
    pub(super) fn slow_payback(&self, v: &View) -> i64 {
        if self.rich(v) {
            RICH_PAYBACK.max(self.run_payback(v))
        } else {
            (self.payback as i64).max(self.run_payback(v))
        }
    }

    /// The days a purchase may take to pay back so that it earns its price `returns` times over the
    /// days the run has left (498); 0 with the knob off.
    fn run_payback(&self, v: &View) -> i64 {
        if self.returns > 0 && self.by_return(v) {
            days_left(v).floor_int() / self.returns
        } else {
            0
        }
    }

    /// A pad home or soon home with its whole cargo on hand.
    fn goods_wait(&self, v: &View) -> bool {
        v.pads.iter().any(|x| {
            x.active
                && x.cooldown <= RETURN_DAYS
                && x.good.as_deref().is_some_and(|g| x.cargo + amount(v, g) >= x.capacity)
        })
    }

    /// The first science maker, once the run has launched or can pay for it many times over:
    /// owning one is what shows most research, the growth table's too.
    pub(super) fn first_lab(&self, v: &View) -> Option<&'static str> {
        let b = v.building(roles::maker("science"))?;
        let ready = self.grows(v) && (!self.opening(v) || self.rich(v));
        (ready && b.owned == 0 && b.unlocked && !b.at_limit && reachable(v, b)).then_some(b.id)
    }

    /// The building that opens the command buying energy, while goods wait on energy and it
    /// isn't owned.
    pub(super) fn power_line(&self, v: &View) -> Option<&'static str> {
        let (cmd, id) = roles::power()?;
        let b = v.building(id)?;
        let wants = self.grows(v) && self.rich(v) && !command_unlocked(v, cmd) && self.goods_wait(v);
        (wants && b.unlocked && !b.at_limit && reachable(v, b)).then_some(id)
    }

    /// Too poor to launch (with the growth rule): before the first launch, or the propellant
    /// is not paid for. Every step earns then, whatever it bores.
    pub(super) fn broke(&self, v: &View) -> bool {
        self.opening(v) || self.fuel_due(v) > amount(v, "credits")
    }

    /// The growth table's next research, once the run has launched ([`cases::grow_research`]).
    pub(super) fn grow_focus(&self, v: &View) -> Option<&'static str> {
        if !self.grows(v) || self.opening(v) {
            return None;
        }
        cases::grow_research().find(|id| v.research.iter().any(|r| r.id == *id && researchable(r)))
    }

    /// Promotes a day each good shipped gets (the market tab's one seat, shared).
    fn promotes(&self, v: &View) -> Fx {
        let shipped = Self::shipped(v);
        let open = self.promote && shipped.first().is_some_and(|g| command_unlocked(v, roles::promote(g)));
        if open {
            Fx::ONE / Fx::from_int(shipped.len() as i64)
        } else {
            Fx::ZERO
        }
    }

    /// The purchase whose sales pay back soonest.
    pub(super) fn growth(&self, v: &View) -> Option<Growth> {
        // (The first of equals.)
        let mut best: Option<Growth> = None;
        for x in self.growths(v) {
            if best.as_ref().is_none_or(|b| x.days < b.days) {
                best = Some(x);
            }
        }
        best
    }

    /// Every purchase with the days its sales take to pay it back, a power maker in its place where
    /// it needs one first.
    fn growths(&self, v: &View) -> Vec<Growth> {
        let bal = balance(v);
        let have = |r: &str| bal.get(r).copied().unwrap_or(Fx::ZERO);
        let m = &self.markets;
        let promotes = self.promotes(v);
        let fuel = crate::agents::planner::model::FUEL;
        let sells = |g: &str| self.goods(v).iter().any(|x| x == g);
        let sold: Fx =
            self.goods(v).iter().filter(|g| g.as_str() != fuel).fold(Fx::ZERO, |a, g| a + have(g).max(Fx::ZERO));
        // Energy a unit sold takes: its loading and its share of a launch's.
        let load = v.pads.iter().map(|p| p.load).max().filter(|l| *l > Fx::ZERO).unwrap_or(Fx::from_int(5));
        let unit_energy = Fx::from_int(2) / load + m.energy / m.cargo;
        let steps = step_energy(v).mul_int(i64::from(v.processors.min(FED_STEPS)));
        let spare = have("energy") - sold * unit_energy - steps;
        let power = v
            .buildings
            .iter()
            .filter(|b| {
                b.unlocked
                    && !b.at_limit
                    && !cases::never(b.id)
                    && reachable(v, b)
                    && b.produces.get("energy").is_some_and(|e| *e > Fx::ZERO)
                    && b.upkeep.keys().all(|r| r == "energy" || owns_maker(v, r) || buyable(v, r))
            })
            .min_by_key(|b| per_unit(v, b, "energy"));
        // What a unit of its energy costs to run, its input bought.
        let burn = power.map_or(Fx::ZERO, |p| {
            let eaten = p.upkeep.iter().filter(|(r, _)| r.as_str() != "energy");
            eaten.fold(Fx::ZERO, |a, (r, x)| a + *x * unit_price(r))
                / p.produces.get("energy").copied().unwrap_or(Fx::ONE)
        });
        let pad = v.building(roles::pad());
        let pads = i64::from(pad.map_or(0, |b| b.owned));
        // (What is piled up past a pad's cargo counts too, over the days it should clear in.)
        let piled = self
            .goods(v)
            .iter()
            .fold(Fx::ZERO, |a, g| a + (amount(v, g) - m.cargo).max(Fx::ZERO) / Fx::from_int(CLEAR_DAYS));
        let room = (m.cargo.mul_int(pads) / m.pad_days) - sold - piled;
        let fuel_short = sold / m.cargo * m.fuel - have(fuel);
        let land_unit = v.land_price / v.land_per_purchase.max(Fx::ONE);
        // What `e` more energy a day costs past what is spare.
        let energy_cost = |e: Fx| {
            let short = (e - spare.max(Fx::ZERO)).max(Fx::ZERO);
            match power {
                Some(p) => {
                    let made = p.produces.get("energy").copied().unwrap_or(Fx::ONE);
                    (Self::worth(v, p) + land_unit.mul_int(i64::from(p.land))) * short / made
                }
                None => Fx::MAX,
            }
        };
        let full = self.pads > 0 && pads >= self.pads;
        let mut all: Vec<Growth> = Vec::new();
        // (Its energy past what is spare from a new power maker, or from what earns least now,
        // whichever pays back sooner.)
        let mut offer = |id: &str, capital: Fx, energy: Fx, gain: Fx| {
            let days = |c: Fx, g: Fx| if g > Fx::ZERO { c.checked_div(g).unwrap_or(Fx::MAX) } else { Fx::MAX };
            let short = (energy - spare.max(Fx::ZERO)).max(Fx::ZERO);
            let built = days(capital.saturating_add(energy_cost(energy)), gain - short * burn);
            let taken = days(capital, gain - short.mul_int(DISPLACED));
            let d = built.min(taken);
            if d < Fx::MAX {
                all.push(Growth { id: id.to_string(), days: d, power: short > Fx::ZERO && built <= taken });
            }
        };
        for b in v.buildings.iter().filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && reachable(v, b)) {
            let mut gain = Fx::ZERO;
            let mut carried = Fx::ZERO;
            for (r, x) in b.produces {
                if r == fuel {
                    // Launches' fuel saves its buys; past that it counts for nothing here.
                    let saved = x.min(&fuel_short.max(Fx::ZERO)).to_owned();
                    gain += saved * unit_price(r);
                } else if sells(r) {
                    let now = have(r).max(Fx::ZERO);
                    gain += m.sale(r, now + *x, promotes) - m.sale(r, now, promotes);
                    gain -= *x / m.cargo * m.fuel * unit_price(fuel);
                    carried += *x;
                }
            }
            // (`pads`: no maker of more than the pads it stops at carry.)
            if full && carried > room.max(Fx::ZERO) {
                continue;
            }
            let mut energy = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO) + carried * unit_energy;
            let mut capital = Self::worth(v, b);
            let mut land = i64::from(b.land);
            let mut first: Option<&str> = None;
            if gain > Fx::ZERO {
                for (r, x) in b.upkeep.iter().filter(|(r, _)| r.as_str() != "energy") {
                    let short = *x - have(r).max(Fx::ZERO);
                    if short <= Fx::ZERO {
                        continue;
                    }
                    let Some(k) = cheapest_maker(v, r).and_then(|k| v.building(&k)) else {
                        gain -= short * unit_price(r);
                        continue;
                    };
                    let made = k.produces.get(r).copied().unwrap_or(Fx::ONE);
                    let copies = (short / made).ceil_int();
                    capital += Self::worth(v, k).mul_int(copies);
                    energy += k.upkeep.get("energy").copied().unwrap_or(Fx::ZERO).mul_int(copies);
                    land += i64::from(k.land) * copies;
                    first = first.or(Some(k.id));
                }
                // The pad it needs, whole for the first, else the share it fills.
                if let Some(p) = pad.filter(|_| carried > room.max(Fx::ZERO)) {
                    let share = if pads == 0 {
                        Fx::ONE
                    } else {
                        ((carried - room.max(Fx::ZERO)) * m.pad_days / m.cargo).min(Fx::ONE)
                    };
                    capital += Self::worth(v, p) * share;
                    energy += p.upkeep.get("energy").copied().unwrap_or(Fx::ZERO) * share;
                }
            } else if b.produces.contains_key("science") && self.lab_wanted(v) {
                // A lab, while research worth buying is left: the science it saves buying.
                gain = b.produces["science"] * science_price(v);
                gain -= b
                    .upkeep
                    .iter()
                    .filter(|(r, _)| r.as_str() != "energy")
                    .fold(Fx::ZERO, |a, (r, x)| a + *x * unit_price(r));
            } else if grants(b.id) {
                // A processor: a step of the credit command.
                let price = boredom_price(v);
                let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, price));
                let step = if self.rich(v) { step.max(Fx::from_int(RICH_STEP)) } else { step };
                gain = step * granted(b.id);
                gain -= b
                    .upkeep
                    .iter()
                    .filter(|(r, _)| r.as_str() != "energy")
                    .fold(Fx::ZERO, |a, (r, x)| a + *x * unit_price(r));
                energy += step_energy(v) * granted(b.id);
            } else {
                continue;
            }
            capital += land_unit.mul_int(land);
            offer(first.unwrap_or(b.id), capital, energy, gain);
        }
        // Energy for the steps the buildings leave unfed.
        if let Some(p) = power {
            let price = boredom_price(v);
            let each = step_energy(v);
            let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, price) - Fx::ONE);
            let unfed = (each.mul_int(i64::from(v.processors)) - (spare + steps).max(Fx::ZERO)).max(Fx::ZERO);
            let made = p.produces.get("energy").copied().unwrap_or(Fx::ZERO).min(unfed);
            // (And for the buildings starved of it, the makers' pay for theirs.)
            let starved = (-(spare + steps)).max(Fx::ZERO).min(p.produces.get("energy").copied().unwrap_or(Fx::ZERO));
            let fed = if each > Fx::ZERO { made / each * step } else { Fx::ZERO };
            offer(
                p.id,
                Self::worth(v, p) + land_unit.mul_int(i64::from(p.land)),
                Fx::ZERO,
                fed.max(Fx::ZERO) + starved.mul_int(if self.goods_wait(v) { WAITING_VALUE } else { STARVED_VALUE })
                    - p.produces.get("energy").copied().unwrap_or(Fx::ZERO) * burn,
            );
        }
        // A pad for what the pads owned can't carry, once a good is made.
        if let Some(p) = pad.filter(|p| !full && p.unlocked && !p.at_limit && reachable(v, p) && sold > Fx::ZERO) {
            let short = (-room).max(Fx::ZERO).min(m.cargo / m.pad_days);
            let value =
                self.goods(v).iter().map(|g| m.sale(g, have(g).max(Fx::ZERO), promotes)).fold(Fx::ZERO, |a, x| a + x)
                    / sold;
            let e = p.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
            offer(p.id, Self::worth(v, p) + land_unit.mul_int(i64::from(p.land)), e, short * value);
        }
        // A Mass Driver segment, for a good the pads leave lying.
        if let Some(d) = v.building(MASS_DRIVER).filter(|d| !full && d.unlocked && !d.at_limit && reachable(v, d)) {
            let short = (-room).max(Fx::ZERO).min(self.driver.per_segment);
            let g = self.driver_good(v);
            let price = g.and_then(|g| m.price.get(&g).copied()).unwrap_or(Fx::ZERO) * m.rest;
            offer(d.id, Self::worth(v, d) + land_unit.mul_int(i64::from(d.land)), short.mul_int(2), short * price);
        }
        // Energy first when what is picked would eat more than is spare.
        for out in &mut all {
            if let (Some(b), Some(p)) = (v.building(&out.id), power) {
                if out.power && p.id != b.id && !at_cap(v, "energy") {
                    out.id = p.id.to_string();
                }
            }
        }
        all
    }

    /// The copies to switch off now (484): a maker whose stock covers [`STOCKED_DAYS`] of what
    /// the buildings eat of it, and, while the makers eat more energy than there is, those that earn least for it.
    /// Pads, processors and the speculators' engines stay on.
    pub(super) fn energy_plan(&self, v: &View) -> BTreeMap<&'static str, u32> {
        let mut off: BTreeMap<&'static str, u32> = BTreeMap::new();
        let mut used: BTreeMap<&str, Fx> = BTreeMap::new();
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            for (r, x) in b.upkeep {
                *used.entry(r.as_str()).or_default() += x.mul_int(i64::from(b.owned));
            }
        }
        let sells = |g: &str| self.goods(v).iter().any(|x| x == g);
        // (498: a project's science too, the labs' alone to make: switched off, Artificial Cognition
        // waited for its 2,000 all timeline.)
        let science = self.next_research(v).is_some() || (self.by_return(v) && self.science_wanted(v) > Fx::ZERO);
        let next = self.target.as_deref().and_then(|t| v.building(t));
        let stocked = |r: &str| {
            // (Not a good, nor what the next building is short of.)
            if sells(r) || next.and_then(|b| b.cost.get(r)).is_some_and(|n| amount(v, r) < *n) {
                return false;
            }
            amount(v, r) >= used.get(r).copied().unwrap_or(Fx::ZERO).mul_int(STOCKED_DAYS)
                && (at_cap(v, r) || amount(v, r).mul_int(2) >= cap(v, r).unwrap_or(Fx::MAX))
        };
        // What a copy earns a day, by what it makes; an input at `INPUT_VALUE` a unit.
        let earns = |b: &BuildingView| {
            b.produces.iter().fold(Fx::ZERO, |a, (r, x)| {
                a + *x
                    * match r.as_str() {
                        "credits" => Fx::ONE,
                        "science" if science => unit_price(r),
                        "science" | "earth_tech_points" => Fx::from_int(TECH_VALUE),
                        g if sells(g) => self.prices.get(g).copied().unwrap_or(Fx::ZERO),
                        _ => Fx::from_int(INPUT_VALUE),
                    }
            })
        };
        let mut left = (balance(v).get("energy").copied().unwrap_or(Fx::ZERO))
            - step_energy(v).mul_int(i64::from(v.processors.min(FED_STEPS)));
        let mut list: Vec<(Fx, &'static str, u32, Fx)> = Vec::new();
        for b in v.buildings.iter().filter(|b| b.owned > 0 && !b.produces.is_empty()) {
            let e = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
            if e <= Fx::ZERO || b.produces.contains_key("energy") {
                continue;
            }
            if b.produces.keys().all(|r| stocked(r)) {
                off.insert(b.id, b.owned);
                left += e.mul_int(i64::from(b.owned));
                continue;
            }
            // (A lab with no research left for it eats circuits a launch would sell.)
            let eaten = b
                .upkeep
                .iter()
                .filter(|(r, _)| sells(r))
                .fold(Fx::ZERO, |a, (r, x)| a + *x * self.prices.get(r).copied().unwrap_or(Fx::ZERO));
            if eaten >= earns(b) {
                off.insert(b.id, b.owned);
                left += e.mul_int(i64::from(b.owned));
                continue;
            }
            list.push((earns(b) / e, b.id, b.owned, e));
        }
        // (Fuel Cells burn what the launches fly on: only as many as the propellant past the
        // pads', what is made and what the processors can buy feed.)
        let fuel = crate::agents::planner::model::FUEL;
        for b in v.buildings.iter().filter(|b| b.owned > 0 && b.produces.contains_key("energy")) {
            let Some(each) = b.upkeep.get(fuel).filter(|x| **x > Fx::ZERO) else { continue };
            let pads = v.pads.iter().filter(|x| x.active).count() as i64;
            let made = v.buildings.iter().fold(Fx::ZERO, |a, x| {
                a + x.produces.get(fuel).copied().unwrap_or(Fx::ZERO).mul_int(i64::from(x.active))
            });
            let bought =
                if self.rich(v) { Fx::from_int(i64::from(v.processors)) / Fx::from_int(BUYERS) } else { Fx::ZERO };
            let past = (amount(v, fuel) - self.markets.fuel.mul_int(pads)).max(Fx::ZERO);
            let fed = (past / Fx::from_int(self.gap.max(1) as i64) + made + bought) / *each;
            let fed = u32::try_from(fed.floor_int()).unwrap_or(u32::MAX);
            if fed < b.owned {
                off.insert(b.id, b.owned - fed);
                left -= b.produces["energy"].mul_int(i64::from(b.owned - fed));
            }
        }
        if amount(v, "energy").mul_int(2) >= cap(v, "energy").unwrap_or(Fx::ZERO) {
            return off;
        }
        list.sort();
        for (_, id, owned, e) in list {
            let mut n = 0;
            while left < Fx::ZERO && n < owned {
                left += e;
                n += 1;
            }
            if n > 0 {
                off.insert(id, n);
            }
        }
        off
    }

    /// The energy a day the owned buildings, the loads and the launches of what is sold leave.
    pub(super) fn spare_after_sales(&self, v: &View) -> Fx {
        let bal = balance(v);
        let have = |r: &str| bal.get(r).copied().unwrap_or(Fx::ZERO);
        let fuel = crate::agents::planner::model::FUEL;
        let sold = self.goods(v).iter().filter(|g| g.as_str() != fuel).fold(Fx::ZERO, |a, g| a + have(g).max(Fx::ZERO));
        let load = v.pads.iter().map(|p| p.load).max().filter(|l| *l > Fx::ZERO).unwrap_or(Fx::from_int(5));
        have("energy") - sold * (Fx::from_int(2) / load + self.markets.energy / self.markets.cargo.max(Fx::ONE))
    }

    /// Credits the days a boredom building adds would earn: its cap over the day's growth, at the
    /// run's credits a day.
    pub(super) fn dome_worth(&self, v: &View, b: &BuildingView) -> Fx {
        let cap = b.stores.iter().filter(|(r, _)| **r == "boredom").fold(Fx::ZERO, |a, (_, x)| a + *x);
        let a_day = Pace::read(v).credits;
        let growth = end_growth(v).max(Fx::ONE);
        let left = (v.boredom.cap.unwrap_or(Fx::ZERO) - v.boredom.amount).max(Fx::ZERO) / growth;
        let relief = daily_relief(v, b.id) + dream_relief(b.id) * dreams_a_day(v);
        (cap + relief * left) / growth * a_day
    }

    /// Whether what `x` is worth to the run is still growth: it pays back within `grow` days.
    pub(super) fn pays_soon(&self, x: &Growth) -> bool {
        x.days <= Fx::from_int(self.grow)
    }

    /// Each empty pad's good (`steer`): the one that pays most now for the days the pad would
    /// wait on it, its own return and the filling. So does a pad loading a good hardly made
    /// (`resteer`): switching puts its cargo back in the store. A good a target costs more of than is on
    /// hand is left alone.
    pub(super) fn steer_pads(&self, p: &mut Player) {
        let v = p.view();
        if v.pads.is_empty() || v.pad_goods.is_empty() {
            return;
        }
        let bal = balance(v);
        let need = |g: &str| {
            self.target.as_deref().and_then(|t| v.building(t)).and_then(|b| b.cost.get(g).copied()).unwrap_or(Fx::ZERO)
        };
        let free = |x: &hh_core::view::PadView| {
            let slow = |g: &str| {
                let short = x.capacity - x.cargo - amount(v, g);
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO);
                short > made.max(Fx::ZERO).mul_int(SLOW_FILL)
            };
            x.active && (x.cargo == Fx::ZERO || (self.resteer && x.good.as_deref().is_some_and(slow)))
        };
        // What is on hand of each good past what the pads loading it still take.
        let mut left: BTreeMap<&str, Fx> = v.pad_goods.iter().map(|g| (g.as_str(), amount(v, g))).collect();
        let mut taken: BTreeMap<&str, i64> = BTreeMap::new();
        for x in v.pads.iter().filter(|x| x.active && !free(x)) {
            if let Some(g) = x.good.as_deref() {
                if let Some(l) = left.get_mut(g) {
                    *l -= x.capacity - x.cargo;
                }
                *taken.entry(intern(g)).or_default() += 1;
            }
        }
        let mut acts = Vec::new();
        for (i, x) in v.pads.iter().enumerate().filter(|(_, x)| free(x)) {
            let score = |g: &str| {
                let aboard = if x.good.as_deref() == Some(g) { x.cargo } else { Fx::ZERO };
                let on = left.get(g).copied().unwrap_or(Fx::ZERO) + aboard;
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO);
                // (A good the programs buy ships only from a pile past what is saved for:
                // half loaded, the pad took every unit bought for a building.)
                let bought = !roles::buy(g).is_empty();
                // (One made here and standing at its cap ships too.)
                let full = made > Fx::ZERO && at_cap(v, g);
                if (bought && !full && on < x.capacity + need(g)) || need(g) > on.max(Fx::ZERO) {
                    return None;
                }
                let short = (x.capacity - on).max(Fx::ZERO);
                let fill = if short <= Fx::ZERO {
                    Fx::ZERO
                } else if made <= Fx::ZERO {
                    return None;
                } else {
                    short / made
                };
                let mut pay = self.prices.get(g).copied().unwrap_or(Fx::ZERO) * x.capacity;
                for _ in 0..taken.get(g).copied().unwrap_or(0) {
                    pay = pay * (Fx::ONE - self.markets.dip);
                }
                let days = fill.max(Fx::from_int(i64::from(x.cooldown))) + self.markets.pad_days;
                Some(pay / days)
            };
            let best = v.pad_goods.iter().filter_map(|g| score(g).map(|s| (s, g))).max_by_key(|(s, _)| *s);
            let Some((_, g)) = best else {
                if x.good.is_none() {
                    acts.push(Action::SetPadGood { pad: i as u32, good: v.pad_goods.first().cloned() });
                }
                continue;
            };
            if let Some(l) = left.get_mut(g.as_str()) {
                *l -= x.capacity - if x.good.as_deref() == Some(g.as_str()) { x.cargo } else { Fx::ZERO };
            }
            *taken.entry(intern(g)).or_default() += 1;
            if x.good.as_deref() != Some(g.as_str()) {
                acts.push(Action::SetPadGood { pad: i as u32, good: Some(g.clone()) });
            }
        }
        let mut any = false;
        for a in acts {
            any |= p.apply(&a).is_ok();
        }
        if any {
            p.refresh();
        }
    }
}
