//! The planner under the author (189; docs/planner.md): the 188 flow model deciding what
//! the program author builds and researches, in place of the builder's weights, a plan's
//! build order and the fixed research order. Programs, pads, Dream, which projects are
//! funded, Fund's command and retirement stay the author's (Matt, 2026-11-30;
//! docs/rulings/sim-players.md); where they yield to it is listed in docs/planner.md.
//!
//! One measure, days to the goal with its prerequisites in it:
//! - **The goal** is read from content: the active quest's condition, the plan phase's
//!   side-by-side projects, the author's boredom tool. Each is walked back to what is
//!   unmet now ([`Brain::needs`]): a building, the research that opens it, the science
//!   that buys the research, the maker of the science; a basket to pay in for a project
//!   or a rank.
//! - **Critical-path steps** ([`Brain::critical`]), the needs taken in order: a step the
//!   goal can't move without is bought at once; a chain that cuts a basket's days by more
//!   than it takes to afford is bought when the goal's days plus `margin` no longer fit
//!   the run's days left, or when no growth chain pays back within `quick` days.
//! - **Growth** fills the rest ([`Brain::growth`]): every chain the model proposes
//!   ([`Brain::candidates`]) is scored by the days to afford it plus the days its added
//!   income takes to pay it back ([`Brain::eval`]), and kept when that fits `fit`
//!   percent of the run's days left. No chain may take the energy spare below zero, or
//!   lower still where it is below already ([`Brain::energy_spare`]).
//! - **The engine decides** ([`Brain::propose`] offers, `Author::rollout` plays the rest
//!   of the run on a fork): between the model's top growth chains and buying nothing
//!   (`forks`, `Author::fork_pick`), and between the run's strategies ([`Policy`]: no
//!   export line, or a good sold promoted; `policy_days`, `Author::choose_policy`).
//!
//! The income of a set of buildings ([`Econ::flow`]) is the model's steady-state solve plus
//! the steps as the author's programs spend them: Fund's seats while a rank is the goal,
//! the market program's processor once a Promote is open, loads for what the pads sell
//! (each good at `demand`, a promoted good at `promoted`, neither faster than launch
//! saturation fades: Promote never offsets it, 191), fuel bought when none is made, the
//! rest on the best credit command the energy runs.
//!
//! `Fx` and integers only. Its numbers are player strategy (knobs), not rules. The two
//! environment variables it reads (`PLANNER_DEBUG`, and `PLANNER_POLICY` in the author)
//! only print.

use std::collections::BTreeMap;

use hh_core::content::{content, CommandEffect, Condition, Requirement};
use hh_core::{Fx, Session, View};

use super::model::{Counts, Kind, Model, FUEL, PAD, SCORE};
use super::{Item, Sim};
use crate::agents::author::Directives;
use crate::agents::{amount, Knobs};

pub const KNOBS: &[&str] = &["econ", "demand", "promoted", "feasible", "idle", "promo", "late_power", "slow_makers", "policy_days", "line", "quick", "margin", "forks", "horizon", "rank_run", "acts", "replan", "fit", "sci_buy"];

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

/// A strategy for the run, proposed from content and chosen by the engine
/// (`Author::choose_policy`): an export line (none, or selling one good promoted) and how
/// patient growth is. A good a Promote command names is on the critical path (a pad, its
/// maker, the research that opens its Promote), ahead of the goal's baskets (`first`) or
/// behind them and the plan's projects (the boredom tool's needs come last either way).
/// `patient`: growth goes ahead of a step that only cuts the goal's days when it pays
/// back within twice `quick` days, not `quick`.
/// `quiet` (191): the spare steps idle. No credit command that adds boredom (Sell Cloud
/// Compute) fills them, so the run lasts as long as natural growth lets it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub export: Option<String>,
    pub first: bool,
    pub patient: bool,
    pub quiet: bool,
    /// The run goes without the author's boredom tool (191): no Dream or Theorize, no
    /// Recreation Dome, none of their research.
    pub no_tool: bool,
}

