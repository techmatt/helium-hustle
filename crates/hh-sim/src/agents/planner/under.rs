//! The planner under the author (189; docs/planner.md): the 188 flow model deciding what
//! the program author builds and researches, in place of the builder's weights, a plan's
//! build order and the fixed research order. Programs, pads, Dream, which projects are
//! funded, Fund's command and retirement stay the author's (Matt, 2026-11-30;
//! docs/rulings/sim-players.md); where they yield to it is listed in docs/planner.md.
//!
//! It runs no rollouts (197): the run's strategy ([`Strategy`], found offline:
//! docs/strategies.md) says which credit commands the spare steps may run, the export
//! line, when the goal is paid, and how patient growth is. The model works out the rest:
//! - **The goal** is read from content: the active quest's condition, the plan phase's
//!   side-by-side projects, the author's boredom tool. Each is walked back to what is
//!   unmet now ([`Brain::needs`]): a building, the research that opens it, the science
//!   that buys the research, the maker of the science; a basket to pay in for a project
//!   or a rank.
//! - **Critical-path steps** ([`Brain::critical`]), the needs taken in order, for a goal
//!   that fits the run: a step the goal can't move without is bought at once; a chain
//!   that cuts a basket's days by more than it takes to afford is bought (the strategy's
//!   `shortcuts`) when the goal's days plus `margin` no longer fit the run's days left, or
//!   when no growth chain pays back within `quick` days. A goal far out of the run's
//!   reach, or one the strategy is not paying yet (`pay_from`), asks for nothing.
//! - **Growth** fills the rest ([`Brain::growth`]): every chain the model proposes
//!   ([`Brain::candidates`]: buildings with their makers, research, and each credit
//!   command as a line with what its steps spend) is bought on the model
//!   ([`Brain::eval`]) and kept when the days to afford it and pay it back fit the
//!   strategy's `fit` percent of the run's days left and it nets its `margin` over its
//!   cost; the chain that nets the most by the run's end is followed
//!   ([`Brain::propose`]). No chain may take the energy spare below zero, or lower still
//!   where it is below already ([`Brain::energy_spare`]).
//!
//! The income of a set of buildings ([`Econ::flow`]) is the model's steady-state solve plus
//! the steps as the author's programs spend them: Fund's seats while a rank is the goal,
//! the market program's processor once a Promote is open, loads for what the pads sell
//! (each good at `demand`, a promoted good at `promoted`, neither faster than launch
//! saturation fades: Promote never offsets it, 191), fuel bought when none is made, the
//! rest on the credit commands the strategy allows, best first, as far as the energy and
//! what the buildings make of their inputs go.
//!
//! `Fx` and integers only. Its numbers are player strategy (knobs), not rules. The one
//! environment variable it reads (`PLANNER_DEBUG`) only prints.

use std::collections::BTreeMap;

use hh_core::content::{content, CommandEffect, Condition, Requirement};
use hh_core::{Fx, Session, View};

use super::model::{Counts, Kind, Model, FUEL, SCORE};
use super::{Item, Sim};
use crate::agents::author::Directives;
use crate::agents::strategy::Strategy;
use crate::agents::{amount, roles, Knobs};

pub const KNOBS: &[&str] = &["econ", "demand", "promoted", "feasible", "pause_idle", "promo", "late_power", "slow_makers", "line", "quick", "margin", "rank_run", "acts", "replan", "fit", "sci_buy"];

/// Days that stand for "never".
const NEVER: i64 = 100_000;
/// The longest run the days-left estimate looks ahead.
const FAR: i64 = 4000;
/// Days a price part's makers may take to cover it before a chain tries another maker.
const SLOW_DAYS: i64 = 30;

/// What the author should do next, as the planner sees it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Advice {
    /// The building to save for and buy.
    pub target: Option<String>,
    /// The research to buy (when its science is on hand, or bought: `buy_science`).
    pub research: Option<String>,
    pub buy_science: bool,
    /// A purchase is pending: projects leave its price (`hold`) alone.
    pub growing: bool,
    pub hold: BTreeMap<String, Fx>,
    /// Side-by-side projects out of this run's reach: the author funds the others alone.
    pub drop: Vec<String>,
    /// Buildings whose every product is unwanted now: paused, their energy the others'.
    /// Today only the labs, when no research or project asks for science
    /// ([`Brain::refine`]).
    pub pause: Vec<String>,
    /// The goal asks for science (a research on its critical path, a basket's science): a
    /// boredom tool that spends science (Theorize) waits.
    pub science_spoken: bool,
    pub note: String,
}

/// The export line of the run's strategy ([`Strategy`]: `export`, `export_first`): a good
/// a Promote command names is on the critical path (a pad, its maker, the research that
/// opens its Promote), ahead of the goal's baskets (`first`) or behind them and the plan's
/// projects (the boredom tool's needs come last either way).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub export: Option<String>,
    pub first: bool,
}

impl Policy {
    pub fn label(&self) -> String {
        match &self.export {
            Some(g) => format!("sell {g} promoted{}", if self.first { " first" } else { "" }),
            None => "no export line".to_string(),
        }
    }
}

/// What the planner offers at a look: the build slot's alternatives and the research slot.
#[derive(Debug, Clone)]
pub struct Offer {
    pub builds: Vec<Proposal>,
    pub research: Option<String>,
    /// The research is the head of the chain under way (its rest follows once bought).
    main_head: bool,
    rest: Vec<Item>,
    pub note: String,
}

/// One way to go on from here: the chain to buy (empty: buy nothing for now).
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub chain: Vec<Item>,
    /// Days to afford it plus days to pay it back (0 for a critical step).
    pub recoup: Fx,
    pub why: &'static str,
}

#[derive(Debug, Clone)]
pub struct Brain {
    /// Expected demand at launch, percent; and of a good the market program promotes.
    demand: i64,
    promoted: Option<i64>,
    /// The author's `promote` knob (191): at 0 no Promote is planned for, no export line
    /// proposed and none of Promote's research bought.
    promote: bool,
    /// Switches (knobs `feasible`, `pause_idle`, `promo`): no chain past the energy the panels
    /// make; idle makers paused; Promote's research bought when it shows.
    feasible: bool,
    pause_idle: bool,
    promo: bool,
    late_power: bool,
    slow_makers: bool,
    quick: i64,
    margin: i64,
    /// The first run that goes for the quest's ideology rank (the three-run arc: run 2).
    rank_run: u32,
    /// The last act whose quests it follows (Act 1: nothing of Act 2 is built for).
    acts: u32,
    replan: u64,
    /// Percent of the run's days left a growth chain's recoup must fit in.
    fit: i64,
    /// Percent over its cost a growth chain must net by the run's end (the strategy's
    /// `margin`).
    over: i64,
    /// Credits of Buy Science a research may cost before a lab is built for it instead.
    sci_buy: i64,
    /// The advice standing, when and at what state it was given.
    advice: Advice,
    at: Option<(u32, u64, String, u32, u32)>,
    /// The quest's own basket is far out of this run's reach (over twice its days left):
    /// the run then plays for the most paid in by its end, growth first (197).
    hopeless: bool,
    /// The credit command the spare steps should run now ([`Brain::filler`]).
    fill: Option<String>,
    /// The same among the commands that add no boredom, and whether credits still have
    /// a use (the strategy's `rest`).
    fill_quiet: Option<String>,
    owes_credits: bool,
    /// The run in which paying became due ahead of the strategy's `pay_from`: a project
    /// takes at most so much a day, and what is on hand and still coming in would no
    /// longer all go in over the days left.
    pay_due: Option<u32>,
    /// What the goal's basket still needs, for the note.
    goal_days: Fx,
    /// The model's credits a day at its last look ([`Brain::above_average`]).
    income: Fx,
    /// What the buildings make a day net of what they use, by resource, at its last look
    /// ([`Brain::made`]).
    made: BTreeMap<String, Fx>,
    /// Fund's seats as the model counts them at its last look, while a rank is its goal
    /// ([`Brain::fund_seats`]).
    seats: Option<i64>,
    /// The config's `land_cost_scaling`, read at each look ([`Brain::settle`]'s land hold).
    land_scale: Fx,
    left: Fx,
    dropped: Vec<String>,
    idle: Vec<String>,
    science_spoken: bool,
    /// The run's strategy (197: found offline, `agents/strategy.rs`; [`Brain::apply`]) and
    /// its export line.
    pub strat: Strategy,
    pub policy: Policy,
    /// A strategy held all career, for a read (`line`: 1 the first Promote's good ahead
    /// of the baskets, 2 behind them; 0: the engine's choice).
    line: i64,
    /// The rest of the chain being bought, after the piece the advice names: followed
    /// piece by piece while each is bought within `replan` days (a chain re-chosen at
    /// every piece flipped between making titanium and buying it).
    kept: Vec<Item>,
}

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
struct Fund {
    seats: i64,
    credits: Fx,
    energy: Fx,
    need: Fx,
}

/// What the flow reads from the config and the open commands.
struct Econ {
    credits: usize,
    energy: usize,
    science: usize,
    fuel: usize,
    load: Fx,
    load_energy: Fx,
    pad_cap: Fx,
    fuel_per_pad: Fx,
    cooldown: i64,
    /// Tradeable goods a pad may carry now: resource index and credits a unit at the
    /// expected demand, the first pad's good first.
    goods: Vec<(usize, Fx)>,
    /// Goods a Promote command names (content): the research still to buy before the
    /// author's market program can run it (none: open now). A promoted good sells at
    /// `promoted` demand; launch saturation caps it as it does any good (191).
    promote: BTreeMap<usize, Vec<String>>,
    /// A promoted unit's credits over a plain one's, in hundredths.
    lift: i64,
    /// Credits and energy a day the market program's processor takes.
    market_cost: (Fx, Fx),
    /// Goods the goal's basket still asks for: not sold while it does.
    reserved: Vec<usize>,
    /// The most of one good a day launch saturation lets through.
    sat_rate: Fx,
    /// Open buy commands by resource: credits and energy a unit.
    buy: BTreeMap<usize, (Fx, Fx)>,
    /// Every credit command of content the strategy allows (197), most credits a step
    /// first: one that is open, or that a research or a building would open, with
    /// whatever its steps spend. A flow runs the ones its model and buildings can.
    earners: Vec<Earner>,
    fund: Option<Fund>,
    /// What a step of the author's boredom tool spends (Dream: energy and Helium-3), once
    /// the tool is open: each side processor is counted as running it every day. Without
    /// it a Humanist's Dream program took the energy the model had given the labs, and
    /// the Telescope waited on science to day 2,415.
    tool: Vec<(usize, Fx)>,
}

