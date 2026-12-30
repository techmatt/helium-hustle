//! What the generalist researches and where the science comes from (498; docs/generalist-research.md).
//!
//! In Act 2 (`by_return`) an item is worth what it returns over the days the run has left, in
//! credits, read off its content row: what it opens or the number it changes. It is bought while
//! that is more than its science costs, the best return for its price first.

use super::*;
use hh_core::content::ResearchEffect;

/// Credits a unit of energy is worth when research saves or makes it (strategy).
const ENERGY_WORTH: i64 = 3;
/// What Trade Promotion counts as returning under `trade=2` (576), past anything else on sale.
const TRADE_ALWAYS: i64 = 100_000_000;
/// Copies of a building that lengthens the run counted at most when its research is priced
/// (strategy).
const COPIES: u32 = 4;
/// Of what the speculators take, the percent the engines win back, and what the research that
/// strengthens them adds (strategy; 484 read the take at a third of launch pay without engines and a
/// tenth with them).
const WON_BACK: i64 = 60;
const BOOSTED: i64 = 10;
/// The most days of a run an item's return is counted over (strategy).
const MOST_DAYS: i64 = 2000;
/// A rank's Fund research is worth its price while that is at most this percent of what the run
/// earns in the days it has left (strategy: a rank is the objective, not a return).
const RANK_SHARE: i64 = 10;
/// Percent of an item's price its return must reach before the run's credits are held for it ahead
/// of the projects (strategy).
const HOLD_AT: i64 = 150;

/// What a run earns a day: its launches, their pay, all credits, the speculators' take.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Pace {
    pub launches: Fx,
    pub pay: Fx,
    pub credits: Fx,
    pub take: Fx,
}

impl Pace {
    /// This run's average so far.
    pub(super) fn read(v: &View) -> Self {
        let day = Fx::from_int((v.day as i64).max(1));
        Pace {
            launches: Fx::from_int(i64::from(v.run_stats.shipments)) / day,
            pay: v.run_stats.trade_credits / day,
            credits: v.run_stats.credits_earned / day,
            take: v.run_stats.speculator_take / day,
        }
    }
}

/// An open item with what it returns.
#[derive(Clone, Copy)]
pub(super) struct Choice {
    pub id: &'static str,
    /// Its science, and that of what it only leads to (Thought Experiments' Theorem).
    pub science: Fx,
    /// Credits it returns over the rest of the run.
    pub worth: Fx,
    /// Days its return takes to cover its price.
    pub days: Fx,
}

/// What a unit of science costs now, in credits: its buy command's price as the view shows it (the
/// talent's in it).
pub(super) fn science_price(v: &View) -> Fx {
    let cmd = roles::buy("science");
    v.commands
        .iter()
        .find(|c| c.id == cmd)
        .and_then(|c| c.costs.get("credits")?.checked_div(*c.produces.get("science")?))
        .filter(|x| *x > Fx::ZERO)
        .unwrap_or_else(|| unit_price("science"))
}

/// The command that makes science for energy alone (Theorize), if it is open.
pub(super) fn science_command(v: &View) -> Option<&'static str> {
    science_row().filter(|c| command_unlocked(v, &c.id)).map(|c| c.id.as_str())
}

/// The science one run of command `id` makes now, every bonus in (499), or the row's 1 if none.
pub(super) fn science_made(v: &View, id: &str) -> Fx {
    let made = v.commands.iter().find(|c| c.id == id).and_then(|c| c.produces.get("science").copied());
    made.filter(|x| *x > Fx::ZERO).unwrap_or(Fx::ONE)
}

fn science_row() -> Option<&'static hh_core::content::Command> {
    content()
        .commands
        .iter()
        .find(|c| c.produces.len() == 1 && c.produces.contains_key("science") && c.costs.keys().all(|r| r == "energy"))
}

/// Days the run has left: the boredom left over the mean of its growth now and in the phase it ends
/// in, less what the Dreams take off; at most the timeline's own and [`MOST_DAYS`]. The yearly
/// escalation is not in it: forecast year by year it read level or worse (498).
pub(super) fn days_left(v: &View) -> Fx {
    let most = v.saga.days_left.map_or(MOST_DAYS, |d| i64::try_from(d).unwrap_or(MOST_DAYS).min(MOST_DAYS));
    let most = Fx::from_int(most);
    let Some(cap) = v.boredom.cap else { return most };
    let left = (cap - v.boredom.amount).max(Fx::ZERO);
    let growth = end_growth(v).max(v.boredom.rate).saturating_add(v.boredom.rate) / Fx::from_int(2);
    let relief = dreams_a_day(v) * (-command_boredom(v, roles::dream())).max(Fx::ZERO);
    let net = (growth - relief).max(growth / Fx::from_int(4)).max(Fx::EPSILON);
    left.checked_div(net).unwrap_or(most).min(most)
}

