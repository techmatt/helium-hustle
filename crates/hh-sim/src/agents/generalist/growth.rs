//! Act 2's growth (484): the next building is the one whose sales pay back soonest, priced with
//! what it needs beside it (the makers of its inputs, energy, land, a share of a pad).

use super::*;

/// Program steps' energy counted as needed while growing: the steps past these run on what the
/// buildings leave (strategy).
pub(super) const FED_STEPS: u32 = 2;
/// Credits a day a unit of energy costs a new purchase when it comes from what earns least now,
/// not from a new power maker (strategy).
const DISPLACED: i64 = 3;
/// Looks the average of what the programs buy is taken over (519; strategy).
const BUYING_LOOKS: i64 = 10;
/// Days goods piled up past a pad's cargo should clear in (strategy).
const CLEAR_DAYS: i64 = 200;
/// Credits past the next purchase's at which a run counts as rich, a program step's worth then
/// (it buys what the projects take), and the days a purchase may take to pay back (strategy).
const RICH: i64 = 2500;
const RICH_STEP: i64 = 15;
const RICH_PAYBACK: i64 = 400;
/// Labs a growing run builds for its research (strategy).
pub(super) const LABS: u32 = 3;
/// Credits a unit of energy is worth while goods wait on it to be sold, and days ahead a pad's
/// return is planned for (strategy).
const WAITING_VALUE: i64 = 30;
const RETURN_DAYS: u32 = 8;
/// Credits a unit of energy is worth to a maker that starves for it (strategy).
const STARVED_VALUE: i64 = 4;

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
        // (519: a day's own power past two launches' has the launch's in it: a grown run shut every maker,
        // and loaded nothing, for each full pad.)
        self.grows(v)
            && self.energy_made(v) < self.markets.energy.mul_int(2)
            && v.pads.iter().any(|x| x.active && x.cooldown == 0 && x.cargo >= x.capacity)
            && amount(v, "energy") < self.markets.energy + buys
    }

    /// Propellant to keep on hand: a launch's for each active pad, and what the Fuel Cells
    /// burn to the next look and a few days past it.
    pub(super) fn fuel_stock(&self, v: &View) -> Fx {
        let fuel = crate::agents::planner::model::FUEL;
        let pads = v.pads.iter().filter(|x| x.active).count() as i64;
        let burnt = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0 && self.made(b).contains_key("energy"))
            .filter_map(|b| self.eaten(b).get(fuel).map(|x| x.mul_int(i64::from(b.owned))))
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
        let bal = self.balance(v);
        let have = |r: &str| bal.get(r).copied().unwrap_or(Fx::ZERO);
        let m = &self.markets;
        let promotes = self.promotes(v);
        let fuel = crate::agents::planner::model::FUEL;
        let sells = |g: &str| self.goods(v).iter().any(|x| x == g);
        let sold: Fx =
            self.goods(v).iter().filter(|g| g.as_str() != fuel).fold(Fx::ZERO, |a, g| a + have(g).max(Fx::ZERO));
        // Energy a unit sold takes: its loading and its share of a launch's.
        let load = v.pads.iter().map(|p| p.load).max().filter(|l| *l > Fx::ZERO).unwrap_or(m.load);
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
                    && self.made(b).get("energy").is_some_and(|e| *e > Fx::ZERO)
                    && self.eaten(b).keys().all(|r| r == "energy" || owns_maker(v, r) || buyable(v, r))
            })
            .min_by_key(|b| per_unit(v, b, "energy"));
        // What a unit of its energy costs to run, its input bought.
        let burn = power.map_or(Fx::ZERO, |p| {
            let eaten = self.eaten(p).iter().filter(|(r, _)| r.as_str() != "energy");
            eaten.fold(Fx::ZERO, |a, (r, x)| a + *x * unit_price(r))
                / self.made(p).get("energy").copied().unwrap_or(Fx::ONE)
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
                    let made = self.made(p).get("energy").copied().unwrap_or(Fx::ONE);
                    (Self::worth(v, p) + land_unit.mul_int(i64::from(p.land))) * short / made
                }
                None => Fx::MAX,
            }
        };
        let full = self.pads > 0 && pads >= self.pads;
        // (519) What `short` energy a day costs in credits a day with no new maker: Earth's while it sells
        // more, the rest from what earns least now.
        let grid = self.grid(v);
        let tapped = |short: Fx| {
            let (price, more) =
                grid.as_ref().map_or((Fx::ZERO, Fx::ZERO), |g| (g.price, (g.most - self.bought).max(Fx::ZERO)));
            let sold = if price < Fx::from_int(DISPLACED) { short.min(more) } else { Fx::ZERO };
            sold * price + (short - sold).mul_int(DISPLACED)
        };
        let mut all: Vec<Growth> = Vec::new();
        // (Its energy past what is spare from a new power maker, or from what earns least now,
        // whichever pays back sooner.)
        let mut offer = |id: &str, capital: Fx, energy: Fx, gain: Fx| {
            let days = |c: Fx, g: Fx| if g > Fx::ZERO { c.checked_div(g).unwrap_or(Fx::MAX) } else { Fx::MAX };
            let short = (energy - spare.max(Fx::ZERO)).max(Fx::ZERO);
            let built = days(capital.saturating_add(energy_cost(energy)), gain - short * burn);
            let taken = days(capital, gain - tapped(short));
            let d = built.min(taken);
            if d < Fx::MAX {
                all.push(Growth { id: id.to_string(), days: d, power: short > Fx::ZERO && built <= taken });
            }
        };
        for b in v.buildings.iter().filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && reachable(v, b)) {
            let mut gain = Fx::ZERO;
            let mut carried = Fx::ZERO;
            for (r, x) in self.made(b) {
                let buys = self.buying.get(r.as_str()).copied().filter(|_| self.save).unwrap_or(Fx::ZERO);
                if r == fuel {
                    // Launches' fuel saves its buys; past that it counts for nothing here.
                    // (519: the ships' too, `save`.)
                    let saved = x.min(&fuel_short.max(buys)).to_owned();
                    gain += saved * unit_price(r);
                    continue;
                }
                let saved = buys.min(*x);
                gain += saved * unit_price(r);
                let x = *x - saved;
                if sells(r) && x > Fx::ZERO {
                    let now = have(r).max(Fx::ZERO);
                    gain += m.sale(r, now + x, promotes) - m.sale(r, now, promotes);
                    gain -= x / m.cargo * m.fuel * unit_price(fuel);
                    carried += x;
                }
            }
            // (`pads`: no maker of more than the pads it stops at carry.)
            if full && carried > room.max(Fx::ZERO) {
                continue;
            }
            let mut energy = self.eaten(b).get("energy").copied().unwrap_or(Fx::ZERO) + carried * unit_energy;
            let mut capital = Self::worth(v, b);
            let mut land = i64::from(b.land);
            let mut first: Option<&str> = None;
            if gain > Fx::ZERO {
                for (r, x) in self.eaten(b).iter().filter(|(r, _)| r.as_str() != "energy") {
                    let short = *x - have(r).max(Fx::ZERO);
                    if short <= Fx::ZERO {
                        continue;
                    }
                    let Some(k) = cheapest_maker(v, r).and_then(|k| v.building(&k)) else {
                        gain -= short * unit_price(r);
                        continue;
                    };
                    let made = self.made(k).get(r).copied().unwrap_or(Fx::ONE);
                    let copies = (short / made).ceil_int();
                    capital += Self::worth(v, k).mul_int(copies);
                    energy += self.eaten(k).get("energy").copied().unwrap_or(Fx::ZERO).mul_int(copies);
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
                    energy += self.eaten(p).get("energy").copied().unwrap_or(Fx::ZERO) * share;
                }
            } else if self.made(b).contains_key("science") && self.lab_wanted(v) {
                // A lab, while research worth buying is left: the science it saves buying.
                gain = self.made(b)["science"] * science_price(v);
                gain -= self
                    .eaten(b)
                    .iter()
                    .filter(|(r, _)| r.as_str() != "energy")
                    .fold(Fx::ZERO, |a, (r, x)| a + *x * unit_price(r));
            } else if grants(b.id) {
                // A processor: a step of the credit command.
                let price = boredom_price(v);
                let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, price));
                let step = if self.rich(v) { step.max(Fx::from_int(RICH_STEP)) } else { step };
                gain = step * granted(b.id);
                gain -= self
                    .eaten(b)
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
            let made = self.made(p).get("energy").copied().unwrap_or(Fx::ZERO).min(unfed);
            // (And for the buildings starved of it, the makers' pay for theirs.)
            let starved = (-(spare + steps)).max(Fx::ZERO).min(self.made(p).get("energy").copied().unwrap_or(Fx::ZERO));
            let fed = if each > Fx::ZERO { made / each * step } else { Fx::ZERO };
            offer(
                p.id,
                Self::worth(v, p) + land_unit.mul_int(i64::from(p.land)),
                Fx::ZERO,
                fed.max(Fx::ZERO) + starved.mul_int(if self.goods_wait(v) { WAITING_VALUE } else { STARVED_VALUE })
                    - self.made(p).get("energy").copied().unwrap_or(Fx::ZERO) * burn,
            );
        }
        // A pad for what the pads owned can't carry, once a good is made.
        if let Some(p) = pad.filter(|p| !full && p.unlocked && !p.at_limit && reachable(v, p) && sold > Fx::ZERO) {
            let short = (-room).max(Fx::ZERO).min(m.cargo / m.pad_days);
            let value =
                self.goods(v).iter().map(|g| m.sale(g, have(g).max(Fx::ZERO), promotes)).fold(Fx::ZERO, |a, x| a + x)
                    / sold;
            let e = self.eaten(p).get("energy").copied().unwrap_or(Fx::ZERO);
            offer(p.id, Self::worth(v, p) + land_unit.mul_int(i64::from(p.land)), e, short * value);
        }
        // A Mass Driver segment, for a good the pads leave lying.
        if let Some(d) = v.building(MASS_DRIVER).filter(|d| !full && d.unlocked && !d.at_limit && reachable(v, d)) {
            let short = (-room).max(Fx::ZERO).min(m.load);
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

    /// Reads what the programs buy a day of each resource (519) into a running average of the looks.
    pub(super) fn read_buying(&mut self, v: &View) {
        for res in ["titanium", crate::agents::planner::model::FUEL, "regolith", "ice"] {
            let buy = roles::buy(res);
            let made = v.commands.iter().find(|c| *c.id == *buy).and_then(|c| c.produces.get(res).copied());
            let steps =
                v.programs.iter().filter(|x| x.processors > 0 && !x.entries.is_empty()).fold(Fx::ZERO, |a, x| {
                    let days: i64 = x.entries.iter().map(|e| i64::from(e.count())).sum();
                    let ours =
                        x.entries.iter().filter(|e| e.command_id() == Some(buy)).map(|e| i64::from(e.count())).sum();
                    a + Fx::from_int(ours).mul_int(i64::from(x.processors)) / Fx::from_int(days.max(1))
                });
            let now = steps * made.unwrap_or(Fx::ZERO);
            let e = self.buying.entry(res).or_insert(now);
            *e += (now - *e) / Fx::from_int(BUYING_LOOKS);
        }
    }

    /// Whether what `x` is worth to the run is still growth: it pays back within `grow` days.
    pub(super) fn pays_soon(&self, x: &Growth) -> bool {
        x.days <= Fx::from_int(self.grow)
    }
}