/// A credit command as a line of income: its recipe, the credits a step nets, its energy
/// and boredom a step, and what else a step spends (made by buildings, never bought: a
/// bought input costs a step of its own and most of the pay).
#[derive(Debug, Clone)]
struct Earner {
    j: usize,
    credits: Fx,
    energy: Fx,
    bored: Fx,
    ins: Vec<(usize, Fx)>,
}

/// One look's context.
struct Cx<'a> {
    s: &'a Session,
    v: &'a View,
    m: Model,
    e: Econ,
    n0: Counts,
    st: Vec<Fx>,
    flow0: Flow,
    goal0: Flow,
    /// No chain may take the energy spare below zero (the `feasible` knob).
    feasible: bool,
    /// Power just before the piece that needs it (`late_power`), not at a chain's head.
    late_power: bool,
    /// Chains with another maker where a price part's makers are slow (`slow_makers`).
    slow_makers: bool,
    side: i64,
    left: Fx,
    /// Processors a line's chain may add (the strategy's `procs`).
    procs: usize,
    /// The boredom tool is off: no chain may hold one of the axes' tool buildings.
    no_tool: bool,
}

struct Eval {
    days: Fx,
    cost: Fx,
    /// The flow once the chain stands, with Fund seated: what a goal's basket is paid from.
    goal: Flow,
    /// Credits a day added while buying (Fund unseated), as a share of what the run earns
    /// over its days left: what growth weighs.
    gain: Fx,
}

/// Amounts to pay in: resource, amount left, the most a day.
type Basket = Vec<(String, Fx, Option<Fx>)>;

/// The critical path at a look ([`Brain::critical`]).
struct Critical {
    /// A step the goal can't move without.
    must: Option<Vec<Item>>,
    /// The chain that cuts the goal's days most, with the days cut.
    better: Option<(Vec<Item>, Fx)>,
    /// The research waiting on science.
    waiting: Option<String>,
}

/// What the goal asks for, walked back from content.
#[derive(Debug, Clone)]
enum Need {
    Build(String, u32),
    Research(String),
    /// A pad and something to put on it (the good, when the quest names one).
    Export(Option<String>),
    /// Something that makes the resource (what the author's boredom tool spends).
    Make(String),
    Basket(Basket),
    /// One of the plan phase's side-by-side projects, with what it still costs.
    Project(String, Basket),
}