impl Generalist {
    /// Whether research is chosen by what it returns (`by_return`, Act 2).
    pub(super) fn by_return(&self, v: &View) -> bool {
        self.by_return && self.grows(v)
    }

    /// Credits `extra` more copies' worth of what building `id` makes would cost: what research that
    /// raises its output saves, at the next copy's price; for a good the pads sell, at most what the
    /// extra sells for over `days`.
    fn copies_worth(&self, v: &View, b: &BuildingView, extra: Fx, days: Fx) -> Fx {
        let copies = extra.mul_int(i64::from(b.owned));
        let energy = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
        let price = Self::worth(v, b) + (energy.mul_int(ENERGY_WORTH) * days);
        let saved = copies * price;
        let bal = self.balance(v);
        let mut sells = Fx::ZERO;
        let mut other = false;
        for (r, x) in b.produces {
            if self.goods(v).iter().any(|g| g == r) {
                let now = bal.get(r.as_str()).copied().unwrap_or(Fx::ZERO).max(Fx::ZERO);
                sells += self.markets.sale(r, now + *x * copies, Fx::ZERO) - self.markets.sale(r, now, Fx::ZERO);
            } else {
                other = true;
            }
        }
        if other {
            saved
        } else {
            saved.min(sells * days)
        }
    }

    /// Credits one effect returns over `days` more days of the run.
    fn effect_worth(&self, v: &View, e: &ResearchEffect, days: Fx) -> Fx {
        // (The day's pace: the run's average, or what came in since the last look if more.)
        let Pace { launches, pay, credits, take } = Pace::read(v);
        let pace = if credits > Fx::ZERO {
            (self.income.rate / credits.max(Fx::ONE)).max(Fx::ONE).min(Fx::from_int(2))
        } else {
            Fx::ONE
        };
        let price = boredom_price(v);
        let dream = roles::dream();
        let dreamt = (-command_boredom(v, dream)).max(Fx::ZERO) * dreams_a_day(v);
        let key = |k: &str, m: Fx| -> Fx {
            match k {
                "shipment_credit_mult" => pay * pace * (m - Fx::ONE) * days,
                "launch_fuel_mult" => {
                    let fuel = FUEL;
                    launches * pace * self.markets.fuel * (Fx::ONE - m) * unit_price(fuel) * days
                }
                "launch_energy_mult" => {
                    launches * pace * self.markets.energy.mul_int(ENERGY_WORTH) * (Fx::ONE - m) * days
                }
                "boredom_growth_mult" => {
                    let left = (v.boredom.cap.unwrap_or(Fx::ZERO) - v.boredom.amount).max(Fx::ZERO);
                    (left + dreamt * days) * (Fx::ONE - m) * price
                }
                // (A Theorem's cut of the yearly escalation is left out on purpose: with the days it adds
                // priced in, runs went on 2,000 days longer on Class A and the fleet read 266 less.)
                "escalation_excess_mult" => Fx::ZERO,
                "dream_he3_mult" => {
                    let goods = content().command(dream).map_or(Fx::ZERO, |c| {
                        let goods = c.costs.iter().filter(|(r, _)| *r != "energy");
                        goods.fold(Fx::ZERO, |a, (r, n)| a + *n * unit_price(r))
                    });
                    dreams_a_day(v) * goods * (Fx::ONE - m) * days
                }
                "dream_relief_mult" => dreamt * (m - Fx::ONE) * price * days,
                "engine_removal_mult" => (take * pace * days).mul_ratio(BOOSTED, 100),
                _ => content()
                    .buildings
                    .iter()
                    .filter(|b| b.output_modifiers.iter().any(|x| x == k))
                    .filter_map(|b| v.building(&b.id))
                    .filter(|b| b.owned > 0)
                    .fold(Fx::ZERO, |a, b| a + self.copies_worth(v, b, m - Fx::ONE, days)),
            }
        };
        match e {
            ResearchEffect::Modifier { key: k, value } => key(k, *value),
            ResearchEffect::Modifiers { values } => values.iter().fold(Fx::ZERO, |a, (k, m)| a + key(k, *m)),
            ResearchEffect::BuildingOutputAdd { building, resource, value } => {
                v.building(building).filter(|b| b.owned > 0).map_or(Fx::ZERO, |b| {
                    let made = b.produces.get(resource).copied().unwrap_or(Fx::ONE).max(Fx::EPSILON);
                    self.copies_worth(v, b, *value / made, days)
                })
            }
            ResearchEffect::BuildingScale { building, value } => v
                .building(building)
                .filter(|b| b.owned > 0)
                .map_or(Fx::ZERO, |b| self.copies_worth(v, b, *value - Fx::ONE, days)),
            ResearchEffect::LoadPerExecution { value } => {
                let load = v.pads.iter().map(|p| p.load).max().filter(|l| *l > Fx::ZERO);
                // (The pads show the size with its multiplier in, the item's is before it.)
                let next = *value * self.markets.load_mult;
                load.filter(|l| *l < next).map_or(Fx::ZERO, |l| {
                    let steps = launches * pace * self.markets.cargo * (Fx::ONE / l - Fx::ONE / next);
                    // (A Load is a step and its energy.)
                    let step = earner_cmd(v).map_or(Fx::ONE, |c| step_worth(v, c, price)).max(Fx::ONE);
                    steps * (step + self.markets.load_energy.mul_int(ENERGY_WORTH)) * days
                })
            }
            ResearchEffect::CommandCostOverride { command, resource, value } => {
                let now = v.commands.iter().find(|c| c.id == *command);
                let now = now.and_then(|c| c.costs.get(resource)).copied().unwrap_or(Fx::ZERO);
                let steps = if command == dream { dreams_a_day(v) } else { steps_a_day(v, command) };
                let unit = if resource == "energy" { Fx::from_int(ENERGY_WORTH) } else { unit_price(resource) };
                (now - *value).max(Fx::ZERO) * steps * unit * days
            }
            ResearchEffect::All { effects } => effects.iter().fold(Fx::ZERO, |a, x| a + self.effect_worth(v, x, days)),
            _ => Fx::ZERO,
        }
    }

