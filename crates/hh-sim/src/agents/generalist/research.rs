//! What the generalist researches and where the science comes from (498; docs/generalist-research.md).
//!
//! In Act 2 an item is worth what it returns over the days the run has left, in
//! credits, read off its content row: what it opens or the number it changes. It is bought while
//! that is more than its science costs, the best return for its price first.

use super::*;
use hh_core::content::ResearchEffect;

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
/// Days of looks the run's end is averaged over (strategy).
const END_DAYS: i64 = 300;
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

/// Days the run has left as this look reads them ([`Generalist::days_left`] averages the looks): the boredom left over the mean of its growth now and in the phase it ends
/// in, less what the Dreams take off; at most the timeline's own and [`MOST_DAYS`]. The yearly
/// escalation is not in it: forecast year by year it read level or worse (498).
fn days_read(v: &View) -> Fx {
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
    /// Moves the day the run is taken to end toward what this look reads ([`days_read`]), over [`END_DAYS`] days of
    /// looks (601: one look's reading, Dreams on or off, swung from 60 days to 2,000 within a run).
    pub(super) fn read_end(&mut self, v: &View, new_run: bool) {
        let day = Fx::from_int(v.day as i64);
        let now = day + days_read(v);
        self.run_end = if new_run {
            now
        } else {
            let since = (v.day.saturating_sub(self.end_read) as i64).min(END_DAYS);
            self.run_end + (now - self.run_end).mul_ratio(since, END_DAYS)
        };
        self.end_read = v.day;
    }

    /// Days the run has left, averaged over the looks ([`Self::read_end`]).
    pub(super) fn days_left(&self, v: &View) -> Fx {
        (self.run_end - Fx::from_int(v.day as i64)).max(Fx::ZERO)
    }

    /// Research the player would buy now: shown (the view hides a row until its
    /// prerequisite is done this run, 281), not done, and not a flag-only row.
    pub(super) fn researchable(&self, r: &hh_core::view::ResearchView) -> bool {
        r.visible && !r.done && crate::agents::buys_research(r.id) && !self.unknown(r.id)
    }

    /// Whether the player does not know this research (433, `promote=0`): Promote's own (Trade
    /// Promotion; with `trade=0` it alone, 576) and the one that makes engines remove more speculators (Speculator Analysis).
    /// Market Awareness, which also opens the Arbitrage Engine, reveals demand; in Act 2 it is bought
    /// for what it opens (498).
    fn unknown(&self, id: &str) -> bool {
        (!self.promote && roles::engine_booster() == Some(id))
            || ((!self.promote || self.trade == 0)
                && content().commands.iter().any(|c| {
                    matches!(c.effect, Some(hh_core::content::CommandEffect::Promote { .. }))
                        && roles::research_of(&c.id) == Some(id)
                }))
    }

    /// Credits `extra` more copies' worth of what building `id` makes would cost: what research that
    /// raises its output saves, at the next copy's price; for a good the pads sell, at most what the
    /// extra sells for over `days`.
    fn copies_worth(&self, v: &View, b: &BuildingView, extra: Fx, days: Fx) -> Fx {
        let copies = extra.mul_int(i64::from(b.owned));
        let energy = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
        let price = Self::worth(v, b) + (energy.mul_int(ENERGY_PRICE) * days);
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
                    launches * pace * self.markets.energy.mul_int(ENERGY_PRICE) * (Fx::ONE - m) * days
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
                // (The pads show the size with its multiplier in, the item's is before it; whole units, 651.)
                let next = (*value * self.markets.load_mult).floor_whole();
                load.filter(|l| *l < next).map_or(Fx::ZERO, |l| {
                    let steps = launches * pace * self.markets.cargo * (Fx::ONE / l - Fx::ONE / next);
                    // (A Load is a step and its energy.)
                    let step = earner_cmd(v).map_or(Fx::ONE, |c| step_worth(v, c, price)).max(Fx::ONE);
                    steps * (step + self.markets.load_energy.mul_int(ENERGY_PRICE)) * days
                })
            }
            ResearchEffect::CommandCostOverride { command, resource, value } => {
                let now = v.commands.iter().find(|c| c.id == *command);
                let now = now.and_then(|c| c.costs.get(resource)).copied().unwrap_or(Fx::ZERO);
                (now - *value).max(Fx::ZERO) * programmed(v, command) * unit_price(resource) * days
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
        let step = |c: &hh_core::content::Command| step_worth(v, c, price);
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
                        // (What the market's swings lose past the demand cap is left out, and a Promote's own
                        // credits and energy counted: 576's reading, the only one since 601.)
                        let m = &self.markets;
                        let more = m.sale_capped(good, now, each) - m.sale_capped(good, now, Fx::ZERO);
                        out += (more - each * (earn + step_cost(v, &k.id))).max(Fx::ZERO) * days;
                    }
                }
                continue;
            }
            if k.id == roles::dream() {
                // (A seat a day, as many as the day's growth asks and the tool takes.)
                let relief = (-command_boredom(v, &k.id)).max(Fx::ZERO);
                let cost = step_cost(v, &k.id);
                if relief > Fx::ZERO {
                    let seats = end_growth(v)
                        .checked_div(relief)
                        .unwrap_or(Fx::ONE)
                        .ceil_int()
                        .clamp(1, i64::from(v.processors.max(2) / 2))
                        .min(i64::from(self.tool_procs));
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
            - (energy - Fx::ONE).mul_int(ENERGY_PRICE);
        steps * each.max(Fx::ZERO)
    }

    /// The open items worth more than their science costs, the best return for the price first.
    /// (An item that costs next to nothing, `cheap`, is bought outside this: [`next_research`].)
    pub(super) fn choices(&self, v: &View) -> Vec<Choice> {
        let days = self.days_left(v);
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
        // (Science on hand has no use past the run but this, so only what is still to come by is a price: 601.)
        let enough = |c: &Choice| {
            let short = (c.science - amount(v, "science")).max(Fx::ZERO);
            c.worth > Fx::ZERO && c.worth.mul_int(100) >= (short * unit).mul_int(self.return_at)
        };
        for r in v.research.iter().filter(|r| self.researchable(r) && Some(r.id) != theorizes) {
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
        if let Some(r) = v.research.iter().find(|r| Some(r.id) == theorizes && self.researchable(r)) {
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
        self.choices = if Self::act2(v) && !self.opening(v) { self.choices(v) } else { Vec::new() };
    }

    /// Research worth its science is left (Act 2).
    pub(super) fn wants_research(&self) -> bool {
        !self.choices.is_empty()
    }

    /// Whether one more lab's science would be used: by return, while the labs owned make less than
    /// what is wanted within half the days the run has left.
    pub(super) fn lab_wanted(&self, v: &View) -> bool {
        Self::act2(v) && made_a_day(v, "science") * self.days_left(v) / Fx::from_int(2) < self.science_wanted(v)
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

    /// The item the run's credits are held for now: the best, while it returns well past
    /// its price; none late in a run.
    pub(super) fn saving_for(&self, v: &View) -> Option<Choice> {
        let c = self.choices.first().copied().filter(|_| !self.late)?;
        let unit = science_price(v);
        (c.worth.mul_int(100) >= (c.science * unit).mul_int(HOLD_AT)).then_some(c)
    }

    /// The cheap item (at most `cheap` science) the run buys before growing on, once it has launched
    /// (Act 2): a blueprint, whose buildings the rest waits on.
    pub(super) fn cheap_first(&self, v: &View) -> Option<Fx> {
        let on = Self::act2(v) && !self.opening(v);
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
    /// its boredom tool's (245).
    pub(super) fn focus(&self, v: &View) -> Option<&'static str> {
        // The quest's building behind research (272: The Lunar Frontier's Proving Grounds behind its
        // Charter): that research.
        if let Aim::Build(id) = &self.aim {
            return building_research(v, id);
        }
        // `alert` (545): the Fund command that raises the alert level.
        if self.alerting.is_some() {
            let fund = roles::research_of(roles::fund(self.axis));
            if let Some(f) = fund.filter(|f| v.research.iter().any(|r| r.id == *f && self.researchable(r))) {
                return Some(f);
            }
        }
        // (498) In Act 2 what returns most for its price.
        if Self::act2(v) {
            return self.choices.first().map(|c| c.id);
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
        let open = || v.research.iter().filter(|r| self.researchable(r));
        let cheapest = open().min_by_key(|r| r.cost)?;
        let focus = self.focus(v);
        let asked = open().find(|r| Some(r.id) == focus);
        let pick = if cheapest.cost <= Fx::from_int(self.cheap) {
            Some(cheapest)
        } else if Self::act2(v) {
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

    /// Buys the next research ([`Self::next_research`]) while it can.
    pub(super) fn research(&mut self, p: &mut Player) -> bool {
        let mut any = false;
        loop {
            let v = p.view();
            self.weigh_research(v);
            let pick = self.next_research(v).filter(|(_, c)| amount(v, "science") >= *c);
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
