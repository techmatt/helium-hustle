//! The planner's income model (docs/planner.md): what a set of buildings earns a day as
//! the author's programs spend the processor steps ([`Econ::flow`]). [`Econ::new`] reads
//! the config and the open commands once a look: each credit command as an earner (its
//! pay, energy and boredom a step), Promote and what launches do to demand, Fund's seats, the
//! boredom tool's step. [`Econ::flow_seated`] is the model's steady-state solve plus the
//! steps as they are spent. The decisions on top of it are `under.rs`'s.
//!
//! `Fx` and integers only; no building, command or research of content is named.

use std::collections::BTreeMap;

use hh_core::content::{content, CommandEffect, Requirement};
use hh_core::{Fx, Session, View};

use super::model::{Counts, Kind, Model, FUEL};
use super::under::NEVER;
use crate::agents::roles;

/// The steady state of a set of buildings as the author plays it.
#[derive(Debug, Clone, Default)]
pub struct Flow {
    /// Credits a day: launches and the filler, less fuel bought.
    pub credits: Fx,
    pub launch: Fx,
    /// What the buildings make a day net of what they use, before any export.
    pub made: Vec<Fx>,
    /// Ideology score a day from the Fund steps the credits and energy pay for (a rank
    /// goal's basket; a score sheds only across a retirement).
    pub score: Fx,
    /// Boredom a day the filler's steps add (Sell Cloud Compute's, from day 0 of every
    /// run: 191).
    pub bored: Fx,
    /// Processors seated on Fund.
    pub seats: i64,
}

/// The author's Fund program while a rank is the goal: the processors it seats (all but
/// one, up to its `fund_procs`), what a step costs, and the score left to gain (a step's
/// push counted as 1: the config's `fund_push` at baseline).
#[derive(Debug, Clone)]
pub(super) struct Fund {
    pub(super) seats: i64,
    pub(super) credits: Fx,
    pub(super) energy: Fx,
    pub(super) need: Fx,
}

/// What the flow reads from the config and the open commands.
pub(super) struct Econ {
    pub(super) credits: usize,
    pub(super) energy: usize,
    pub(super) science: usize,
    pub(super) fuel: usize,
    pub(super) load: Fx,
    pub(super) load_energy: Fx,
    pub(super) pad_cap: Fx,
    pub(super) fuel_per_pad: Fx,
    pub(super) cooldown: i64,
    /// Tradeable goods a pad may carry now: resource index and credits a unit at the
    /// expected demand, the first pad's good first.
    pub(super) goods: Vec<(usize, Fx)>,
    /// Goods a Promote command names (content): the research still to buy before the
    /// author's market program can run it (none: open now). A promoted good sells at
    /// `promoted` demand, and no faster than any good ([`Self::sell_rate`]).
    pub(super) promote: BTreeMap<usize, Vec<String>>,
    /// A promoted unit's credits over a plain one's, in hundredths.
    pub(super) lift: i64,
    /// Credits and energy a day the market program's processor takes.
    pub(super) market_cost: (Fx, Fx),
    /// Goods the goal's basket still asks for: not sold while it does.
    pub(super) reserved: Vec<usize>,
    /// The most of one good sold a day: past it, its launches hold its demand level under half
    /// its resting level.
    pub(super) sell_rate: Fx,
    /// What moves a demand level (the demand config): its daily drift, a Promote's share of the
    /// gap to 1, and what a launch takes off it. `demand` and `promoted` are levels no launch
    /// lowers; [`Econ::flow_seated`] takes off what the launches do.
    pub(super) drift: Fx,
    pub(super) promote_share: Fx,
    pub(super) launch_drop: Fx,
    /// Open buy commands by resource: credits and energy a unit.
    pub(super) buy: BTreeMap<usize, (Fx, Fx)>,
    /// Every credit command of content the strategy allows (197), most credits a step
    /// first: one that is open, or that a research or a building would open, with
    /// whatever its steps spend. A flow runs the ones its model and buildings can.
    pub(super) earners: Vec<Earner>,
    pub(super) fund: Option<Fund>,
    /// What a step of the author's boredom tool spends (Dream: energy and Helium-3), once
    /// the tool is open: each side processor is counted as running it every day. Without
    /// it a Humanist's Dream program took the energy the model had given the labs, and
    /// the Telescope waited on science to day 2,415.
    pub(super) tool: Vec<(usize, Fx)>,
}