    /// Credits what research `id` opens returns over `days`: a building that lengthens the run, the
    /// engines, a boredom tool, a better credit command, Promote.
    fn opens_worth(&self, v: &View, id: &str, days: Fx) -> Fx {
        let c = content();
        let price = boredom_price(v);
        // (`command_energy`, 576: a credit command's step less the energy it eats.)
        let step = |c: &hh_core::content::Command| {
            let energy = if self.command_energy { energy_cost(&c.id).mul_int(ENERGY_WORTH) } else { Fx::ZERO };
            step_worth(v, c, price) - energy
        };
        let earn = earner_cmd(v).map_or(Fx::ONE, step).max(Fx::ONE);
        let mut out = Fx::ZERO;
        for b in &c.buildings {
            if roles::research_of_building(&b.id) != Some(id) {
                continue;
            }
            if stores(&b.id, "boredom") {
                let Some(b) = v.building(&b.id) else { continue };
                let (gain, mut cost) = (self.dome_worth(v, b), Self::worth(v, b));
                for _ in 0..COPIES {
                    out += (gain - cost).max(Fx::ZERO);
                    cost += cost / Fx::from_int(2);
                }
            } else if self.engines && b.effects.iter().any(|e| matches!(e, BuildingEffect::RemoveSpeculators)) {
                out += (Pace::read(v).take * days).mul_ratio(WON_BACK, 100);
            }
        }
        for k in &c.commands {
            if roles::research_of(&k.id) != Some(id) || (k.id != roles::dream() && k.effect.is_some()) {
                if let Some(hh_core::content::CommandEffect::Promote { good }) = &k.effect {
                    if self.promote
                        && roles::research_of(&k.id) == Some(id)
                        && Self::shipped(v).contains(&good.as_str())
                    {
                        let bal = self.balance(v);
                        let now = bal.get(good.as_str()).copied().unwrap_or(Fx::ZERO).max(Fx::ZERO);
                        let each = Fx::ONE / Fx::from_int(Self::shipped(v).len() as i64);
                        if self.trade >= 2 {
                            return Fx::from_int(TRADE_ALWAYS);
                        }
                        let energy = energy_cost(&k.id).mul_int(ENERGY_WORTH);
                        let (more, own) = if self.promote_costs {
                            let m = &self.markets;
                            let more = m.sale_capped(good, now, each) - m.sale_capped(good, now, Fx::ZERO);
                            (more, k.costs.get("credits").copied().unwrap_or(Fx::ZERO))
                        } else {
                            (self.markets.sale(good, now, each) - self.markets.sale(good, now, Fx::ZERO), Fx::ZERO)
                        };
                        out += (more - each * (earn + energy + own)).max(Fx::ZERO) * days;
                    }
                }
                continue;
            }
            if k.id == roles::dream() {
                // (A seat a day, as many as the day's growth asks.)
                let relief = (-command_boredom(v, &k.id)).max(Fx::ZERO);
                let cost = k.costs.iter().fold(Fx::ZERO, |a, (r, n)| {
                    a + if r == "energy" { n.mul_int(ENERGY_WORTH) } else { *n * unit_price(r) }
                });
                if relief > Fx::ZERO {
                    let seats = end_growth(v)
                        .checked_div(relief)
                        .unwrap_or(Fx::ONE)
                        .ceil_int()
                        .clamp(1, i64::from(v.processors.max(2) / 2));
                    out += (relief * price - cost - earn).max(Fx::ZERO).mul_int(seats) * days;
                }
            } else if k.produces.contains_key("credits") {
                out += (step(k) - earn).max(Fx::ZERO) * Fx::from_int(i64::from(v.processors)) * days;
            }
        }
        out
    }