impl Econ {
    fn new(s: &Session, v: &View, m: &Model, demand: i64, promoted: Option<i64>, allow: Option<&[String]>) -> Econ {
        let sp = s.rules.config.module("shipments").expect("shipments module");
        let dm = s.rules.config.module("demand").expect("demand module");
        let modifier = |k: &str| hh_core::modifiers::modifier(&s.rules, &s.state, k);
        let pad_cap = sp.fx("pad_cargo_capacity") * modifier("cargo_capacity_mult");
        let pay = modifier("shipment_credit_mult");
        let d = Fx::ONE.mul_ratio(demand, 100);
        // A promoted good's expected demand, percent: the config's background with its
        // whole lift (`base_demand × (1 + promote_lift)`: what Promote reaches with the
        // speculators and rivals countered), unless the `promoted` knob names one.
        let promoted = promoted.unwrap_or_else(|| (dm.fx("base_demand") * (Fx::ONE + dm.fx("promote_lift"))).mul_int(100).floor_int()).max(demand);
        let values = sp.fx_map("base_values");
        let goods = v.pad_goods.iter().filter_map(|g| values.get(g.as_str()).map(|x| (m.idx(g), *x * d * pay))).collect();
        let sat_mid = (dm.fx("saturation_min") + dm.fx("saturation_max")).mul_ratio(1, 2);
        let sat_rate = if sat_mid > Fx::ZERO { pad_cap * dm.fx("saturation_decay") / sat_mid } else { Fx::from_int(NEVER) };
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
                        let bored = content().commands.iter().find(|c| c.id == r.id).map_or(Fx::ZERO, |c| hh_core::modules::programs::flat_boredom(&s.rules, &s.state, c)).max(Fx::ZERO);
                        let ins: Vec<(usize, Fx)> = r.ins.iter().filter(|x| x.0 != energy && x.0 != credits && x.1 > Fx::ZERO).copied().collect();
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
                } else if let Some(hh_core::content::Visibility::ResearchPurchased { research: first }) = content().research.iter().find(|r| &r.id == research).map(|r| &r.visible_when) {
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
            sat_rate,
            buy,
            earners,
            fund: None,
            tool: Vec::new(),
        }
    }

    /// Energy a processor's step takes at the filler's rate (a quiet strategy's idle
    /// steps still load, buy fuel and build: a load's energy stands for them).
    fn step_energy(&self, m: &Model, n: &Counts) -> Fx {
        self.earners.iter().find(|e| m.runs(e.j, n)).map_or(self.load_energy, |x| x.energy)
    }

    /// Energy a day the boredom tool's `side` processors take.
    fn tool_energy(&self, side: i64) -> Fx {
        self.tool.iter().filter(|c| c.0 == self.energy).map(|c| c.1).sum::<Fx>().mul_int(side.max(0))
    }

    /// The steady state of buildings `n` with `side` processors off the main program.
    /// `funded`: Fund is seated, on as many processors (up to its `fund_procs`) as gain the
    /// most score a day: a seat the credits can't pay for is a step the filler would have
    /// earned with (191: with every spare processor seated, one Sell Cloud Compute
    /// processor paid for one Fund step a day however many Data Centers stood).
    fn flow(&self, m: &Model, n: &Counts, side: i64, funded: bool, done: &[String]) -> Flow {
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
    fn flow_seated(&self, m: &Model, n: &Counts, side: i64, most: i64, done: &[String]) -> Flow {
        let mut nb = n.clone();
        for (j, r) in m.recipes.iter().enumerate() {
            if r.kind != Kind::Building {
                nb[j] = Fx::ZERO;
            }
        }
        let (mut made, _) = m.solve(&nb, None);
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
                (g.0, value, self.sat_rate.min(through))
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
            let all_steps = loads * part + bought;
            let all_energy = loads * part * self.load_energy + bought * buy_energy;
            // The author's program ships whatever the pads hold, worth its steps or not.
            if all_steps <= Fx::ZERO {
                continue;
            }
            let mut f = Fx::ONE.min(steps / all_steps);
            if all_energy > Fx::ZERO {
                f = f.min(energy / all_energy);
            }
            launch += q * part * value * f;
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

impl Brain {
    /// The planner, when the author's `econ` knob asks for it.
    pub fn new(k: &Knobs) -> Option<Brain> {
        (k.get("econ", 0) != 0).then(|| Brain {
            // 45: what an unpromoted Helium-3 launch paid on rules 62 (the reference
            // opening's ten launches, seed 100: 0.44 of base value).
            demand: k.get("demand", 45).clamp(1, 100),
            promoted: Some(k.get("promoted", 0)).filter(|x| *x > 0).map(|x| x.clamp(1, 200)),
            promote: k.get("promote", 1) != 0,
            feasible: k.get("feasible", 1) != 0,
            pause_idle: k.get("pause_idle", 1) != 0,
            promo: k.get("promo", 1) != 0,
            late_power: k.get("late_power", 1) != 0,
            slow_makers: k.get("slow_makers", 1) != 0,
            quick: k.get("quick", 250).max(0),
            margin: k.get("margin", 250).max(0),
            rank_run: k.get("rank_run", 2).max(1) as u32,
            acts: k.get("acts", 1).max(1) as u32,
            replan: k.get("replan", 30).max(1) as u64,
            fit: k.get("fit", 70).clamp(1, 100),
            over: 0,
            sci_buy: k.get("sci_buy", 350).max(0),
            advice: Advice::default(),
            at: None,
            hopeless: false,
            fill: None,
            fill_quiet: None,
            owes_credits: true,
            pay_due: None,
            goal_days: Fx::ZERO,
            income: Fx::ZERO,
            made: BTreeMap::new(),
            seats: None,
            land_scale: Fx::ONE,
            left: Fx::ZERO,
            dropped: Vec::new(),
            idle: Vec::new(),
            science_spoken: false,
            strat: Strategy::default(),
            policy: Policy::default(),
            line: k.get("line", 0),
            kept: Vec::new(),
        })
    }

    pub fn advice(&self) -> &Advice {
        &self.advice
    }

    /// The most processors Fund is worth seating now, by the model (at least one: credits
    /// on hand pay for steps the day's income doesn't). No limit while no rank is the
    /// model's goal: the author's own count stands.
    pub fn fund_seats(&self) -> u32 {
        self.seats.map_or(u32::MAX, |s| s.clamp(1, i64::from(u32::MAX)) as u32)
    }

    /// Takes `strat` as the run's strategy from this look on (197: the player's part of
    /// search-then-play; nothing here is rolled out).
    /// Returns whether it changed.
    pub fn apply(&mut self, strat: &Strategy) -> bool {
        if *strat == self.strat {
            return false;
        }
        self.strat = strat.clone();
        self.policy = Policy { export: strat.export.clone().filter(|_| self.promote), first: strat.export_first };
        self.fit = i64::from(strat.fit).clamp(1, 100);
        self.over = i64::from(strat.margin).clamp(0, 1000);
        self.kept.clear();
        self.at = None;
        true
    }

    /// Whether the run has reached the day its strategy starts paying its goal in
    /// (`pay_from` percent of its expected days: the days gone plus the days boredom
    /// leaves it by the model at its last look). Before that day nothing is paid into a
    /// project, Fund is not seated, and the goal counts as out of reach: the run grows.
    /// Paying also starts, for the rest of the run, on the day waiting longer would leave
    /// something unpaid at the run's end ([`Brain::pay_due`]).
    pub fn paying(&self, v: &View) -> bool {
        let total = v.day as i64 + self.left.floor_int().max(0);
        self.strat.pay_from == 0 || self.pay_due == Some(v.run) || (total > 0 && (v.day as i64) * 100 >= i64::from(self.strat.pay_from) * total)
    }

    /// What the buildings make of `res` a day, net of what they use, by the model at its
    /// last look.
    pub fn made(&self, res: &str) -> Fx {
        self.made.get(res).copied().unwrap_or(Fx::ZERO)
    }

    /// The credit command the spare steps should run, as of the last look's model: the
    /// best the strategy allows whose inputs the buildings cover (none: the steps rest).
    pub fn filler(&self) -> Option<&str> {
        self.fill.as_deref()
    }

    /// The research between now and a good's Promote (content): its own, after the one
    /// that shows it.
    fn promote_path(good: &str) -> Vec<String> {
        let c = content();
        let Some(Requirement::Research { research }) = c.commands.iter().find(|x| matches!(&x.effect, Some(CommandEffect::Promote { good: g }) if g == good)).map(|x| &x.requires) else { return Vec::new() };
        let mut path = Vec::new();
        if let Some(hh_core::content::Visibility::ResearchPurchased { research: first }) = c.research.iter().find(|r| &r.id == research).map(|r| &r.visible_when) {
            path.push(first.clone());
        }
        path.push(research.clone());
        path
    }

    /// Whether the run earns more a day now, by the model, than it has averaged so far:
    /// such a run is not stale, whatever it last bought (a promoted export line pays
    /// three times the run's average and buys nothing more at the energy wall).
    pub fn above_average(&self, v: &View) -> bool {
        v.day > 0 && self.income.mul_int(v.day as i64) > v.run_stats.credits_earned
    }

    /// Whether it plays past Act 1 (`acts`): if not, the author's later-act hand
    /// (`agents/arc.rs`: Experiment Labs and the rest) stays out of its run.
    pub fn later_acts(&self) -> bool {
        self.acts > 1
    }

    fn sig(v: &View) -> (u32, u64, String, u32, u32) {
        let quest = v.quest.as_ref().map_or(String::new(), |q| q.id.to_string());
        let built: u32 = v.buildings.iter().map(|b| b.owned).sum();
        let done = v.research.iter().filter(|r| r.done).count() as u32;
        (v.run, v.day, quest, built, done)
    }

    /// Whether the standing advice needs another look: a new run or quest, something
    /// bought, or `replan` days gone.
    pub fn stale(&self, v: &View) -> bool {
        let now = Self::sig(v);
        match &self.at {
            Some(at) => at.0 != now.0 || at.2 != now.2 || at.3 != now.3 || at.4 != now.4 || now.1.saturating_sub(at.1) >= self.replan,
            None => true,
        }
    }

    /// Days until boredom ends the run: its growth rate now scaled by the config's phases
    /// (none before Burnout has fired: from the day it does, the second phase's first),
    /// plus `extra` a day from the commands the steps run (191: a command's boredom
    /// counts from day 0 of every run).
    fn days_left(s: &Session, v: &View, extra: Fx) -> Fx {
        Self::days_left_capped(s, v, extra, Fx::ZERO)
    }

    /// [`Brain::days_left`] with `cap_add` more boredom cap (a chain's Recreation Domes).
    fn days_left_capped(s: &Session, v: &View, extra: Fx, cap_add: Fx) -> Fx {
        let bm = s.rules.config.module("boredom").expect("boredom module");
        let (days, rates) = (bm.int_list("phase_days"), bm.fx_list("phase_rates"));
        let phase = |d: i64| days.iter().rposition(|&x| x <= d).and_then(|i| rates.get(i)).copied().unwrap_or(Fx::ONE);
        let now = phase(v.day as i64);
        let started = hh_core::modules::boredom::started(&s.state);
        let burnout = days.get(1).copied().unwrap_or(0);
        // The view's rate is the last day's: none at a run's first look.
        let scale = if started && v.day > 0 && now > Fx::ZERO && v.boredom.rate > Fx::ZERO { v.boredom.rate / now } else { Fx::ONE };
        let mut b = v.boredom.amount;
        let mut d = v.day as i64;
        let step = 10;
        while b < v.boredom.cap + cap_add && d - (v.day as i64) < FAR {
            let growth = if started || d >= burnout { phase(d) * scale } else { Fx::ZERO };
            b += (growth + extra) * Fx::from_int(step);
            d += step;
        }
        Fx::from_int(d - v.day as i64)
    }

    fn cx<'a>(&self, s: &'a Session, v: &'a View, dir: &Directives, side: i64) -> Cx<'a> {
        let m = Model::build(s, v, None, None);
        let mut e = Econ::new(s, v, &m, self.demand, self.promoted, self.strat.earn.as_deref());
        if !self.promote {
            e.promote.clear();
        }
        e.fund = self.fund(s, v, dir);
        if !self.paying(v) {
            if let Some(f) = &mut e.fund {
                f.seats = 0;
            }
        }
        e.tool = dir
            .tool_command()
            .and_then(|id| v.commands.iter().find(|c| c.id == id && c.unlocked))
            .map(|c| c.costs.iter().filter_map(|(res, x)| m.res.iter().position(|r| r == res).map(|i| (i, *x))).collect())
            .unwrap_or_default();
        let n0: Counts = m
            .recipes
            .iter()
            .map(|r| match r.kind {
                Kind::Building => v.buildings.iter().find(|b| b.id == r.id.as_str()).map_or(Fx::ZERO, |b| Fx::from_int(i64::from(b.owned))),
                _ => Fx::ZERO,
            })
            .collect();
        let st: Vec<Fx> = m.res.iter().map(|id| if id.starts_with('~') { Fx::ZERO } else { amount(v, id) }).collect();
        let flow0 = e.flow(&m, &n0, side, false, &[]);
        let goal0 = e.flow(&m, &n0, side, true, &[]);
        let left = Self::days_left(s, v, flow0.bored);
        Cx { s, v, m, e, n0, st, flow0, goal0, feasible: self.feasible, late_power: self.late_power, slow_makers: self.slow_makers, side, left, procs: self.strat.procs.min(4) as usize, no_tool: dir.no_tool }
    }

    /// Pays for `item` on the model: the days waited and its cost in credits (inputs
    /// bought at their command's price, stock used at its export value). None when a
    /// part of its price can be neither bought nor made.
    fn pay(cx: &Cx, sim: &mut Sim, item: &Item, fl: &Flow) -> Option<(Fx, Fx)> {
        let cost = sim.cost(item);
        if cost.is_empty() || sim.over_cap(&cost).is_some() {
            return None;
        }
        let e = &cx.e;
        // The wait: each part made faster than the credits to buy it come in is waited
        // for, the rest bought; then the credits for it all.
        let (mut cr, mut wait) = (Fx::ZERO, Fx::ZERO);
        let mut bought: Vec<usize> = Vec::new();
        for &(i, x) in &cost {
            if i == e.credits {
                cr += x;
                continue;
            }
            let missing = (x - sim.st[i].max(Fx::ZERO)).max(Fx::ZERO);
            if missing <= Fx::ZERO {
                continue;
            }
            let rate = fl.made[i];
            match e.buy.get(&i) {
                Some((price, _)) if rate > Fx::ZERO && (fl.credits <= Fx::ZERO || missing / rate <= missing * *price / fl.credits) => wait = wait.max(missing / rate),
                Some((price, _)) => {
                    cr += missing * *price;
                    bought.push(i);
                }
                None if rate > Fx::ZERO => wait = wait.max(missing / rate),
                None => return None,
            }
        }
        let short = (cr - sim.st[e.credits].max(Fx::ZERO)).max(Fx::ZERO);
        if short > Fx::ZERO {
            if fl.credits <= Fx::ZERO {
                return None;
            }
            wait = wait.max(short / fl.credits);
        }
        // What is made over the wait piles up (to its cap) for the pieces after this one.
        if wait > Fx::ZERO {
            for i in 0..sim.st.len() {
                let rate = if i == e.credits { fl.credits } else { fl.made[i] };
                if rate > Fx::ZERO && !cx.m.res[i].starts_with('~') {
                    let x = sim.st[i] + rate * wait;
                    sim.st[i] = sim.caps[i].map_or(x, |c| x.min(c.max(sim.st[i])));
                }
            }
        }
        // Stock used counts at its export value.
        let mut eq = Fx::ZERO;
        for &(i, x) in &cost {
            if i == e.credits {
                continue;
            }
            let used = if bought.contains(&i) { sim.st[i].max(Fx::ZERO).min(x) } else { x };
            eq += used * e.goods.iter().find(|g| g.0 == i).map_or(Fx::ZERO, |g| g.1);
            sim.st[i] = (sim.st[i] - used).max(Fx::ZERO);
        }
        sim.st[e.credits] = (sim.st[e.credits] - cr).max(Fx::ZERO);
        sim.take(item);
        Some((wait, cr + eq))
    }

    /// Energy a day the buildings `n` make less what they, the processors' steps (at the
    /// filler's energy) and the boredom tool's side processors would use running in full. Below zero the engine starves
    /// whole buildings in its own order (the labs first, in one read), where the model's
    /// solve slows them all alike: so no chain may take it lower ([`Brain::eval`]).
    fn energy_spare(cx: &Cx, n: &Counts) -> Fx {
        let e = cx.e.energy;
        let mut spare = Fx::ZERO;
        for (j, r) in cx.m.recipes.iter().enumerate().filter(|(_, r)| r.kind == Kind::Building) {
            spare += r.outs.iter().filter(|o| o.0 == e).map(|o| o.1).sum::<Fx>() * n[j];
            spare -= r.ins.iter().filter(|i| i.0 == e).map(|i| i.1).sum::<Fx>() * n[j];
        }
        spare - cx.e.step_energy(&cx.m, n).mul_int(cx.m.processors(n)) - cx.e.tool_energy(cx.side)
    }

    /// A chain bought in order on the model: the days to afford it, its cost, and the
    /// flow once it stands.
    fn eval(cx: &Cx, chain: &[Item]) -> Option<Eval> {
        Self::eval_why(cx, chain).ok()
    }

    /// [`Brain::eval`], or why the chain can't be bought (for `PLANNER_DEBUG`).
    fn eval_why(cx: &Cx, chain: &[Item]) -> Result<Eval, String> {
        let mut sim = Sim::new(cx.s, cx.v, &cx.m, &cx.st);
        sim.n = cx.n0.clone();
        let mut fl = cx.flow0.clone();
        let (mut days, mut cost) = (Fx::ZERO, Fx::ZERO);
        let mut done: Vec<String> = Vec::new();
        for it in chain {
            let (d, c) = Self::pay(cx, &mut sim, it, &fl).ok_or_else(|| {
                let parts: Vec<String> = sim.cost(it).iter().map(|&(i, x)| format!("{} {} (held {}, cap {:?}, made {}/100 a day)", cx.m.res[i], x.floor_int(), sim.st[i].floor_int(), sim.caps[i].map(Fx::floor_int), fl.made[i].mul_int(100).floor_int())).collect();
                format!("no way to pay for {}: {}; credits {}/100 a day", it.id(), parts.join(", "), fl.credits.mul_int(100).floor_int())
            })?;
            days += d;
            cost += c;
            if let Item::Research(id) = it {
                done.push(id.clone());
            }
            fl = cx.e.flow(&sim.m, &sim.n, cx.side, false, &done);
        }
        if cx.feasible && Self::energy_spare(cx, &sim.n) < Self::energy_spare(cx, &cx.n0).min(Fx::ZERO) {
            return Err(format!("energy spare {} after it, {} now", Self::energy_spare(cx, &sim.n).floor_int(), Self::energy_spare(cx, &cx.n0).floor_int()));
        }
        let goal = cx.e.flow(&sim.m, &sim.n, cx.side, true, &done);
        // The gain a day, over the run's days left as they stand: a chain whose steps add
        // boredom (a Data Center's Sell Cloud Compute, 191) shortens the run, and what the
        // run then earns in all is what counts.
        // So does a chain that raises boredom's cap (197): it lengthens the run.
        let cap_add: Fx = match cx.m.res.iter().position(|r| r == "boredom") {
            Some(b) => cx.m.recipes.iter().enumerate().map(|(j, r)| r.stores.iter().filter(|x| x.0 == b).map(|x| x.1).sum::<Fx>() * (sim.n[j] - cx.n0[j]).max(Fx::ZERO)).sum(),
            None => Fx::ZERO,
        };
        let gain = if (fl.bored == cx.flow0.bored && cap_add <= Fx::ZERO) || cx.left <= Fx::ZERO {
            fl.credits - cx.flow0.credits
        } else {
            (fl.credits * Self::days_left_capped(cx.s, cx.v, fl.bored, cap_add) - cx.flow0.credits * cx.left) / cx.left
        };
        Ok(Eval { days, cost, goal, gain })
    }

    /// The buildable building that makes the most of resource `i` for its price.
    fn maker(cx: &Cx, i: usize) -> Option<String> {
        cx.m.recipes
            .iter()
            .filter(|r| r.kind == Kind::Building && (r.open || r.needs.is_some()))
            .filter_map(|r| r.outs.iter().find(|o| o.0 == i && o.1 > Fx::ZERO).map(|o| (o.1, r)))
            .max_by_key(|(out, r)| {
                let price = cx.v.buildings.iter().find(|b| b.id == r.id.as_str()).map_or(Fx::ONE, |b| b.cost.values().copied().sum::<Fx>().max(Fx::ONE));
                *out * Fx::from_int(1000) / price
            })
            .map(|(_, r)| r.id.clone())
    }

    /// `picks` with the makers of what they would run short of (a flow over-asked, or a
    /// price part nothing makes and no command buys; `make` 1: or a command buys but a
    /// maker can be built now; `make` 2: or its makers are slow), then in buying order: makers first,
    /// each building's research before it, storage before a price past its cap, power
    /// just before the piece that needs it ([`Brain::order`]).
    fn chain(cx: &Cx, mut picks: Vec<String>, make: u8) -> Vec<Item> {
        for _ in 0..10 {
            let mut n = cx.n0.clone();
            for id in &picks {
                if let Some(j) = cx.m.recipe(id) {
                    n[j] += Fx::ONE;
                }
            }
            // What stands, not what is on hand: a full battery hid an energy shortfall.
            let none = vec![Fx::ZERO; cx.st.len()];
            let (rates, _) = cx.m.solve(&n, None);
            let mut short = cx.m.shortest(&n, &none);
            // Energy for the steps too (the filler's, a step).
            let step_energy = cx.e.step_energy(&cx.m, &n).mul_int(cx.m.processors(&n));
            if short.is_none() && rates[cx.e.energy] < step_energy {
                short = Some(cx.e.energy);
            }
            // Fuel for what the pads would launch: made, not bought.
            if make > 0 && short.is_none() && cx.m.recipe(roles::pad()).is_some_and(|j| n[j] > Fx::ZERO) {
                let sold: Fx = cx.e.goods.iter().filter(|g| g.0 != cx.e.fuel).map(|g| rates[g.0].max(Fx::ZERO).min(cx.e.sat_rate)).sum();
                if rates[cx.e.fuel] < sold * cx.e.fuel_per_pad / cx.e.pad_cap {
                    short = Some(cx.e.fuel);
                }
            }
            // What the spare steps' command spends, for every processor that would run
            // it (197): made, as a building's inputs are.
            if make > 0 && short.is_none() {
                let steps = Fx::from_int(cx.m.processors(&n) - cx.side);
                if let Some(e) = cx.e.earners.iter().find(|e| cx.m.runs(e.j, &n)) {
                    short = e.ins.iter().find(|x| rates[x.0] < x.1 * steps).map(|x| x.0);
                }
            }
            // A price part nothing makes: its maker, when no command buys it; with `make`,
            // also when one does and the maker can be built now (behind research, the part
            // is bought: the first panel's titanium).
            let mut mk = short.and_then(|i| Self::maker(cx, i));
            if short.is_none() {
                'parts: for id in &picks {
                    let Some(bv) = cx.v.buildings.iter().find(|b| b.id == id.as_str()) else { continue };
                    for (res, x) in &bv.cost {
                        let i = cx.m.idx(res);
                        // Made already: enough, unless (`make` 2) what is made takes
                        // over `SLOW_DAYS` to cover the part (one Smelter's titanium for
                        // a chain of panels): then another maker.
                        let short = *x - cx.st[i];
                        let slow = make > 1 && rates[i] > Fx::ZERO && short / rates[i] > Fx::from_int(SLOW_DAYS);
                        if short <= Fx::ZERO || cx.m.stock_only[i] || (rates[i] > Fx::ZERO && !slow) {
                            continue;
                        }
                        let bridged = cx.e.buy.contains_key(&i);
                        let Some(m) = Self::maker(cx, i) else { continue };
                        let open = cx.m.recipe(&m).is_some_and(|j| cx.m.recipes[j].open);
                        if !bridged || (make > 0 && open) {
                            mk = Some(m);
                            break 'parts;
                        }
                    }
                }
            }
            let Some(mk) = mk else { break };
            picks.push(mk);
        }
        Self::order(cx, &picks)
    }

    fn order(cx: &Cx, picks: &[String]) -> Vec<Item> {
        let mut out: Vec<Item> = Vec::new();
        let mut sim = Sim::new(cx.s, cx.v, &cx.m, &cx.st);
        sim.n = cx.n0.clone();
        // One piece: its research, storage for a price past its cap, then itself.
        let emit = |id: &String, sim: &mut Sim, out: &mut Vec<Item>| {
            if let Some(r) = cx.m.recipe(id).and_then(|j| cx.m.recipes[j].needs.clone()) {
                // The building that shows the research comes before it.
                if let Some(j) = cx.m.reveal.get(&r).filter(|b| !picks.contains(b)).and_then(|b| cx.m.recipe(b)).filter(|&j| sim.n[j] <= Fx::ZERO) {
                    // (With its own research first, where it is still locked.)
                    if let Some(first) = cx.m.recipes[j].needs.clone().map(Item::Research).filter(|it| !out.contains(it)) {
                        sim.take(&first);
                        out.push(first);
                    }
                    let it = Item::Build(cx.m.recipes[j].id.clone());
                    sim.take(&it);
                    out.push(it);
                }
                let it = Item::Research(r);
                if !out.contains(&it) {
                    sim.take(&it);
                    out.push(it);
                }
            }
            for _ in 0..3 {
                let cost = sim.cost(&Item::Build(id.clone()));
                let Some(i) = sim.over_cap(&cost) else { break };
                let Some(store) = cx.m.recipes.iter().find(|r| r.kind == Kind::Building && r.open && r.stores.iter().any(|x| x.0 == i)) else { break };
                let it = Item::Build(store.id.clone());
                sim.take(&it);
                out.push(it);
            }
            let it = Item::Build(id.clone());
            sim.take(&it);
            out.push(it);
        };
        // Power comes just before the piece that would take the energy spare below zero,
        // not at the chain's head: a third Solar Panel bought (its titanium too) before
        // the Blueprints that open the Smelter cost a first run a hundred days.
        let makes_energy = |id: &String| cx.m.recipe(id).is_some_and(|j| cx.m.recipes[j].outs.iter().any(|o| o.0 == cx.e.energy && o.1 > Fx::ZERO));
        let makes_energy = |id: &String| cx.late_power && makes_energy(id);
        let mut power: Vec<&String> = picks.iter().filter(|id| makes_energy(id)).collect();
        for id in picks.iter().rev().filter(|id| !makes_energy(id)) {
            while !power.is_empty() {
                let mut n = sim.n.clone();
                if let Some(j) = cx.m.recipe(id) {
                    n[j] += Fx::ONE;
                }
                if Self::energy_spare(cx, &n) >= Fx::ZERO {
                    break;
                }
                if let Some(p) = power.pop() {
                    emit(p, &mut sim, &mut out);
                }
            }
            emit(id, &mut sim, &mut out);
        }
        for p in power {
            emit(p, &mut sim, &mut out);
        }
        // A research not shown yet, and what it opens, come after the first copy of the
        // building that shows it (where the chain buys that building at all).
        for (r, b) in &cx.m.reveal {
            let Some(at) = out.iter().position(|x| matches!(x, Item::Build(id) if id == b)) else { continue };
            if cx.m.recipe(b).is_some_and(|j| cx.n0[j] > Fx::ZERO) {
                continue;
            }
            let waits = |x: &Item| match x {
                Item::Research(id) => id == r,
                Item::Build(id) => cx.m.recipe(id).is_some_and(|j| cx.m.recipes[j].needs.as_ref() == Some(r)),
            };
            let moved: Vec<Item> = out[..at].iter().filter(|x| waits(x)).cloned().collect();
            if moved.is_empty() {
                continue;
            }
            let mut next: Vec<Item> = out[..at].iter().filter(|x| !waits(x)).cloned().collect();
            next.push(out[at].clone());
            next.extend(moved);
            next.extend(out[at + 1..].iter().cloned());
            out = next;
        }
        out
    }

    /// The author's Fund program as the flow counts it: only while the quest asks for a
    /// rank and this run goes for it (`rank_run`).
    fn fund(&self, s: &Session, v: &View, dir: &Directives) -> Option<Fund> {
        let c = content();
        let e = v.quest.as_ref().and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id))?;
        let rank = match &e.condition {
            Condition::IdeologyRankAny { rank } | Condition::IdeologyRank { rank, .. } => *rank,
            _ => return None,
        };
        if v.run < self.rank_run {
            return None;
        }
        let axis = dir.axis.as_deref().or(dir.commit.as_deref())?;
        let cmd = c.commands.iter().find(|x| matches!(&x.effect, Some(CommandEffect::Fund { axis: a }) if a == axis))?;
        let need = (hh_core::modules::ideology::score_for_rank(&s.rules, rank) - hh_core::modules::ideology::score(&s.state, axis)).max(Fx::ZERO);
        let cost = |r: &str| cmd.costs.get(r).copied().unwrap_or(Fx::ZERO);
        Some(Fund { seats: i64::from(dir.fund_procs), credits: cost("credits"), energy: cost("energy"), need })
    }

    /// What the goal asks for now, walked back from content: the active quest's condition,
    /// the plan phase's side-by-side projects, the research of the author's boredom tool.
    fn needs(&self, cx: &Cx, dir: &Directives) -> (String, Vec<Need>) {
        let c = content();
        let v = cx.v;
        let mut needs = Vec::new();
        let mut text = String::new();
        let project = |id: &str| -> Option<Need> {
            let p = v.projects.iter().find(|p| p.id == id && !p.completed)?;
            let left: Basket = p
                .costs
                .iter()
                .map(|(res, cost)| (res.clone(), *cost - p.progress.get(res).copied().unwrap_or(Fx::ZERO), p.max_rates.get(res).copied()))
                .filter(|x| x.1 > Fx::ZERO)
                .collect();
            (!left.is_empty()).then_some(Need::Basket(left))
        };
        // Quests past the last act it plays (`acts`) are no goal of its: growth alone.
        let quest = v.quest.as_ref().filter(|q| q.act.is_none_or(|a| a <= self.acts));
        if let Some((q, e)) = quest.and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id).map(|e| (q, e))) {
            text = q.id.to_string();
            match &e.condition {
                Condition::BuildingOwned { building, count } => needs.push(Need::Build(building.clone(), *count)),
                Condition::ResearchCompleted { research } => needs.push(Need::Research(research.clone())),
                Condition::LaunchCargo { resource, .. } | Condition::LaunchFull { resource } => needs.push(Need::Export(Some(resource.clone()))),
                Condition::TradeCredits { .. } | Condition::LaunchCredits { .. } | Condition::ShipmentCompleted { .. } => needs.push(Need::Export(None)),
                // The rank is the author's to fund; the planner's part is what opens Fund,
                // and the processors and credits its steps take.
                Condition::IdeologyRankAny { .. } | Condition::IdeologyRank { .. } => {
                    if let Some(f) = &cx.e.fund {
                        let axis = dir.axis.as_deref().or(dir.commit.as_deref());
                        let fund = c.commands.iter().find(|x| matches!(&x.effect, Some(CommandEffect::Fund { axis: a }) if Some(a.as_str()) == axis));
                        if let Some(Requirement::Research { research }) = fund.map(|f| &f.requires) {
                            needs.push(Need::Research(research.clone()));
                        }
                        if f.need > Fx::ZERO {
                            needs.push(Need::Basket(vec![(SCORE.to_string(), f.need, None)]));
                        }
                    }
                }
                Condition::ProjectCompleted { project: id } => needs.extend(project(id)),
                _ => {}
            }
        }
        // The run's strategy (the engine's choice): the good's pad, maker and Promote on
        // the critical path, after what the quest can't move without.
        let mut line: Vec<Need> = Vec::new();
        if let Some(g) = self.policy.export.as_ref().filter(|g| cx.m.res.iter().any(|r| r == *g)) {
            text = format!("{text} [{}]", self.policy.label());
            line.push(Need::Export(Some(g.clone())));
            line.extend(Self::promote_path(g).into_iter().map(Need::Research));
        }
        if self.policy.first {
            let at = needs.iter().position(|n| matches!(n, Need::Basket(_))).unwrap_or(needs.len());
            needs.splice(at..at, line.drain(..));
        }
        for id in &dir.side_by_side {
            if let Some(Need::Basket(b)) = project(id) {
                text = format!("{text} +{id}");
                needs.push(Need::Project(id.clone(), b));
            }
        }
        needs.append(&mut line);
        // The author's boredom tool: the research that opens it, then a maker of each
        // thing a step of it spends (content: Dream's Helium-3), so the tool can run.
        if let Some(r) = dir.tool_research() {
            needs.push(Need::Research(r.to_string()));
        }
        if let Some(cmd) = dir.tool_command().and_then(|id| v.commands.iter().find(|c| c.id == id && c.unlocked)) {
            for res in cmd.costs.keys().filter(|r| *r != "energy" && *r != "credits") {
                needs.push(Need::Make(res.clone()));
            }
        }
        (text, needs)
    }

    /// Days to pay a basket in at `flow`'s rates from the stock on hand: the slowest
    /// part. A part nothing makes counts [`NEVER`].
    fn basket_days(cx: &Cx, basket: &Basket, fl: &Flow) -> Fx {
        let mut worst = Fx::ZERO;
        for (res, need, most) in basket {
            let i = cx.m.idx(res);
            let rate = if i == cx.e.credits {
                fl.credits
            } else if res == SCORE {
                fl.score
            } else {
                fl.made[i]
            };
            let short = (*need - cx.st[i].max(Fx::ZERO)).max(Fx::ZERO);
            let mut d = if short <= Fx::ZERO {
                Fx::ZERO
            } else if rate > Fx::ZERO {
                short / rate
            } else {
                Fx::from_int(NEVER)
            };
            if let Some(m) = most.filter(|m| *m > Fx::ZERO) {
                d = d.max(*need / m);
            }
            worst = worst.max(d);
        }
        worst.min(Fx::from_int(NEVER))
    }

    /// The first unmet step toward a building: itself, or the research that opens it.
    fn toward(cx: &Cx, id: &str) -> Option<Vec<Item>> {
        let r = cx.m.recipe(id).map(|j| &cx.m.recipes[j])?;
        (r.open || r.needs.is_some()).then(|| Self::chain(cx, vec![id.to_string()], 1))
    }

    /// The critical path: a step the goal can't move without (`must`), the chain that
    /// cuts the goal's days most (`better`, with the days cut), and the research waiting
    /// on science. Sets the days the goal takes as things stand.
    fn critical(&mut self, cx: &Cx, needs: &[Need], evals: &[(Vec<Item>, Eval)]) -> Critical {
        let v = cx.v;
        let mut must: Option<Vec<Item>> = None;
        let mut better: Option<(Vec<Item>, Fx)> = None;
        let mut waiting: Option<String> = None;
        let mut goal_days = Fx::ZERO;
        let never = Fx::from_int(NEVER);
        let owned = |id: &str| v.buildings.iter().find(|b| b.id == id).map_or(0, |b| b.owned);
        // The side-by-side projects are one basket (their credits come from one income),
        // the last in the plan's order dropped while the rest is out of the run's reach.
        let mut projects: Vec<(&String, &Basket)> = needs.iter().filter_map(|n| if let Need::Project(id, b) = n { Some((id, b)) } else { None }).collect();
        let merged = |ps: &[(&String, &Basket)]| -> Basket {
            let mut all: BTreeMap<String, (Fx, Option<Fx>)> = BTreeMap::new();
            for (_, b) in ps {
                for (res, need, most) in b.iter() {
                    let e = all.entry(res.clone()).or_insert((Fx::ZERO, Some(Fx::ZERO)));
                    e.0 += *need;
                    e.1 = e.1.zip(*most).map(|(a, b)| a + b);
                }
            }
            all.into_iter().map(|(res, (need, most))| (res, need, most)).collect()
        };
        self.dropped.clear();
        // The quest's own basket comes first: while its days plus `margin` don't fit the
        // run, the plan's projects are dropped too (a run 2 that paid Lunar Cartography
        // beside Fund ended at 30% of its rank).
        let quest_days = needs.iter().filter_map(|n| if let Need::Basket(b) = n { Some(Self::basket_days(cx, b, &cx.goal0)) } else { None }).fold(Fx::ZERO, Fx::max);
        // Far out of the run's reach: what it asks of the things already coming in takes
        // over twice the run's days left (Matt's ruling, 197: such a run plays for the
        // most paid in by its end). No chain is bought for it, to open a part nothing
        // makes or to cut its days, and it presses nothing; growth decides, and the
        // projects take what growth leaves.
        let coming = |b: &Basket| -> Basket {
            let rate = |res: &str| {
                let i = cx.m.idx(res);
                if i == cx.e.credits { cx.goal0.credits } else if res == SCORE { cx.goal0.score } else { cx.goal0.made[i] }
            };
            b.iter().filter(|x| rate(&x.0) > Fx::ZERO).cloned().collect()
        };
        let reach = needs.iter().filter_map(|n| if let Need::Basket(b) = n { Some(Self::basket_days(cx, &coming(b), &cx.goal0)) } else { None }).fold(Fx::ZERO, Fx::max);
        self.hopeless = reach > cx.left.mul_int(2) || !self.paying(cx.v);
        if quest_days > Fx::ZERO && quest_days + Fx::from_int(self.margin) >= cx.left {
            self.dropped.extend(projects.drain(..).map(|(id, _)| id.clone()));
        }
        while projects.len() > 1 && Self::basket_days(cx, &merged(&projects), &cx.goal0) >= cx.left {
            if let Some((id, _)) = projects.pop() {
                self.dropped.push(id.clone());
            }
        }
        let side = merged(&projects);
        let mut side_done = false;
        for need in needs {
            let mut basket: Basket = Vec::new();
            match need {
                Need::Project(..) => {
                    if !side_done {
                        basket = side.clone();
                        side_done = true;
                    }
                }
                Need::Build(id, count) => {
                    if owned(id) < *count && must.is_none() {
                        must = Self::toward(cx, id);
                    }
                }
                Need::Export(good) => {
                    if owned(roles::pad()) == 0 {
                        // The pad with the good's maker, so what the pad's price asks for
                        // is made on the way.
                        let mk = good.as_ref().and_then(|g| Self::maker(cx, cx.m.idx(g))).filter(|mk| owned(mk) == 0);
                        if must.is_none() {
                            must = Some(Self::chain(cx, std::iter::once(roles::pad().to_string()).chain(mk).collect(), 1));
                        }
                    } else if let Some(g) = good {
                        let i = cx.m.idx(g);
                        if cx.flow0.made[i] <= Fx::ZERO && must.is_none() {
                            must = Self::maker(cx, i).and_then(|mk| Self::toward(cx, &mk));
                        }
                    }
                }
                Need::Make(res) => {
                    let i = cx.m.idx(res);
                    if cx.flow0.made[i] <= Fx::ZERO && !v.buildings.iter().any(|b| b.owned > 0 && b.produces.contains_key(res.as_str())) && must.is_none() && better.is_none() {
                        must = Self::maker(cx, i).and_then(|mk| Self::toward(cx, &mk));
                    }
                }
                Need::Research(id) => {
                    let Some(r) = v.research.iter().find(|r| r.id == id.as_str() && r.visible && !r.done) else { continue };
                    if waiting.is_none() {
                        waiting = Some(id.clone());
                    }
                    let short = (r.cost - amount(v, "science")).max(Fx::ZERO);
                    let price = cx.e.buy.get(&cx.e.science).map(|b| b.0);
                    let cheap = price.is_some_and(|p| short * p <= Fx::from_int(self.sci_buy));
                    if short > Fx::ZERO && !cheap {
                        basket.push(("science".to_string(), r.cost, None));
                    }
                }
                Need::Basket(b) => basket = b.clone(),
            }
            if basket.is_empty() {
                continue;
            }
            let days = Self::basket_days(cx, &basket, &cx.goal0);
            goal_days = goal_days.max(days);
            // The needs are in order (what opens the goal before the goal's own basket):
            // once one has a step worth buying, the later ones wait their turn.
            if must.is_some() || better.is_some() || (self.hopeless && matches!(need, Need::Basket(_))) {
                continue;
            }
            // Every chain the model proposes, by the days it cuts from this basket. The
            // run's days left count too (191): a chain whose steps add boredom shortens
            // the run, so it is better only when the basket still fits the run it
            // leaves, or, where it doesn't fit now, when more of it would be paid.
            let mut opens: Option<(Fx, &Vec<Item>)> = None;
            let left_now = Self::days_left(cx.s, cx.v, cx.goal0.bored);
            for (chain, ev) in evals {
                let after = Self::basket_days(cx, &basket, &ev.goal);
                let total = after + ev.days;
                if days >= never {
                    if total < never && opens.as_ref().is_none_or(|o| total < o.0 || (total == o.0 && chain.len() < o.1.len())) {
                        opens = Some((total, chain));
                    }
                } else if total + Fx::ONE < days && better.as_ref().is_none_or(|b| days - total > b.1) {
                    let left_then = (Self::days_left(cx.s, cx.v, ev.goal.bored) - ev.days).max(Fx::ZERO);
                    let helps = if days <= left_now { after <= left_then } else { after <= left_then || left_then * days > left_now * after };
                    if helps {
                        better = Some((chain.clone(), days - total));
                    }
                }
            }
            if let Some((_, chain)) = opens {
                must = Some(chain.clone());
            }
        }
        self.goal_days = goal_days;
        Critical { must, better, waiting }
    }

    /// The chains the model proposes, each bought on the model: every buildable building
    /// alone, with the makers of what it would run short of (inputs bought, made, or made
    /// faster), twice, and (a good's maker) with a pad to sell from; each research that
    /// opens or scales a recipe.
    fn candidates(cx: &Cx) -> Vec<(Vec<Item>, Eval)> {
        let mut chains: Vec<Vec<Item>> = Vec::new();
        // (With the boredom tool off the author buys no tool building: a chain holding
        // one would hold the run's credits for a purchase that never comes. 197: a
        // tools-off run paid 3% of its goal that way.)
        let off: Vec<&str> = if cx.no_tool { roles::tool_buildings() } else { Vec::new() };
        let buildable: Vec<&super::model::Recipe> = cx.m.recipes.iter().filter(|r| r.kind == Kind::Building && (r.open || r.needs.is_some()) && !off.contains(&r.id.as_str())).collect();
        let pad = buildable.iter().any(|r| r.id == roles::pad());
        for r in &buildable {
            let id = r.id.clone();
            chains.push(Self::order(cx, std::slice::from_ref(&id)));
            for make in if cx.slow_makers { vec![0u8, 1, 2] } else { vec![0u8, 1] } {
                chains.push(Self::chain(cx, vec![id.clone()], make));
                chains.push(Self::chain(cx, vec![id.clone(), id.clone()], make));
                if pad && r.outs.iter().any(|o| cx.e.goods.iter().any(|g| g.0 == o.0)) {
                    chains.push(Self::chain(cx, vec![roles::pad().to_string(), id.clone()], make));
                }
            }
        }
        for r in cx.v.research.iter().filter(|r| r.visible && !r.done && !roles::only_a_flag(r.id)) {
            let opens = cx.m.recipes.iter().any(|x| x.needs.as_deref() == Some(&*r.id));
            let scales = content().research.iter().any(|x| x.id.as_str() == &*r.id && matches!(x.effect, Some(hh_core::content::ResearchEffect::Modifier { .. } | hh_core::content::ResearchEffect::BuildingOutputAdd { .. })));
            if opens || scales {
                chains.push(vec![Item::Research(r.id.to_string())]);
            }
        }
        // A credit command as a line (197): the research that opens it, makers of what
        // its steps spend for every processor that would run it, a lab when that research
        // has no science coming, and up to the strategy's `procs` more processors.
        let processor = buildable.iter().filter(|r| r.grant > Fx::ZERO).map(|r| r.id.clone()).next();
        let procs_now = cx.m.processors(&cx.n0) - cx.side;
        for e in &cx.e.earners {
            let r = &cx.m.recipes[e.j];
            if !(r.open || r.needs.is_some()) || (r.open && e.ins.is_empty()) {
                continue;
            }
            // Each with one more lab too, where its research is short of science (the
        // science comes sooner: the model weighs the lab's price against the days).
        let short = r.needs.as_ref().is_some_and(|id| cx.v.research.iter().any(|x| x.id == id.as_str() && x.cost > cx.st[cx.e.science]));
        for (extra, more_science) in (0..=cx.procs).flat_map(|x| [(x, false), (x, true)]) {
                if (extra > 0 && processor.is_none()) || (more_science && !short) {
                    continue;
                }
                let steps = Fx::from_int(procs_now + extra as i64);
                let mut picks: Vec<String> = Vec::new();
                for &(i, a) in &e.ins {
                    let need = a * steps - cx.flow0.made[i].max(Fx::ZERO);
                    let Some(mk) = Self::maker(cx, i) else { continue };
                    let out = cx.m.recipe(&mk).and_then(|j| cx.m.recipes[j].outs.iter().find(|o| o.0 == i)).map_or(Fx::ONE, |o| o.1);
                    if need > Fx::ZERO && out > Fx::ZERO {
                        let k = crate::agents::ceil_int(need / out).clamp(1, 8);
                        picks.extend(std::iter::repeat_n(mk, k as usize));
                    }
                }
                if let Some(p) = &processor {
                    picks.extend(std::iter::repeat_n(p.clone(), extra));
                }
                // Before the research: the building that shows it, and a lab when its
                // science is neither on hand nor coming.
                let mut first: Vec<String> = Vec::new();
                if let Some(id) = &r.needs {
                    first.extend(cx.m.reveal.get(id).filter(|b| cx.m.recipe(b).is_some_and(|j| cx.n0[j] <= Fx::ZERO)).cloned());
                    if short && cx.flow0.made[cx.e.science] <= Fx::ZERO {
                        first.extend(Self::maker(cx, cx.e.science).filter(|mk| !first.contains(mk)));
                    }
                    if more_science {
                        first.extend(Self::maker(cx, cx.e.science));
                    }
                }
                picks.extend(first.iter().cloned());
                if picks.is_empty() && r.needs.is_none() {
                    continue;
                }
                let mut chain = if picks.is_empty() { Vec::new() } else { Self::chain(cx, picks, 1) };
                if let Some(id) = &r.needs {
                    let it = Item::Research(id.clone());
                    // After what shows it and makes its science, ahead of the rest.
                    let at = chain.iter().rposition(|x| matches!(x, Item::Build(b) if first.contains(b))).map_or(0, |p| p + 1);
                    if !chain.contains(&it) {
                        chain.insert(at, it);
                    }
                }
                chains.push(chain);
            }
        }
        // The research that opens Promote for a good the pads may carry.
        for needs in cx.e.promote.values().filter(|n| !n.is_empty()) {
            chains.push(needs.iter().map(|r| Item::Research(r.clone())).collect());
        }
        chains.sort();
        chains.dedup();
        // `PLANNER_DEBUG=<n>+` prints the first look at or after that run and day.
        static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
        let at = u64::from(cx.v.run) * 100_000 + cx.v.day;
        let debug = std::env::var("PLANNER_DEBUG").is_ok_and(|d| match d.strip_suffix('+').map(str::parse::<u64>) {
            Some(Ok(d)) => at >= d && FIRST.swap(false, std::sync::atomic::Ordering::Relaxed),
            Some(Err(_)) => false,
            None => d.parse::<u64>().is_ok_and(|d| d == cx.v.tick || d == at),
        });
        if debug {
            eprintln!("planner look, run {} day {}", cx.v.run, cx.v.day);
        }
        let mut out = Vec::new();
        if debug {
            for e in &cx.e.earners {
                let r = &cx.m.recipes[e.j];
                eprintln!("  earner {} {} credits a step, energy {}, boredom {}, open {}, needs {:?}, reveal {:?}", r.id, e.credits.floor_int(), e.energy.floor_int(), e.bored.mul_int(100).floor_int(), r.open, r.needs, r.needs.as_ref().and_then(|n| cx.m.reveal.get(n)));
            }
        }
        for chain in chains {
            let ev = match Self::eval_why(cx, &chain) {
                Ok(ev) => ev,
                Err(why) => {
                    if debug {
                        eprintln!("  cand out ({why}): {:?}", chain.iter().map(Item::id).collect::<Vec<_>>());
                    }
                    continue;
                }
            };
            if debug {
                let gain = ev.gain;
                eprintln!("  cand wait {:>5} cost {:>6} gain {:>4}.{:02} score {} {:?}", ev.days.floor_int(), ev.cost.floor_int(), gain.floor_int(), (gain.mul_int(100).floor_int()).rem_euclid(100), ev.goal.score.mul_int(100).floor_int(), chain.iter().map(Item::id).collect::<Vec<_>>());
            }
            out.push((chain, ev));
        }
        out
    }

    /// The growth chains worth buying, best first: each with the days to afford it plus
    /// the days its added income takes to pay it back, kept when that fits the days left.
    fn growth(&self, cx: &Cx, evals: &[(Vec<Item>, Eval)]) -> Vec<Proposal> {
        let fits = cx.left.mul_ratio(self.fit, 100);
        let mut out: Vec<(Fx, Proposal)> = Vec::new();
        for (chain, ev) in evals {
            let gain = ev.gain;
            if gain <= Fx::ONE.mul_ratio(1, 100) {
                continue;
            }
            let recoup = ev.days + ev.cost / gain;
            // What it nets over the run's days left once it stands (197).
            let net = gain * (cx.left - ev.days) - ev.cost.mul_ratio(100 + self.over, 100);
            if recoup < fits && net > Fx::ZERO {
                out.push((net, Proposal { chain: chain.clone(), recoup, why: "growth" }));
            }
        }
        // The chain that nets the most by the run's end first (197: ranked by the days to
        // pay back, a pad's small quick chain went ahead of a line worth six times it,
        // and the run never came back to the line); ties to the quicker, then the shorter.
        out.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.recoup.cmp(&b.1.recoup)).then(a.1.chain.len().cmp(&b.1.chain.len())));
        out.into_iter().map(|x| x.1).collect()
    }

    /// Sets what the goal changes in the model: goods its basket asks for are not sold,
    /// and a lab is counted (and advised) as paused when no research on the critical path,
    /// no Promote's research and no basket asks for science. (The rule is written for any
    /// maker at its cap with no pad to carry it and nothing eating it, running again
    /// under half its cap, but only the labs are considered: see the loop.)
    fn refine(&mut self, cx: &mut Cx, needs: &[Need]) {
        let v = cx.v;
        let mut science = false;
        let mut reserved: Vec<usize> = Vec::new();
        for need in needs {
            match need {
                Need::Research(id) => science |= v.research.iter().any(|r| r.id == id.as_str() && r.visible && !r.done),
                Need::Basket(b) | Need::Project(_, b) => {
                    for (res, _, _) in b {
                        if res == "science" {
                            science = true;
                        } else if !res.starts_with('~') && res != "credits" {
                            reserved.push(cx.m.idx(res));
                        }
                    }
                }
                _ => {}
            }
        }
        self.science_spoken = science;
        science |= cx.e.promote.values().any(|n| !n.is_empty());
        let held = |res: &str| self.advice.hold.contains_key(res);
        let mut idle: Vec<String> = Vec::new();
        // Science makers first: what only an idle lab eats is unwanted too.
        let mut makers: Vec<&hh_core::view::BuildingView> = v.buildings.iter().filter(|b| b.owned > 0 && !b.produces.is_empty() && !b.produces.contains_key("energy")).collect();
        makers.sort_by_key(|b| !b.produces.contains_key("science"));
        // Only the labs for now: a capped maker counted as absent had the chains buy
        // another of it (nine Excavators in one read), so the rule for the others waits
        // on a model that wakes an idle maker when a chain needs it.
        for b in makers.into_iter().filter(|b| b.produces.contains_key("science")) {
            let eaten = |res: &str| v.buildings.iter().any(|x| x.owned > 0 && x.upkeep.contains_key(res) && !idle.iter().any(|id| id == x.id));
            let paused = b.active < b.owned;
            let unwanted = b.produces.keys().all(|res| {
                if res == "science" {
                    return !science;
                }
                let Some(cap) = crate::agents::cap(v, res) else { return false };
                let full = if paused { amount(v, res).mul_int(2) >= cap } else { amount(v, res) >= cap };
                // A good a pad carries is wanted whatever its pile (a full pad waiting on
                // its cooldown is no reason to stop the Refinery); so is any good while a
                // second pad stands, which takes what piles up.
                let shipped = v.pads.len() > 1 || v.pads.iter().any(|p| p.good.as_deref() == Some(res.as_str()));
                full && !shipped && !eaten(res) && !held(res) && !reserved.contains(&cx.m.idx(res))
            });
            if unwanted && self.pause_idle {
                idle.push(b.id.to_string());
                if let Some(j) = cx.m.recipe(b.id) {
                    cx.n0[j] = Fx::ZERO;
                }
            }
        }
        self.idle = idle;
        cx.e.reserved = reserved;
        cx.flow0 = cx.e.flow(&cx.m, &cx.n0, cx.side, false, &[]);
        cx.goal0 = cx.e.flow(&cx.m, &cx.n0, cx.side, true, &[]);
    }

    /// The ways to go on from here. The build slot's alternatives come with the model's
    /// pick first, more than one only when the choice is between growth chains (and buying
    /// nothing). The research slot is filled beside it: the research of the chain
    /// followed (a growth chain's too, while nothing critical is being bought), else what
    /// the critical path waits on, else the best growth research.
    /// `side`: processors on the author's side programs but Fund's and the market's;
    /// `funding`: on Fund.
    pub fn propose(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        let offer = self.propose_inner(s, v, dir, side, funding);
        // With the strategy's `rest` (197): while nothing is being bought and no goal
        // still owes credits, the spare steps leave a command that adds boredom for the
        // best that adds none. Credits with no use are not worth the run's days.
        let buying = offer.builds.iter().any(|p| !p.chain.is_empty()) || offer.research.is_some();
        if self.strat.rest && !buying && !self.owes_credits {
            self.fill = self.fill_quiet.clone();
        }
        offer
    }

    fn propose_inner(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        if self.line > 0 && self.promote && self.policy.export.is_none() {
            let good = content().commands.iter().find_map(|c| if let Some(CommandEffect::Promote { good }) = &c.effect { v.pad_goods.iter().find(|g| *g == good).cloned() } else { None });
            self.policy = Policy { export: good, first: self.line == 1 };
        }
        let mut cx = self.cx(s, v, dir, side);
        if cx.e.fund.is_none() && funding > 0 {
            cx.side += funding;
        }
        self.left = cx.left;
        let (text, needs) = self.needs(&cx, dir);
        self.refine(&mut cx, &needs);
        self.income = cx.flow0.credits;
        self.made = cx.m.res.iter().zip(&cx.flow0.made).filter(|(id, _)| !id.starts_with('~')).map(|(id, x)| (id.clone(), *x)).collect();
        self.seats = cx.e.fund.as_ref().map(|_| cx.goal0.seats);
        self.land_scale = s.rules.config.module("economy").expect("economy module").fx("land_cost_scaling");
        let evals = Self::candidates(&cx);
        let Critical { must, better, waiting } = self.critical(&cx, &needs, &evals);
        let note = format!("goal {}: {} days of {} left, {}/d ({} launches), score {}%/d", text.trim(), self.goal_days.floor_int().min(NEVER), cx.left.floor_int(), cx.flow0.credits.floor_int(), cx.flow0.launch.floor_int(), cx.goal0.score.mul_int(100).floor_int());
        // The spare steps' command: the earner that can run now worth the most a step,
        // counting the share of the main steps its inputs cover (what the buildings make
        // and a month of the stock on hand; a step short of an input is a step lost).
        let steps = Fx::from_int((cx.m.processors(&cx.n0) - cx.side).max(1));
        let cover = |e: &Earner| e.ins.iter().map(|&(i, a)| (cx.flow0.made[i].max(Fx::ZERO) + cx.st[i].max(Fx::ZERO).mul_ratio(1, 30)) / (a * steps)).fold(Fx::ONE, Fx::min);
        self.fill = cx.e.earners.iter().filter(|e| cx.m.runs(e.j, &cx.n0)).max_by_key(|e| e.credits * cover(e)).map(|e| cx.m.recipes[e.j].command.clone());
        self.fill_quiet = cx.e.earners.iter().filter(|e| e.bored <= Fx::ZERO && cx.m.runs(e.j, &cx.n0)).max_by_key(|e| e.credits * cover(e)).map(|e| cx.m.recipes[e.j].command.clone());
        // Credits still have a use: a project the goal or the plan names owes some, or
        // Fund's steps do.
        self.owes_credits = needs.iter().any(|n| match n {
            Need::Basket(b) | Need::Project(_, b) => b.iter().any(|x| cx.m.idx(&x.0) == cx.e.credits && x.1 > Fx::ZERO),
            _ => false,
        }) || cx.e.fund.as_ref().is_some_and(|f| f.need > Fx::ZERO && f.credits > Fx::ZERO);
        // Held back by `pay_from`, a project is still paid from the day its most a day
        // would leave something unpaid by the run's end: what it could take of a cost
        // (what is on hand and what the days left bring, up to what it still asks) no
        // longer fits under that cost's most a day over those days.
        if !self.paying(v) {
            let due = needs.iter().any(|n| match n {
                Need::Basket(b) | Need::Project(_, b) => b.iter().any(|(res, need, most)| {
                    let Some(most) = most.filter(|m| *m > Fx::ZERO) else { return false };
                    let i = cx.m.idx(res);
                    let rate = if i == cx.e.credits { cx.flow0.credits } else { cx.flow0.made[i] }.max(Fx::ZERO);
                    (*need).min(cx.st[i].max(Fx::ZERO) + rate * cx.left) > most * cx.left
                }),
                _ => false,
            });
            if due {
                self.pay_due = Some(v.run);
            }
        }
        let growth = self.growth(&cx, &evals);
        let head_build = |p: &Proposal| matches!(p.chain.first(), Some(Item::Build(_)));
        let pressed = !self.hopeless && self.goal_days > Fx::ZERO && self.goal_days + Fx::from_int(self.margin) >= cx.left;
        let quick = growth.iter().find(|g| head_build(g)).is_some_and(|g| g.recoup <= Fx::from_int(self.quick));
        // The chain under way goes on while its last piece was bought (not on a timed
        // look again: a chain that stalls is chosen afresh) and its next can still be.
        let bought = self.at.as_ref().is_some_and(|at| {
            let now = Self::sig(v);
            at.0 == now.0 && (at.3 != now.3 || at.4 != now.4)
        });
        let mut kept = std::mem::take(&mut self.kept);
        // A research the chain was waiting on, bought since: the chain goes on past it.
        while matches!(kept.first(), Some(Item::Research(id)) if v.research.iter().any(|r| r.id == id.as_str() && r.done)) {
            kept.remove(0);
        }
        let next_ok = match kept.first() {
            Some(Item::Build(id)) => v.building(id).is_some_and(|b| b.unlocked && !b.at_limit),
            Some(Item::Research(id)) => v.research.iter().any(|r| r.id == id.as_str() && r.visible && !r.done),
            None => false,
        };
        // Growth ahead of a step the goal can't move without, when buying it first gets
        // that step sooner on the model (191: a run 2 that built its labs on one
        // processor's income opened Fund on day 380 and ended short of its rank).
        let sooner = must.as_ref().filter(|_| !(bought && next_ok)).and_then(|m| {
            let alone = Self::eval(&cx, m)?.days;
            growth
                .iter()
                .filter(|g| head_build(g))
                .take(5)
                .filter_map(|g| {
                    // What both chains name is bought once.
                    let mut spare = g.chain.clone();
                    let rest = m.iter().filter(|it| match spare.iter().position(|x| x == *it) {
                        Some(i) => {
                            spare.remove(i);
                            false
                        }
                        None => true,
                    });
                    let both: Vec<Item> = g.chain.iter().chain(rest).cloned().collect();
                    Self::eval(&cx, &both).map(|ev| (ev.days, g))
                })
                .filter(|(days, _)| *days + Fx::ONE < alone)
                .min_by_key(|(days, _)| *days)
                .map(|(_, g)| g.chain.clone())
        });
        let main = if bought && next_ok {
            Some(Proposal { chain: kept, recoup: Fx::ZERO, why: "chain" })
        } else if let Some(chain) = sooner {
            Some(Proposal { chain, recoup: Fx::ZERO, why: "sooner" })
        } else if let Some(chain) = must {
            Some(Proposal { chain, recoup: Fx::ZERO, why: "must" })
        } else {
            better.filter(|_| self.strat.shortcuts && (pressed || !quick)).map(|(chain, _)| Proposal { chain, recoup: Fx::ZERO, why: "critical" })
        };
        // With nothing critical, the growth chain that nets the most is the chain to
        // follow even when a research heads it (197: only its research was taken, and a
        // line behind a research was never built).
        let main = main.or_else(|| growth.first().filter(|g| !pressed && !head_build(g)).cloned());
        let mut offer = Offer { builds: Vec::new(), research: waiting, main_head: false, rest: Vec::new(), note };
        let shown = |id: &str| v.research.iter().any(|r| r.id == id && r.visible && !r.done);
        match main {
            Some(p) if head_build(&p) => {
                // A research further down the chain is saved for from now.
                if offer.research.is_none() {
                    offer.research = p.chain.iter().find_map(|x| if let Item::Research(id) = x { Some(id.clone()).filter(|id| shown(id)) } else { None });
                }
                offer.builds.push(p);
                return offer;
            }
            // Its head is research: science buys it. Meanwhile the chain's next building
            // that is open already is bought ahead (197), the rest kept behind the
            // research; with none, the build slot is free.
            Some(p) => {
                offer.note = format!("{}; {} [{}]", offer.note, p.why, p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" "));
                offer.research = p.chain.first().map(|x| x.id().to_string());
                offer.main_head = true;
                let mut rest = p.chain;
                let ahead = rest.iter().position(|x| matches!(x, Item::Build(id) if v.building(id).is_some_and(|b| b.unlocked && !b.at_limit)));
                if let Some(i) = ahead {
                    let it = rest.remove(i);
                    offer.rest = rest;
                    offer.builds.push(Proposal { chain: vec![it], recoup: Fx::ZERO, why: "ahead" });
                    return offer;
                }
                offer.rest = rest;
            }
            None => {}
        }
        // Pressed with nothing critical to buy: the goal's basket takes the income.
        if pressed {
            offer.builds.push(Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "pressed" });
            return offer;
        }
        // The research slot, when the critical path leaves it free: what opens Promote
        // (its payoff is in what is built once it is open), else the best
        // growth research.
        // (Promote's only while the run has the days left to wait for its science and
        // then sell on it: three times the wait.)
        if offer.research.is_none() && self.promo {
            let rate = cx.flow0.made[cx.e.science];
            offer.research = cx.e.promote.values().filter(|needs| !needs.is_empty()).find_map(|needs| {
                let cost: Fx = needs.iter().filter_map(|id| v.research.iter().find(|r| r.id == id.as_str())).map(|r| r.cost).sum();
                let short = (cost - amount(v, "science")).max(Fx::ZERO);
                (short <= Fx::ZERO || (rate > Fx::ZERO && (short / rate).mul_int(3) <= cx.left)).then(|| needs[0].clone())
            });
        }
        if offer.research.is_none() {
            offer.research = growth.iter().find(|g| !head_build(g)).and_then(|g| g.chain.first()).map(|x| x.id().to_string());
        }
        // A research slot in use keeps the labs running.
        if offer.research.is_some() {
            self.idle.retain(|id| !v.building(id).is_some_and(|b| b.produces.contains_key("science")));
        }
        offer.builds.extend(growth.into_iter().find(|g| head_build(g)));
        if offer.builds.is_empty() {
            offer.builds.push(Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "wait" });
        }
        offer
    }

    /// Takes the offer's build as the standing advice.
    pub fn settle(&mut self, v: &View, offer: &Offer) {
        let p = &offer.builds[0];
        let mut a = Advice { note: format!("{}; {} [{}]", offer.note, p.why, p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" ")), drop: self.dropped.clone(), pause: self.idle.clone(), science_spoken: self.science_spoken, ..Advice::default() };
        a.research = offer.research.clone();
        // Science is bought with credits for a research cheap enough, or one the chain
        // under way opens with while nothing makes science; else it waits on the labs.
        if let Some(r) = a.research.as_deref().and_then(|id| v.research.iter().find(|r| r.id == id)) {
            let short = (r.cost - amount(v, "science")).max(Fx::ZERO);
            let price = v.commands.iter().find(|c| c.id == roles::buy("science") && c.unlocked).and_then(|c| c.costs.get("credits").copied());
            let made = v.buildings.iter().any(|b| b.active > 0 && b.produces.contains_key("science"));
            a.buy_science = short > Fx::ZERO && price.is_some_and(|p| short * p <= Fx::from_int(self.sci_buy) || (offer.main_head && !made));
        }
        // Credits going to science are not also saved for a building: the chain's head
        // then stays in the chain (dropped with it, a panel a chain led with was never
        // bought once its cheap research was).
        if !a.buy_science {
            if let Some(Item::Build(id)) = p.chain.first() {
                a.target = Some(id.clone());
            }
        }
        let head_taken = a.target.is_some() || !matches!(p.chain.first(), Some(Item::Build(_)));
        self.kept = if offer.main_head {
            // (Behind the research that heads the rest, where it was taken from.)
            let mut rest = offer.rest.clone();
            if !head_taken && p.why == "ahead" {
                rest.splice(rest.len().min(1)..rest.len().min(1), p.chain.first().cloned());
            }
            rest
        } else {
            p.chain.iter().skip(usize::from(head_taken)).cloned().collect()
        };
        if let Some(b) = a.target.as_deref().and_then(|t| v.building(t)) {
            a.hold = b.cost.clone();
            // With the land it lacks (each purchase dearer by the config's scaling, as
            // `Sim::cost` counts it): held at its price alone, a depot short of land sat
            // unbought for 700 days while Fund took every credit past it.
            let short = i64::from(b.land) - amount(v, "land").floor_int();
            if short > 0 {
                let per = v.land_per_purchase.floor_int().max(1);
                let land: Fx = (0..(short + per - 1) / per).map(|q| v.land_price * self.land_scale.pow_int(q).unwrap_or(Fx::MAX)).sum();
                *a.hold.entry("credits".to_string()).or_insert(Fx::ZERO) += land;
            }
            a.growing = true;
        }
        self.advice = a;
        self.at = Some(Self::sig(v));
    }
}