/// A credit command as a line of income: its recipe, the credits a step nets, its energy
/// and boredom a step, and what else a step spends (made by buildings, never bought: a
/// bought input costs a step of its own and most of the pay).
#[derive(Debug, Clone)]
pub(super) struct Earner {
    pub(super) j: usize,
    pub(super) credits: Fx,
    pub(super) energy: Fx,
    pub(super) bored: Fx,
    pub(super) ins: Vec<(usize, Fx)>,
}

impl Econ {
    pub(super) fn new(
        s: &Session,
        v: &View,
        m: &Model,
        demand: i64,
        promoted: Option<i64>,
        allow: Option<&[String]>,
    ) -> Econ {
        let sp = s.rules.config.module("shipments").expect("shipments module");
        let dm = s.rules.config.module("demand").expect("demand module");
        let modifier = |k: &str| hh_core::modifiers::modifier(&s.rules, &s.state, k);
        let pad_cap = sp.fx("pad_cargo_capacity") * modifier("cargo_capacity_mult");
        // (317: with the act's factor, the engine's `shipments::act_pay_mult`: 310's Act 2 pay.)
        let pay = modifier("shipment_credit_mult") * hh_core::modules::shipments::act_pay_mult(&s.rules, &s.state);
        let d = Fx::ONE.mul_ratio(demand, 100);
        // A promoted good's expected demand, percent: where one Promote a day holds a level no
        // launch lowers (the resting level and 1, weighed by the drift and the Promote's share),
        // unless the `promoted` knob names one.
        let (drift, share) = (dm.fx("level_drift"), dm.fx("promote_gap_share"));
        let promoted = promoted
            .unwrap_or_else(|| {
                let held = (drift * dm.fx("rest_level") + share).checked_div(drift + share).unwrap_or(Fx::ONE);
                held.mul_int(100).floor_int()
            })
            .max(demand);
        let values = sp.fx_map("base_values");
        let goods =
            v.pad_goods.iter().filter_map(|g| values.get(g.as_str()).map(|x| (m.idx(g), *x * d * pay))).collect();
        let drop = Fx::ONE - dm.fx("launch_level_mult");
        let sell_rate = if drop > Fx::ZERO { pad_cap * drift / drop } else { Fx::from_int(NEVER) };
        let credits = m.idx("credits");
        let energy = m.idx("energy");
        let mut buy = BTreeMap::new();
        let mut earners = Vec::new();
        let mut load_energy = Fx::ZERO;
        for (j, r) in m.recipes.iter().enumerate() {
            let of = |list: &[(usize, Fx)], i: usize| list.iter().find(|x| x.0 == i).map_or(Fx::ZERO, |x| x.1);
            match r.kind {
                Kind::Ship if r.open => load_energy = of(&r.ins, energy),
                Kind::Ship => {}
                Kind::Command => {
                    let price = of(&r.ins, credits);
                    let earns = of(&r.outs, credits);
                    if earns > price && (r.open || r.needs.is_some() || r.gate.is_some()) {
                        let bored = content()
                            .commands
                            .iter()
                            .find(|c| c.id == r.id)
                            .map_or(Fx::ZERO, |c| hh_core::modules::programs::flat_boredom(&s.rules, &s.state, c))
                            .max(Fx::ZERO);
                        let ins: Vec<(usize, Fx)> = r
                            .ins
                            .iter()
                            .filter(|x| x.0 != energy && x.0 != credits && x.1 > Fx::ZERO)
                            .copied()
                            .collect();
                        // A command that spends nothing is always allowed: the steps'
                        // rest when nothing else may run.
                        let free = r.ins.is_empty();
                        if free || allow.is_none_or(|a| a.contains(&r.id)) {
                            earners.push(Earner { j, credits: earns - price, energy: of(&r.ins, energy), bored, ins });
                        }
                    } else if r.open && price > Fx::ZERO && r.ins.iter().all(|x| x.0 == energy || x.0 == credits) {
                        for &(i, out) in r.outs.iter().filter(|o| o.1 > Fx::ZERO) {
                            let each = (price / out, of(&r.ins, energy) / out);
                            let e = buy.entry(i).or_insert(each);
                            if each.0 < e.0 {
                                *e = each;
                            }
                        }
                    }
                }
                Kind::Building => {}
            }
        }
        earners.sort_by_key(|x| std::cmp::Reverse(x.credits));
        // Promote commands, each with the research between it and now: its own, and the
        // one that shows that (a research is visible once another is bought).
        let mut promote = BTreeMap::new();
        let mut market_cost = (Fx::ZERO, Fx::ZERO);
        let shown = |id: &str| v.research.iter().any(|r| r.id == id && r.visible && !r.done);
        for cmd in &content().commands {
            let Some(CommandEffect::Promote { good }) = &cmd.effect else { continue };
            let Some(g) = m.res.iter().position(|r| r == good) else { continue };
            let cost = |r: &str| cmd.costs.get(r).copied().unwrap_or(Fx::ZERO);
            market_cost = (cost("credits"), cost("energy"));
            if v.commands.iter().any(|c| c.id == cmd.id.as_str() && c.unlocked) {
                promote.insert(g, Vec::new());
            } else if let Requirement::Research { research } = &cmd.requires {
                if shown(research) {
                    promote.insert(g, vec![research.clone()]);
                } else if let Some(hh_core::content::Visibility::ResearchPurchased { research: first }) =
                    content().research.iter().find(|r| &r.id == research).map(|r| &r.visible_when)
                {
                    if shown(first) {
                        promote.insert(g, vec![first.clone(), research.clone()]);
                    }
                }
            }
        }
        Econ {
            credits,
            energy,
            science: m.idx("science"),
            fuel: m.idx(FUEL),
            load: hh_core::modules::shipments::load_amount(&s.rules, &s.state),
            load_energy,
            pad_cap,
            fuel_per_pad: sp.fx("fuel_per_pad"),
            cooldown: sp.int("launch_cooldown"),
            goods,
            promote,
            reserved: Vec::new(),
            lift: promoted * 100 / demand.max(1),
            market_cost,
            sell_rate,
            drift,
            promote_share: share,
            launch_drop: drop,
            buy,
            earners,
            fund: None,
            tool: Vec::new(),
        }
    }

