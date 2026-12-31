//! What runs while energy is short: the makers an Act 2 run switches off and the energy its sales
//! leave (docs/generalist-growth.md, *What runs*).

use super::*;

/// Days of its use an input's stock covers before its makers rest (strategy).
const STOCKED_DAYS: i64 = 20;
/// Credits a point of Earth Tech is worth against a maker's goods when energy is short, and a
/// unit of an input the makers eat (strategy).
const TECH_VALUE: i64 = 3;
const INPUT_VALUE: i64 = 4;
/// Of its processors, one in this many buys propellant for the Fuel Cells while credits pile up
/// (strategy).
const BUYERS: i64 = 3;

/// Days of Buy Energy's price kept on hand before it is run (strategy).
const GRID_DAYS: i64 = 10;
/// One processor in this many buys energy at most (strategy).
const GRID_SHARE: u32 = 3;

/// Energy bought from Earth (Buy Energy).
pub(super) struct Grid {
    /// Energy one step brings.
    pub made: Fx,
    /// Credits a unit costs, the step's own earnings with it.
    pub price: Fx,
    /// The most a day it buys.
    pub most: Fx,
}

impl Generalist {
    /// Buy Energy as a source (519), once it is open and its next days are paid for.
    pub(super) fn grid(&self, v: &View) -> Option<Grid> {
        if !self.grid || !Self::act2(v) || self.broke(v) {
            return None;
        }
        let c = v.commands.iter().find(|c| c.unlocked && Some(c.id) == roles::power())?;
        let made = c.produces.get("energy").copied().filter(|x| *x > Fx::ZERO)?;
        let cost = c.costs.get("credits").copied().unwrap_or(Fx::ZERO);
        if amount(v, "credits") < cost.mul_int(GRID_DAYS) {
            return None;
        }
        let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, boredom_price(v))).max(Fx::ZERO);
        let seats = (v.processors / GRID_SHARE).max(1);
        Some(Grid { made, price: (cost + step) / made, most: made.mul_int(i64::from(seats)) })
    }

    /// The copies to switch off now (484): a maker whose stock covers [`STOCKED_DAYS`] of what
    /// the buildings eat of it, and, while the makers eat more energy than there is, those that earn least for it.
    /// Pads, processors and the speculators' engines stay on.
    pub(super) fn energy_plan(&self, v: &View) -> (BTreeMap<&'static str, u32>, Fx) {
        let mut off: BTreeMap<&'static str, u32> = BTreeMap::new();
        let mut used: BTreeMap<&str, Fx> = BTreeMap::new();
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            for (r, x) in self.eaten(b) {
                *used.entry(r.as_str()).or_default() += x.mul_int(i64::from(b.owned));
            }
        }
        let sells = |g: &str| self.goods(v).iter().any(|x| x == g);
        // (498: a project's science too, the labs' alone to make: switched off, Artificial Cognition
        // waited for its 2,000 all timeline.)
        let science = self.next_research(v).is_some() || (Self::act2(v) && self.science_wanted(v) > Fx::ZERO);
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
            self.made(b).iter().fold(Fx::ZERO, |a, (r, x)| {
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
        let grid = self.grid(v);
        let mut left = self.energy_left(v);
        let mut list: Vec<(Fx, &'static str, u32, Fx)> = Vec::new();
        for b in v.buildings.iter().filter(|b| b.owned > 0 && !self.made(b).is_empty()) {
            let e = self.eaten(b).get("energy").copied().unwrap_or(Fx::ZERO);
            if e <= Fx::ZERO || self.made(b).contains_key("energy") {
                continue;
            }
            // (519: nor a good its pads leave lying: full stores of He-3 and circuits ate the energy the pads
            // stood idle for.)
            let lies = |r: &str| {
                let pads = v.pads.iter().filter(|x| x.good.as_deref() == Some(r)).count().max(1) as i64;
                sells(r)
                    && amount(v, r) >= self.markets.cargo.mul_int(pads)
                    && amount(v, r).mul_int(4) >= cap(v, r).unwrap_or(Fx::MAX).mul_int(3)
            };
            if self.made(b).keys().all(|r| stocked(r) || lies(r)) {
                off.insert(b.id, b.owned);
                left += e.mul_int(i64::from(b.owned));
                continue;
            }
            // (A lab with no research left for it eats circuits a launch would sell.)
            let eaten = self
                .eaten(b)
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
        let fuel = FUEL;
        for b in v.buildings.iter().filter(|b| b.owned > 0 && self.made(b).contains_key("energy")) {
            let Some(each) = self.eaten(b).get(fuel).filter(|x| **x > Fx::ZERO) else { continue };
            let pads = v.pads.iter().filter(|x| x.active).count() as i64;
            let made = v.buildings.iter().fold(Fx::ZERO, |a, x| {
                a + self.made(x).get(fuel).copied().unwrap_or(Fx::ZERO).mul_int(i64::from(x.active))
            });
            let bought =
                if self.rich(v) { Fx::from_int(i64::from(v.processors)) / Fx::from_int(BUYERS) } else { Fx::ZERO };
            let past = (amount(v, fuel) - self.markets.fuel.mul_int(pads)).max(Fx::ZERO);
            let fed = (past / Fx::from_int(self.gap.max(1) as i64) + made + bought) / *each;
            let fed = u32::try_from(fed.floor_int()).unwrap_or(u32::MAX);
            if fed < b.owned {
                off.insert(b.id, b.owned - fed);
                left -= self.made(b)["energy"].mul_int(i64::from(b.owned - fed));
            }
        }
        if grid.is_none() && amount(v, "energy").mul_int(2) >= cap(v, "energy").unwrap_or(Fx::ZERO) {
            return (off, Fx::ZERO);
        }
        list.sort();
        // (519: a maker that earns more for its energy than Earth asks runs on bought energy.)
        for (worth, id, owned, e) in list {
            let bought = grid.as_ref().filter(|g| worth > g.price).map_or(Fx::ZERO, |g| g.most);
            let mut n = 0;
            while left + bought < Fx::ZERO && n < owned {
                left += e;
                n += 1;
            }
            if n > 0 {
                off.insert(id, n);
            }
        }
        (off, grid.map_or(Fx::ZERO, |g| (-left).clamp(Fx::ZERO, g.most)))
    }

    /// Energy the owned buildings make a day, before Grid disruption's share.
    pub(super) fn energy_gross(&self, v: &View) -> Fx {
        v.buildings.iter().fold(Fx::ZERO, |a, b| {
            a + self.made(b).get("energy").copied().unwrap_or(Fx::ZERO).mul_int(i64::from(b.owned))
        })
    }

    /// Energy the owned buildings make a day, less Grid disruption's share.
    pub(super) fn energy_made(&self, v: &View) -> Fx {
        self.energy_gross(v) * (Fx::ONE - self.markets.drained)
    }

    /// The energy a day the owned buildings leave (519) after Grid disruption's share, what the programs' tabs
    /// spend and the launches of what is sold. (A pad whose energy isn't paid is shut: with ATLAS's share and
    /// the loads left out, five of seven stood full and shut for a thousand days.)
    fn energy_left(&self, v: &View) -> Fx {
        let bal = self.balance(v);
        let have = |r: &str| bal.get(r).copied().unwrap_or(Fx::ZERO);
        let costs = |e: &Entry| {
            let c = v.commands.iter().find(|c| e.command_id() == Some(c.id) && *c.id != *roles::launch());
            c.and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO)
        };
        let tabs = v.programs.iter().filter(|x| x.processors > 0 && !x.entries.is_empty()).fold(Fx::ZERO, |a, x| {
            let days: i64 = x.entries.iter().map(|e| i64::from(e.count())).sum();
            let spent = x.entries.iter().fold(Fx::ZERO, |a, e| a + costs(e).mul_int(i64::from(e.count())));
            a + spent.mul_int(i64::from(x.processors)) / Fx::from_int(days.max(1))
        });
        let sold = self.sold_a_day(v, &have);
        let launches = sold / self.markets.cargo.max(Fx::ONE);
        let drained = self.energy_gross(v) - self.energy_made(v);
        have("energy") - drained - tabs - launches * self.markets.energy
    }

    /// Units a day of what this player sells, propellant aside, at the balance `have` reads.
    pub(super) fn sold_a_day(&self, v: &View, have: &dyn Fn(&str) -> Fx) -> Fx {
        self.goods(v).iter().filter(|g| g.as_str() != FUEL).fold(Fx::ZERO, |a, g| a + have(g).max(Fx::ZERO))
    }

    /// Energy a unit sold takes: its loading and its share of a launch's.
    pub(super) fn unit_energy(&self, v: &View) -> Fx {
        let m = &self.markets;
        let load = v.pads.iter().map(|p| p.load).max().filter(|l| *l > Fx::ZERO).unwrap_or(m.load);
        m.load_energy / load + m.energy / m.cargo.max(Fx::ONE)
    }

    /// The energy a day the owned buildings, the loads and the launches of what is sold leave.
    pub(super) fn spare_after_sales(&self, v: &View) -> Fx {
        let bal = self.balance(v);
        let have = |r: &str| bal.get(r).copied().unwrap_or(Fx::ZERO);
        let sold = self.sold_a_day(v, &have);
        have("energy") - sold * self.unit_energy(v)
    }
}