    /// Credits the science command (Theorize) saves over `days`, making `wanted` science that would be
    /// bought: each step's science at its price, its relief, less its energy and the step.
    fn theorize_worth(&self, v: &View, wanted: Fx, days: Fx) -> Fx {
        let Some(row) = science_row() else { return Fx::ZERO };
        let price = boredom_price(v);
        let made = science_made(v, &row.id);
        let energy = row.costs.get("energy").copied().unwrap_or(Fx::ZERO);
        // (The seats it could have: half the processors.)
        let steps = (Fx::from_int(i64::from(v.processors)) * days / Fx::from_int(2)).min(wanted / made);
        // (Buying a unit is a step and an energy too.)
        let each = made * science_price(v) + (-command_boredom(v, &row.id)).max(Fx::ZERO) * price
            - (energy - Fx::ONE).mul_int(ENERGY_WORTH);
        steps * each.max(Fx::ZERO)
    }

    /// The open items worth more than their science costs, the best return for the price first.
    /// (An item that costs next to nothing, `cheap`, is bought outside this: [`next_research`].)
    pub(super) fn choices(&self, v: &View) -> Vec<Choice> {
        let days = days_left(v);
        let unit = science_price(v);
        let mut out: Vec<Choice> = Vec::new();
        let mut wanted = Fx::ZERO;
        let theorizes = science_row().and_then(|c| roles::research_of(&c.id));
        let choice = |id: &'static str, science: Fx, worth: Fx| {
            let cost = science * unit;
            let paid = worth > Fx::ZERO;
            let days = cost.checked_mul(days).filter(|_| paid).and_then(|x| x.checked_div(worth)).unwrap_or(Fx::MAX);
            Choice { id, science, worth, days }
        };
        let enough =
            |c: &Choice| c.worth > Fx::ZERO && c.worth.mul_int(100) >= (c.science * unit).mul_int(self.return_at);
        for r in v.research.iter().filter(|r| researchable(r) && Some(r.id) != theorizes) {
            let Some(item) = content().research.iter().find(|x| x.id == r.id) else { continue };
            let mut worth = self.opens_worth(v, r.id, days);
            for e in item.effect.iter() {
                worth += self.effect_worth(v, e, days);
            }
            // A rank's Fund research, while the run can well pay for it.
            if self.aim == Aim::Rank && roles::research_of(roles::fund(self.axis)) == Some(r.id) {
                let earns = (Pace::read(v).credits * days).mul_ratio(RANK_SHARE, 100);
                if r.cost * unit <= earns {
                    worth = worth.max((r.cost * unit).mul_ratio(self.return_at.max(100), 100));
                }
            }
            let c = choice(item.id.as_str(), r.cost, worth);
            if enough(&c) {
                wanted += r.cost;
                out.push(c);
            }
        }
        // Thought Experiments: the science its command makes for the rest, and the Theorems it leads to.
        if let Some(r) = v.research.iter().find(|r| Some(r.id) == theorizes && researchable(r)) {
            let (mut science, mut led) = (r.cost, Fx::ZERO);
            for id in roles::escalation_research() {
                let Some(item) = content().research.iter().find(|x| x.id == id) else { break };
                let cost = v.research.iter().find(|x| x.id == id).map_or(item.cost, |x| x.cost);
                let more = item.effect.as_ref().map_or(Fx::ZERO, |e| self.effect_worth(v, e, days));
                if more <= cost * unit {
                    break;
                }
                science += cost;
                led += more;
            }
            let worth = led + self.theorize_worth(v, wanted + science - r.cost, days);
            let id = content().research.iter().find(|x| x.id == r.id).map_or("", |x| x.id.as_str());
            let c = choice(id, science, worth);
            if enough(&c) {
                out.push(c);
            }
        }
        out.sort_by_key(|c| c.days);
        out
    }

    /// Reads [`Self::choices`] for this look.
    pub(super) fn weigh_research(&mut self, v: &View) {
        self.choices = if self.by_return(v) && !self.opening(v) { self.choices(v) } else { Vec::new() };
    }

    /// Research worth its science is left (`by_return`), or the growth table's.
    pub(super) fn wants_research(&self, v: &View) -> bool {
        if self.by_return(v) {
            !self.choices.is_empty()
        } else {
            self.grow_focus(v).is_some()
        }
    }

    /// Whether one more lab's science would be used: by return, while the labs owned make less than
    /// what is wanted within half the days the run has left.
    pub(super) fn lab_wanted(&self, v: &View) -> bool {
        if !self.by_return(v) {
            return self.grow_focus(v).is_some();
        }
        made_a_day(v, "science") * days_left(v) / Fx::from_int(2) < self.science_wanted(v)
    }

    /// Science the items worth buying still ask for, past what is on hand.
    pub(super) fn science_wanted(&self, v: &View) -> Fx {
        let sum = self.choices.iter().fold(Fx::ZERO, |a, c| a + c.science);
        (sum + self.project_science(v) - amount(v, "science")).max(Fx::ZERO)
    }

    /// Science the table's project, the objective's and the first of the timeline's own paid for still owe
    /// (Artificial Cognition's opens the Cortex).
    pub(super) fn project_science(&self, v: &View) -> Fx {
        let first = self.first_project(v);
        let ours = |id: &str| {
            first == Some(id) || self.granting == Some(id) || matches!(&self.aim, Aim::Project(a) if a == id)
        };
        v.projects
            .iter()
            .filter(|x| ours(x.id) && x.unlocked && !x.completed)
            .fold(Fx::ZERO, |a, x| a + owed(x, "science"))
    }

    /// The item the run's credits are held for now (`by_return`): the best, while it returns well past
    /// its price; none late in a run.
    pub(super) fn saving_for(&self, v: &View) -> Option<Choice> {
        let c = self.choices.first().copied().filter(|_| !self.late)?;
        let unit = science_price(v);
        (c.worth.mul_int(100) >= (c.science * unit).mul_int(HOLD_AT)).then_some(c)
    }

    /// The cheap item (at most `cheap` science) the run buys before growing on, once it has launched
    /// (`by_return`): a blueprint, whose buildings the rest waits on.
    pub(super) fn cheap_first(&self, v: &View) -> Option<Fx> {
        let on = self.by_return(v) && !self.opening(v);
        let (_, cost) = self.next_research(v).filter(|_| on)?;
        (cost <= Fx::from_int(self.cheap)).then_some(cost)
    }

    /// Credits the science still lacking for the cheap item, else for [`Self::saving_for`]'s, costs.
    pub(super) fn research_credits(&self, v: &View) -> Fx {
        let cost = self.cheap_first(v).or_else(|| {
            let c = self.saving_for(v)?;
            v.research.iter().find(|r| r.id == c.id).map(|r| r.cost)
        });
        let short = cost.map_or(Fx::ZERO, |c| (c - amount(v, "science")).max(Fx::ZERO));
        if buyable(v, "science") {
            short * science_price(v)
        } else {
            Fx::ZERO
        }
    }

    /// The research the objective needs: a rank's Fund command's, then (once that is done)
    /// its axis's tool command's (245).
    pub(super) fn focus(&self, v: &View) -> Option<&'static str> {
        // The quest's building behind research (272: The Lunar Frontier's Proving Grounds behind its
        // Charter): that research.
        if let Aim::Build(id) = &self.aim {
            return building_research(v, id);
        }
        // `alert` (545): the Fund command that raises the alert level.
        if self.alerting.is_some() {
            let fund = roles::research_of(roles::fund(self.axis));
            if let Some(f) = fund.filter(|f| v.research.iter().any(|r| r.id == *f && researchable(r))) {
                return Some(f);
            }
        }
        // `by_return` (498): what returns most for its price.
        if self.by_return(v) {
            return self.choices.first().map(|c| c.id);
        }
        // `grow` (484): once the run ships, the table's growth research.
        if let Some(r) = self.grow_focus(v) {
            return Some(r);
        }
        // `theorems` (366; on since 367): the escalation research first, once open and once the
        // table's rows (the Dome's blueprints among them) are bought: ahead of those, the
        // Rationalist's runs lost the Dome and ran ~300 days shorter. No tier past `THEOREM_MAX`.
        let table_open = || cases::research().any(|x| v.research.iter().any(|r| r.id == x && researchable(r)));
        if self.theorems && Self::act2(v) && !table_open() {
            let tier = |id: &str| {
                v.research.iter().any(|r| r.id == id && researchable(r) && r.cost <= Fx::from_int(self.theorem_max))
            };
            if let Some(r) = roles::escalation_research().find(|id| tier(id)) {
                return Some(r);
            }
        }
        // The speculators' counters' research (310), once they are met and a good ships. (484: past
        // the engine's own, only once the table's rows are bought: Promote's, twice the price of the
        // Dome's blueprints, left most runs of timeline 2 without a Dome.)
        let engine = |r: &&'static str| Self::engine_research() == Some(*r);
        if let Some(r) = self.counter_research(v).filter(|r| engine(r) || !table_open()) {
            return Some(r);
        }
        if self.aim != Aim::Rank {
            return None;
        }
        let done = |id: &str| v.research.iter().any(|r| r.id == id && r.done);
        let fund = roles::research_of(roles::fund(self.axis));
        match fund {
            Some(f) if !done(f) => Some(f),
            _ => self.tool().and_then(roles::research_of).filter(|t| !done(t)).or(fund),
        }
    }

    /// The research to buy next, with its science: a cheap one (at most `cheap` science) first; then
    /// by return the focus alone (nothing when none returns its price), else the one the objective
    /// needs (the focus) while it is open, then the table's ([`cases::research`]), else the cheapest.
    pub(super) fn next_research(&self, v: &View) -> Option<(&'static str, Fx)> {
        let open = || v.research.iter().filter(|r| researchable(r));
        let cheapest = open().min_by_key(|r| r.cost)?;
        let focus = self.focus(v);
        let asked = open().find(|r| Some(r.id) == focus);
        let pick = if cheapest.cost <= Fx::from_int(self.cheap) {
            Some(cheapest)
        } else if self.by_return(v) {
            // (Before the first launch nothing is priced: only what the quest asks for.)
            asked
        } else {
            asked.or_else(|| open().find(|r| cases::research().any(|x| x == r.id))).or(Some(cheapest))
        };
        let r = pick?;
        content().research.iter().find(|x| x.id == r.id).map(|x| (x.id.as_str(), r.cost))
    }

    /// Credits the science short of the next research costs, when that is at most `cheap`
    /// science and a command buys science.
    pub(super) fn research_first(&self, v: &View) -> Option<Fx> {
        let short = self.next_research(v)?.1 - amount(v, "science");
        (short > Fx::ZERO && short <= Fx::from_int(self.cheap) && buyable(v, "science"))
            .then(|| short * science_price(v))
    }

    /// Buys the next research ([`Self::next_research`]) while it can; with `charter` (248: `hh-sim
    /// timelines --earth-tech`'s player; on by default since 272; strategy, not a rule),
    /// the Earth Tech maker's charter first while it shows and a science maker is owned,
    /// saving for it (before one, saving starves the science that pays for it).
    pub(super) fn research(&mut self, p: &mut Player, charter: bool) -> bool {
        let mut any = false;
        let (lab, wanted) = (roles::maker("science"), roles::earth_tech_charter());
        loop {
            let v = p.view();
            self.weigh_research(v);
            let labs = v.building(lab).is_some_and(|b| b.owned > 0);
            let first = if charter && labs {
                v.research.iter().find(|r| r.id == wanted && r.visible && !r.done).map(|r| (wanted, r.cost))
            } else {
                None
            };
            let pick = first.or_else(|| self.next_research(v)).filter(|(_, c)| amount(v, "science") >= *c);
            let Some((research, _)) = pick else { return any };
            if p.apply(&Action::Research { research: research.to_string() }).is_err() {
                return any;
            }
            // `one_view`: the next pick reads what this one bought.
            p.refresh();
            any = true;
        }
    }
}