    /// Energy a processor's step takes at the filler's rate (a quiet strategy's idle
    /// steps still load, buy fuel and build: a load's energy stands for them).
    pub(super) fn step_energy(&self, m: &Model, n: &Counts) -> Fx {
        self.earners.iter().find(|e| m.runs(e.j, n)).map_or(self.load_energy, |x| x.energy)
    }

    /// Energy a day the boredom tool's `side` processors take.
    pub(super) fn tool_energy(&self, side: i64) -> Fx {
        self.tool.iter().filter(|c| c.0 == self.energy).map(|c| c.1).sum::<Fx>().mul_int(side.max(0))
    }

    /// The steady state of buildings `n` with `side` processors off the main program.
    /// `funded`: Fund is seated, on as many processors (up to its `fund_procs`) as gain the
    /// most score a day: a seat the credits can't pay for is a step the filler would have
    /// earned with (191: with every spare processor seated, one Sell Cloud Compute
    /// processor paid for one Fund step a day however many Data Centers stood).
    pub(super) fn flow(&self, m: &Model, n: &Counts, side: i64, funded: bool, done: &[String]) -> Flow {
        let Some(f) = self.fund.as_ref().filter(|_| funded) else { return self.flow_seated(m, n, side, 0, done) };
        let mut best = self.flow_seated(m, n, side, 0, done);
        for seats in 1..=f.seats.max(0) {
            let fl = self.flow_seated(m, n, side, seats, done);
            if fl.seats < seats {
                break;
            }
            // A tie goes to more seats, as the author seats them: what a seat can't pay
            // for today it pays for from the credits on hand.
            if fl.score >= best.score {
                best = fl;
            }
        }
        best
    }