impl Policy {
    pub fn label(&self) -> String {
        let line = match &self.export {
            Some(g) => format!("sell {g} promoted{}", if self.first { " first" } else { "" }),
            None => "no export line".to_string(),
        };
        let line = if self.quiet { format!("{line}, spare steps idle") } else { line };
        let line = if self.no_tool { format!("{line}, no boredom tool") } else { line };
        if self.patient {
            format!("{line}, patient growth")
        } else {
            line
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
    /// Switches (knobs `feasible`, `idle`, `promo`): no chain past the energy the panels
    /// make; idle makers paused; Promote's research bought when it shows.
    feasible: bool,
    pause_idle: bool,
    promo: bool,
    late_power: bool,
    slow_makers: bool,
    quick: i64,
    margin: i64,
    /// Growth chains the engine plays forward (0: the model's best is bought).
    pub forks: u32,
    pub horizon: u64,
    /// The first run that goes for the quest's ideology rank (the three-run arc: run 2).
    rank_run: u32,
    /// The last act whose quests it follows (Act 1: nothing of Act 2 is built for).
    acts: u32,
    replan: u64,
    /// Percent of the run's days left a growth chain's recoup must fit in.
    fit: i64,
    /// Credits of Buy Science a research may cost before a lab is built for it instead.
    sci_buy: i64,
    /// The advice standing, when and at what state it was given.
    advice: Advice,
    at: Option<(u32, u64, String, u32, u32)>,
    /// A fork's "buy nothing" branch: no purchase before this day.
    frozen: Option<(u32, u64)>,
    /// What the goal's basket still needs, for the note.
    goal_days: Fx,
    /// The share of its goal still unpaid at its last look, in thousandths
    /// ([`Brain::goal_left`]).
    unpaid: i64,
    /// The model's credits a day at its last look ([`Brain::above_average`]).
    income: Fx,
    /// Fund's seats as the model counts them at its last look, while a rank is its goal
    /// ([`Brain::fund_seats`]).
    seats: Option<i64>,
    /// The config's `land_cost_scaling`, read at each look ([`Brain::settle`]'s land hold).
    land_scale: Fx,
    left: Fx,
    dropped: Vec<String>,
    idle: Vec<String>,
    science_spoken: bool,
    /// The run's strategy and when it was last chosen (run, day); `policy_days` between
    /// choices (0: never chosen, the default stands).
    pub policy: Policy,
    policy_at: Option<(u32, u64)>,
    pub policy_days: u64,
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
    /// Open credit commands that take energy alone: credits, energy and boredom a step,
    /// best first. A `quiet` strategy leaves out the ones that add boredom.
    earners: Vec<(Fx, Fx, Fx)>,
    fund: Option<Fund>,
    /// What a step of the author's boredom tool spends (Dream: energy and Helium-3), once
    /// the tool is open: each side processor is counted as running it every day. Without
    /// it a Humanist's Dream program took the energy the model had given the labs, and
    /// the Telescope waited on science to day 2,415.
    tool: Vec<(usize, Fx)>,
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
    fn new(s: &Session, v: &View, m: &Model, demand: i64, promoted: Option<i64>, quiet: bool) -> Econ {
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
        for r in m.recipes.iter().filter(|r| r.open) {
            let of = |list: &[(usize, Fx)], i: usize| list.iter().find(|x| x.0 == i).map_or(Fx::ZERO, |x| x.1);
            match r.kind {
                Kind::Ship => load_energy = of(&r.ins, energy),
                Kind::Command => {
                    let price = of(&r.ins, credits);
                    let earns = of(&r.outs, credits);
                    if earns > Fx::ZERO && r.ins.iter().all(|x| x.0 == energy) {
                        let bored = content().commands.iter().find(|c| c.id == r.id).map_or(Fx::ZERO, |c| hh_core::modules::programs::flat_boredom(&s.rules, &s.state, c)).max(Fx::ZERO);
                        if !(quiet && bored > Fx::ZERO) {
                            earners.push((earns, of(&r.ins, energy), bored));
                        }
                    } else if price > Fx::ZERO && r.ins.iter().all(|x| x.0 == energy || x.0 == credits) {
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
        earners.sort_by_key(|x| std::cmp::Reverse(x.0));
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
    fn step_energy(&self) -> Fx {
        self.earners.first().map_or(self.load_energy, |x| x.1)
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
        let pads = m.recipe(PAD).map_or(0, |j| nb[j].floor_int());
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
        }
        // The rest on the credit commands the energy runs, best first.
        let (mut filled, mut bored) = (Fx::ZERO, Fx::ZERO);
        for &(earns, en, b) in &self.earners {
            let k = if en > Fx::ZERO { steps.min(energy / en) } else { steps };
            if k > Fx::ZERO {
                filled += earns * k;
                bored += b * k;
                steps -= k;
                energy -= en * k;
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
            pause_idle: k.get("idle", 1) != 0,
            promo: k.get("promo", 1) != 0,
            late_power: k.get("late_power", 1) != 0,
            slow_makers: k.get("slow_makers", 1) != 0,
            quick: k.get("quick", 250).max(0),
            margin: k.get("margin", 250).max(0),
            forks: k.get("forks", 3).clamp(0, 8) as u32,
            horizon: k.get("horizon", 240).clamp(20, 2000) as u64,
            rank_run: k.get("rank_run", 2).max(1) as u32,
            acts: k.get("acts", 1).max(1) as u32,
            replan: k.get("replan", 30).max(1) as u64,
            fit: k.get("fit", 70).clamp(1, 100),
            sci_buy: k.get("sci_buy", 350).max(0),
            advice: Advice::default(),
            at: None,
            frozen: None,
            goal_days: Fx::ZERO,
            unpaid: 0,
            income: Fx::ZERO,
            seats: None,
            land_scale: Fx::ONE,
            left: Fx::ZERO,
            dropped: Vec::new(),
            idle: Vec::new(),
            science_spoken: false,
            policy: Policy::default(),
            policy_at: None,
            policy_days: k.get("policy_days", 150).max(0) as u64,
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

    /// Whether the run's strategy is due another choice: at a run's first look, then
    /// every `policy_days`.
    pub fn policy_due(&self, v: &View) -> bool {
        self.line == 0 && self.policy_days > 0 && self.policy_at.is_none_or(|(run, day)| run != v.run || v.day.saturating_sub(day) >= self.policy_days)
    }

    /// The strategies to try, the standing one first: no export line, and the good the
    /// first pad carries (every player's fixed hand, `agents::pick_cargo`) when content
    /// has a Promote command for it, ahead of the goal's baskets or behind them; each
    /// with growth at its usual patience and at twice it, and with the spare steps on the
    /// filler or idle; and, where the author has a boredom tool (`has_tool`), no export
    /// line without it.
    pub fn policies(&self, v: &View, has_tool: bool) -> Vec<Policy> {
        let mut out = vec![self.policy.clone()];
        let good = v.pad_goods.first().filter(|g| self.promote && content().commands.iter().any(|c| matches!(&c.effect, Some(CommandEffect::Promote { good }) if good == *g)));
        // `quiet` only where a credit command adds boredom (content).
        let bores = content().commands.iter().any(|c| c.boredom > Fx::ZERO && c.produces.contains_key("credits"));
        for quiet in if bores { vec![false, true] } else { vec![false] } {
            for patient in [false, true] {
                out.push(Policy { patient, quiet, ..Policy::default() });
                if has_tool {
                    out.push(Policy { patient, quiet, no_tool: true, ..Policy::default() });
                }
                if let Some(good) = good {
                    out.push(Policy { export: Some(good.clone()), first: true, patient, quiet, no_tool: false });
                    out.push(Policy { export: Some(good.clone()), first: false, patient, quiet, no_tool: false });
                }
            }
        }
        let mut seen: Vec<Policy> = Vec::new();
        out.retain(|p| if seen.contains(p) { false } else { seen.push(p.clone()); true });
        out
    }

    /// Takes `policy` as the run's strategy from this look on.
    pub fn set_policy(&mut self, v: &View, policy: Policy) {
        if policy != self.policy {
            self.policy = policy;
            self.kept.clear();
            self.at = None;
        }
        self.policy_at = Some((v.run, v.day));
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

    /// The share of its goal still unpaid at its last look, in thousandths, for a
    /// rollout's score: the quest's own basket when it has one (a rank's score still to
    /// gain over the rank's score; a project's costs unpaid over its costs), else the mean
    /// over the plan's projects, dropped or not. 0: no goal left, or none paid in.
    pub fn goal_left(&self) -> i64 {
        self.unpaid
    }

    /// [`Brain::goal_left`], from the game as it stands.
    fn unpaid(&self, cx: &Cx, dir: &Directives) -> i64 {
        let v = cx.v;
        let share = |id: &str| -> i64 {
            let Some(p) = v.projects.iter().find(|p| p.id == id && !p.completed) else { return 0 };
            let cost: Fx = p.costs.values().copied().sum();
            let left: Fx = p.costs.iter().map(|(res, c)| (*c - p.progress.get(res).copied().unwrap_or(Fx::ZERO)).max(Fx::ZERO)).sum();
            if cost > Fx::ZERO { (left.mul_int(1000) / cost).floor_int() } else { 0 }
        };
        let quest = v.quest.as_ref().filter(|q| q.act.is_none_or(|a| a <= self.acts)).and_then(|q| content().events.iter().find(|e| e.id.as_str() == &*q.id));
        match quest.map(|e| &e.condition) {
            Some(Condition::IdeologyRankAny { rank } | Condition::IdeologyRank { rank, .. }) => {
                if let Some(f) = &cx.e.fund {
                    let all = hh_core::modules::ideology::score_for_rank(&cx.s.rules, *rank);
                    return if all > Fx::ZERO { (f.need.mul_int(1000) / all).floor_int().clamp(0, 1000) } else { 0 };
                }
            }
            Some(Condition::ProjectCompleted { project }) => return share(project),
            _ => {}
        }
        let n = dir.side_by_side.len() as i64;
        if n == 0 {
            0
        } else {
            dir.side_by_side.iter().map(|id| share(id)).sum::<i64>() / n
        }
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
        while b < v.boredom.cap && d - (v.day as i64) < FAR {
            let growth = if started || d >= burnout { phase(d) * scale } else { Fx::ZERO };
            b += (growth + extra) * Fx::from_int(step);
            d += step;
        }
        Fx::from_int(d - v.day as i64)
    }

    fn cx<'a>(&self, s: &'a Session, v: &'a View, dir: &Directives, side: i64) -> Cx<'a> {
        let m = Model::build(s, v, None, None);
        let mut e = Econ::new(s, v, &m, self.demand, self.promoted, self.policy.quiet);
        if !self.promote {
            e.promote.clear();
        }
        e.fund = self.fund(s, v, dir);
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
        Cx { s, v, m, e, n0, st, flow0, goal0, feasible: self.feasible, late_power: self.late_power, slow_makers: self.slow_makers, side, left }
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
        spare - cx.e.step_energy().mul_int(cx.m.processors(n)) - cx.e.tool_energy(cx.side)
    }

    /// A chain bought in order on the model: the days to afford it, its cost, and the
    /// flow once it stands.
    fn eval(cx: &Cx, chain: &[Item]) -> Option<Eval> {
        let mut sim = Sim::new(cx.s, cx.v, &cx.m, &cx.st);
        sim.n = cx.n0.clone();
        let mut fl = cx.flow0.clone();
        let (mut days, mut cost) = (Fx::ZERO, Fx::ZERO);
        let mut done: Vec<String> = Vec::new();
        for it in chain {
            let (d, c) = Self::pay(cx, &mut sim, it, &fl)?;
            days += d;
            cost += c;
            if let Item::Research(id) = it {
                done.push(id.clone());
            }
            fl = cx.e.flow(&sim.m, &sim.n, cx.side, false, &done);
        }
        if cx.feasible && Self::energy_spare(cx, &sim.n) < Self::energy_spare(cx, &cx.n0).min(Fx::ZERO) {
            return None;
        }
        let goal = cx.e.flow(&sim.m, &sim.n, cx.side, true, &done);
        // The gain a day, over the run's days left as they stand: a chain whose steps add
        // boredom (a Data Center's Sell Cloud Compute, 191) shortens the run, and what the
        // run then earns in all is what counts.
        let gain = if fl.bored == cx.flow0.bored || cx.left <= Fx::ZERO {
            fl.credits - cx.flow0.credits
        } else {
            (fl.credits * Self::days_left(cx.s, cx.v, fl.bored) - cx.flow0.credits * cx.left) / cx.left
        };
        Some(Eval { days, cost, goal, gain })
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
            let step_energy = cx.e.step_energy().mul_int(cx.m.processors(&n));
            if short.is_none() && rates[cx.e.energy] < step_energy {
                short = Some(cx.e.energy);
            }
            // Fuel for what the pads would launch: made, not bought.
            if make > 0 && short.is_none() && cx.m.recipe(PAD).is_some_and(|j| n[j] > Fx::ZERO) {
                let sold: Fx = cx.e.goods.iter().filter(|g| g.0 != cx.e.fuel).map(|g| rates[g.0].max(Fx::ZERO).min(cx.e.sat_rate)).sum();
                if rates[cx.e.fuel] < sold * cx.e.fuel_per_pad / cx.e.pad_cap {
                    short = Some(cx.e.fuel);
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
        if let Some(g) = &self.policy.export {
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
                    if owned(PAD) == 0 {
                        // The pad with the good's maker, so what the pad's price asks for
                        // is made on the way.
                        let mk = good.as_ref().and_then(|g| Self::maker(cx, cx.m.idx(g))).filter(|mk| owned(mk) == 0);
                        if must.is_none() {
                            must = Some(Self::chain(cx, std::iter::once(PAD.to_string()).chain(mk).collect(), 1));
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
            if must.is_some() || better.is_some() {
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
        let buildable: Vec<&super::model::Recipe> = cx.m.recipes.iter().filter(|r| r.kind == Kind::Building && (r.open || r.needs.is_some())).collect();
        let pad = buildable.iter().any(|r| r.id == PAD);
        for r in &buildable {
            let id = r.id.clone();
            chains.push(Self::order(cx, std::slice::from_ref(&id)));
            for make in if cx.slow_makers { vec![0u8, 1, 2] } else { vec![0u8, 1] } {
                chains.push(Self::chain(cx, vec![id.clone()], make));
                chains.push(Self::chain(cx, vec![id.clone(), id.clone()], make));
                if pad && r.outs.iter().any(|o| cx.e.goods.iter().any(|g| g.0 == o.0)) {
                    chains.push(Self::chain(cx, vec![PAD.to_string(), id.clone()], make));
                }
            }
        }
        for r in cx.v.research.iter().filter(|r| r.visible && !r.done && crate::agents::buys_research(r.id)) {
            let opens = cx.m.recipes.iter().any(|x| x.needs.as_deref() == Some(&*r.id));
            let scales = content().research.iter().any(|x| x.id.as_str() == &*r.id && matches!(x.effect, Some(hh_core::content::ResearchEffect::Modifier { .. } | hh_core::content::ResearchEffect::BuildingOutputAdd { .. })));
            if opens || scales {
                chains.push(vec![Item::Research(r.id.to_string())]);
            }
        }
        // The research that opens Promote for a good the pads may carry.
        for needs in cx.e.promote.values().filter(|n| !n.is_empty()) {
            chains.push(needs.iter().map(|r| Item::Research(r.clone())).collect());
        }
        chains.sort();
        chains.dedup();
        let debug = std::env::var("PLANNER_DEBUG").is_ok_and(|d| d.parse::<u64>().is_ok_and(|d| d == cx.v.tick || d == u64::from(cx.v.run) * 100_000 + cx.v.day));
        let mut out = Vec::new();
        for chain in chains {
            let Some(ev) = Self::eval(cx, &chain) else { continue };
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
        let mut out: Vec<Proposal> = Vec::new();
        for (chain, ev) in evals {
            let gain = ev.gain;
            if gain <= Fx::ONE.mul_ratio(1, 100) {
                continue;
            }
            let recoup = ev.days + ev.cost / gain;
            if recoup < fits {
                out.push(Proposal { chain: chain.clone(), recoup, why: "growth" });
            }
        }
        out.sort_by(|a, b| a.recoup.cmp(&b.recoup).then(a.chain.len().cmp(&b.chain.len())));
        out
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
    /// nothing): the engine may then decide. The research slot is filled beside it: what
    /// the critical path waits on, else the best growth research.
    /// `side`: processors on the author's side programs but Fund's and the market's;
    /// `funding`: on Fund.
    pub fn propose(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        if self.line > 0 && self.promote && self.policy.export.is_none() {
            let good = content().commands.iter().find_map(|c| if let Some(CommandEffect::Promote { good }) = &c.effect { v.pad_goods.iter().find(|g| *g == good).cloned() } else { None });
            self.policy = Policy { export: good, first: self.line == 1, ..Policy::default() };
        }
        let mut cx = self.cx(s, v, dir, side);
        if cx.e.fund.is_none() && funding > 0 {
            cx.side += funding;
        }
        self.left = cx.left;
        let (text, needs) = self.needs(&cx, dir);
        self.refine(&mut cx, &needs);
        self.income = cx.flow0.credits;
        self.seats = cx.e.fund.as_ref().map(|_| cx.goal0.seats);
        self.land_scale = s.rules.config.module("economy").expect("economy module").fx("land_cost_scaling");
        self.unpaid = self.unpaid(&cx, dir);
        let evals = Self::candidates(&cx);
        let Critical { must, better, waiting } = self.critical(&cx, &needs, &evals);
        let note = format!("goal {}: {} days of {} left, {}/d ({} launches), score {}%/d", text.trim(), self.goal_days.floor_int().min(NEVER), cx.left.floor_int(), cx.flow0.credits.floor_int(), cx.flow0.launch.floor_int(), cx.goal0.score.mul_int(100).floor_int());
        let frozen = self.frozen.is_some_and(|(run, day)| run == v.run && v.day < day);
        let growth = if frozen { Vec::new() } else { self.growth(&cx, &evals) };
        let head_build = |p: &Proposal| matches!(p.chain.first(), Some(Item::Build(_)));
        let pressed = self.goal_days > Fx::ZERO && self.goal_days + Fx::from_int(self.margin) >= cx.left;
        let patience = if self.policy.patient { self.quick * 2 } else { self.quick };
        let quick = growth.iter().find(|g| head_build(g)).is_some_and(|g| g.recoup <= Fx::from_int(patience));
        // The chain under way goes on while its last piece was bought (not on a timed
        // look again: a chain that stalls is chosen afresh) and its next can still be.
        let bought = self.at.as_ref().is_some_and(|at| {
            let now = Self::sig(v);
            at.0 == now.0 && (at.3 != now.3 || at.4 != now.4)
        });
        let kept = std::mem::take(&mut self.kept);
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
            better.filter(|_| pressed || !quick).map(|(chain, _)| Proposal { chain, recoup: Fx::ZERO, why: "critical" })
        };
        let mut offer = Offer { builds: Vec::new(), research: waiting, main_head: false, rest: Vec::new(), note };
        match main {
            Some(p) if head_build(&p) => {
                offer.builds.push(p);
                return offer;
            }
            // Its head is research: science buys it, and the build slot is free meanwhile.
            Some(p) => {
                offer.note = format!("{}; {} [{}]", offer.note, p.why, p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" "));
                offer.research = p.chain.first().map(|x| x.id().to_string());
                offer.main_head = true;
                offer.rest = p.chain.into_iter().skip(1).collect();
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
        for g in growth.into_iter().filter(|g| head_build(g)) {
            if offer.builds.len() < self.forks.max(1) as usize && !offer.builds.iter().any(|o| o.chain.first() == g.chain.first()) {
                offer.builds.push(g);
            }
        }
        if offer.builds.is_empty() || self.forks > 0 {
            offer.builds.push(Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "wait" });
        }
        offer
    }

    /// Takes `pick` of the offer's builds as the standing advice. A fork's "buy nothing"
    /// (`freeze`: days) holds purchases for that long.
    pub fn settle(&mut self, v: &View, offer: &Offer, pick: usize, freeze: Option<u64>) {
        let p = &offer.builds[pick.min(offer.builds.len() - 1)];
        let mut a = Advice { note: format!("{}; {} [{}]", offer.note, p.why, p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" ")), drop: self.dropped.clone(), pause: self.idle.clone(), science_spoken: self.science_spoken, ..Advice::default() };
        if p.chain.is_empty() {
            if let Some(days) = freeze {
                self.frozen = Some((v.run, v.day + days));
            }
        }
        self.kept = if offer.rest.is_empty() { p.chain.iter().skip(1).cloned().collect() } else { offer.rest.clone() };
        a.research = offer.research.clone();
        // Science is bought with credits for a research cheap enough, or one the chain
        // under way opens with while nothing makes science; else it waits on the labs.
        if let Some(r) = a.research.as_deref().and_then(|id| v.research.iter().find(|r| r.id == id)) {
            let short = (r.cost - amount(v, "science")).max(Fx::ZERO);
            let price = v.commands.iter().find(|c| c.id == "buy_science" && c.unlocked).and_then(|c| c.costs.get("credits").copied());
            let made = v.buildings.iter().any(|b| b.active > 0 && b.produces.contains_key("science"));
            a.buy_science = short > Fx::ZERO && price.is_some_and(|p| short * p <= Fx::from_int(self.sci_buy) || (offer.main_head && !made));
        }
        // Credits going to science are not also saved for a building.
        if !a.buy_science {
            if let Some(Item::Build(id)) = p.chain.first() {
                a.target = Some(id.clone());
            }
        }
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