    /// [`Econ::flow`] with at most `most` processors seated on Fund.
    pub(super) fn flow_seated(&self, m: &Model, n: &Counts, side: i64, most: i64, done: &[String]) -> Flow {
        let mut nb = n.clone();
        for (j, r) in m.recipes.iter().enumerate() {
            if r.kind != Kind::Building {
                nb[j] = Fx::ZERO;
            }
        }
        let mut made = m.solve(&nb);
        // The boredom tool's steps run first: what they spend is gone before a building or
        // a pad sees it, and energy they leave short slows every building alike.
        let tool_energy = self.tool_energy(side);
        if tool_energy > Fx::ZERO {
            let (mut supply, mut demand) = (Fx::ZERO, Fx::ZERO);
            for (j, r) in m.recipes.iter().enumerate().filter(|(_, r)| r.kind == Kind::Building) {
                supply += r.outs.iter().filter(|o| o.0 == self.energy).map(|o| o.1).sum::<Fx>() * nb[j];
                demand += r.ins.iter().filter(|i| i.0 == self.energy).map(|i| i.1).sum::<Fx>() * nb[j];
            }
            let left = (supply - tool_energy).max(Fx::ZERO);
            if demand > left && demand > Fx::ZERO {
                for (i, x) in made.iter_mut().enumerate() {
                    if i != self.energy && *x > Fx::ZERO {
                        *x = *x * left / demand;
                    }
                }
            }
            made[self.energy] -= tool_energy;
        }
        for &(i, a) in self.tool.iter().filter(|c| c.0 != self.energy) {
            made[i] -= a.mul_int(side.max(0));
        }
        let procs = m.processors(&nb);
        let seats = self.fund.as_ref().map_or(0, |f| f.seats.min(most).min(procs - 1 - side).max(0));
        let mut steps = Fx::from_int((procs - side - seats).max(procs.min(1)));
        let mut energy = made[self.energy].max(Fx::ZERO);
        // Fund's steps run before the main program's: their energy comes first.
        let fund_energy = self.fund.as_ref().map_or(Fx::ZERO, |f| f.energy.mul_int(seats)).min(energy);
        energy -= fund_energy;
        let pads = m.recipe(roles::pad()).map_or(0, |j| nb[j].floor_int());
        // The author's market program promotes what the pads carry once a Promote is open
        // (or the chain's research opens it) and two processors are free: one is its.
        let promoted = |g: usize| self.promote.get(&g).is_some_and(|needs| needs.iter().all(|r| done.contains(r)));
        let market = pads > 0 && procs - seats - side >= 2 && self.goods.iter().any(|g| promoted(g.0));
        let mut market_spend = Fx::ZERO;
        if market {
            steps -= Fx::ONE;
            energy = (energy - self.market_cost.1).max(Fx::ZERO);
            market_spend = self.market_cost.0;
        }
        // (430) The main program runs a line once per processor a day, for its count in days:
        // a load or a propellant bought is still one run, but `launch_pads` holds the whole
        // tab for its day, every one of these processors' runs.
        let main_runs = steps;
        // A pad's most cargo a day: a full pad per return timer and a day (403: it loads only once
        // back, so this is an upper bound that assumes it fills in a day).
        let through = self.pad_cap.mul_ratio(1, self.cooldown + 1);
        let mut fuel_free = made[self.fuel].max(Fx::ZERO);
        let fuel_buy = self.buy.get(&self.fuel).copied();
        let (mut launch, mut spent) = (Fx::ZERO, Fx::ZERO);
        // What the buildings make that no pad carries off: the earners' inputs.
        let mut spare = made.clone();
        // The first pad carries the first good; each other pad the best good left.
        let mut goods: Vec<(usize, Fx, Fx)> = self
            .goods
            .iter()
            .filter(|g| g.0 != self.fuel && !self.reserved.contains(&g.0))
            .map(|g| {
                let value = if market && promoted(g.0) { g.1.mul_ratio(self.lift, 100) } else { g.1 };
                (g.0, value, self.sell_rate.min(through))
            })
            .collect();
        if goods.len() > 1 {
            goods[1..].sort_by_key(|g| std::cmp::Reverse(made[g.0].max(Fx::ZERO).min(g.2) * g.1));
        }
        for &(g, value, most) in goods.iter().take(pads.max(0) as usize) {
            let q = made[g].max(Fx::ZERO).min(most);
            if q <= Fx::ZERO || self.load <= Fx::ZERO || steps <= Fx::ZERO {
                continue;
            }
            let loads = q / self.load;
            let fuel = q * self.fuel_per_pad / self.pad_cap;
            let free = fuel.min(fuel_free);
            let (bought, price, buy_energy) = match fuel_buy {
                Some((price, en)) => (fuel - free, price, en),
                None => (Fx::ZERO, Fx::ZERO, Fx::ZERO),
            };
            // No fuel to buy: only what the free fuel launches.
            let part = if fuel_buy.is_none() && fuel > Fx::ZERO { free / fuel } else { Fx::ONE };
            let launches = if self.pad_cap > Fx::ZERO { q * part / self.pad_cap } else { Fx::ZERO };
            let all_steps = loads * part + bought + launches * main_runs;
            let all_energy = loads * part * self.load_energy + bought * buy_energy;
            // The author's program ships whatever the pads hold, worth its steps or not.
            if all_steps <= Fx::ZERO {
                continue;
            }
            let mut f = Fx::ONE.min(steps / all_steps);
            if all_energy > Fx::ZERO {
                f = f.min(energy / all_energy);
            }
            // What this many launches a day leave of the level (docs/rules/demand.md, *Closed
            // forms*: the level's pulls, launches' toward 0).
            let pull = self.drift + if market && promoted(g) { self.promote_share } else { Fx::ZERO };
            let push = launches * f * self.launch_drop;
            let left = if pull + push > Fx::ZERO { pull / (pull + push) } else { Fx::ONE };
            launch += q * part * value * left * f;
            spent += bought * price * f;
            steps -= all_steps * f;
            energy -= all_energy * f;
            fuel_free -= free * f;
            spare[g] -= q * part * f;
        }
        spare[self.fuel] = spare[self.fuel].min(fuel_free);
        // The rest on the credit commands that can run (open in this model, or gated on
        // buildings these counts hold), best first: each as far as the energy and what
        // the buildings make of its inputs go.
        let (mut filled, mut bored) = (Fx::ZERO, Fx::ZERO);
        for e in &self.earners {
            if !m.runs(e.j, &nb) {
                continue;
            }
            let mut k = if e.energy > Fx::ZERO { steps.min(energy / e.energy) } else { steps };
            for &(i, a) in &e.ins {
                k = k.min(spare[i].max(Fx::ZERO) / a);
            }
            if k > Fx::ZERO {
                filled += e.credits * k;
                bored += e.bored * k;
                steps -= k;
                energy -= e.energy * k;
                for &(i, a) in &e.ins {
                    spare[i] -= a * k;
                }
            }
        }
        let gross = launch - spent + filled - market_spend;
        let (mut credits, mut score) = (gross, Fx::ZERO);
        if let Some(f) = self.fund.as_ref().filter(|_| seats > 0) {
            let mut k = Fx::from_int(seats);
            if f.credits > Fx::ZERO {
                k = k.min(gross.max(Fx::ZERO) / f.credits);
            }
            if f.energy > Fx::ZERO {
                k = k.min(fund_energy / f.energy);
            }
            credits = gross - f.credits * k;
            score = k;
        }
        Flow { credits, launch, made, score, bored, seats }
    }
}
