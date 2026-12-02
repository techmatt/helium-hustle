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
//! The income of a set of buildings ([`Econ::flow`], `econ.rs`) is the model's steady-state solve plus
//! the steps as the author's programs spend them: Fund's seats while a rank is the goal,
//! the market program's processor once a Promote is open, loads for what the pads sell
//! (each good at `demand`, a promoted good at `promoted`, neither faster than launch
//! saturation fades: Promote never offsets it, 191), fuel bought when none is made, the
//! rest on the credit commands the strategy allows, best first, as far as the energy and
//! what the buildings make of their inputs go.
//!
//! **Where each rule is modelled** (this file holds the look's decision: the strategy,
//! the run's days left, growth, the offer; `under/goal.rs` the goal walk and the critical
//! path; `under/chains.rs` chain building and its evaluation; `econ.rs` the income):
//! - a command's pay, energy and boredom a step, Promote and launch saturation: in
//!   `econ.rs`, [`Econ::new`] (the earners) and [`Econ::flow_seated`] (how the steps
//!   are spent);
//! - Fund's seats and what a rank costs: [`Brain::fund`], [`Brain::fund_seats`];
//! - boredom and the run's days left: [`Brain::days_left_capped`];
//! - energy: [`Brain::energy_spare`]; a purchase's price and wait: [`Brain::pay`]
//!   (both `chains.rs`);
//! - what a goal still needs: [`Brain::needs`] (`goal.rs`); which chain is followed:
//!   [`Brain::critical`] (`goal.rs`), [`Brain::growth`], then `propose_inner` and
//!   [`Brain::settle`].
//!
//! `Fx` and integers only. Its numbers are player strategy (knobs), not rules. The one
//! environment variable it reads (`PLANNER_DEBUG`) only prints.

use std::collections::BTreeMap;

use hh_core::content::{content, CommandEffect, Condition, Requirement};
use hh_core::{Fx, Session, View};

use super::econ::{Earner, Econ, Flow, Fund};
use super::model::{Counts, Kind, Model, SCORE};
use super::{Item, Sim};
use crate::agents::author::Directives;
use crate::agents::strategy::Strategy;
use crate::agents::{amount, roles, Knobs};

mod chains;
mod goal;

pub const KNOBS: &[&str] = &["econ", "demand", "promoted", "feasible", "pause_idle", "promo", "late_power", "slow_makers", "quick", "margin", "rank_run", "acts", "replan", "fit", "sci_buy"];

/// Days that stand for "never".
pub(super) const NEVER: i64 = 100_000;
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

/// What the planner offers at a look: the build slot's chain and the research slot.
#[derive(Debug, Clone)]
pub struct Offer {
    pub build: Proposal,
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
    /// The rest of the chain being bought, after the piece the advice names: followed
    /// piece by piece while each is bought within `replan` days (a chain re-chosen at
    /// every piece flipped between making titanium and buying it).
    kept: Vec<Item>,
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
    /// The run's days left from now once the chain stands (its steps' boredom and any
    /// boredom cap it adds counted).
    left: Fx,
    /// The model's stock once the chain stands: what was on hand, what came in over the
    /// wait (to each cap), less what the chain's pieces took.
    st: Vec<Fx>,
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

    /// Against a quest's project out of the run's reach, from the strategy's `goal_from`
    /// percent of the run's expected days (199; Matt's ruling: such a run plays for the
    /// project's least-paid cost, the one it completes on): the chain after which the
    /// least-paid cost's share stands highest at the run's end, by the model. A cost's
    /// share then is what is paid, what the model's stock holds once the chain stands and
    /// what still comes in over the days left from then, over what the project asks.
    /// (The stock over a chain's wait is the model's, held to each store's cap and at the
    /// rates before Fund is seated; with no chain it is today's stock and rates.)
    /// A credit growth chain goes first when buying it first gets that chain sooner.
    /// None when no chain raises it: credit growth goes on.
    fn least_growth(&self, cx: &Cx, evals: &[(Vec<Item>, Eval)], growth: &[Proposal]) -> Option<Proposal> {
        let v = cx.v;
        if !self.hopeless || self.strat.goal_from >= 100 {
            return None;
        }
        let total = v.day as i64 + cx.left.floor_int().max(0);
        if (v.day as i64) * 100 < i64::from(self.strat.goal_from) * total {
            return None;
        }
        let e = v.quest.as_ref().and_then(|q| content().events.iter().find(|e| e.id.as_str() == &*q.id))?;
        let Condition::ProjectCompleted { project } = &e.condition else { return None };
        let p = v.projects.iter().find(|p| p.id == project.as_str() && !p.completed)?;
        // The least share and the shares' sum (each of 1) at the run's end.
        let shares = |fl: &Flow, wait: Fx, left: Fx, st: &[Fx]| -> (Fx, Fx) {
            let days = (left - wait).max(Fx::ZERO);
            let (mut least, mut sum) = (Fx::ONE, Fx::ZERO);
            for (res, cost) in p.costs.iter().filter(|x| *x.1 > Fx::ZERO) {
                let i = cx.m.idx(res);
                let paid = p.progress.get(res).copied().unwrap_or(Fx::ZERO);
                let rate = if i == cx.e.credits { fl.credits } else { fl.made[i] };
                let mut got = st[i].max(Fx::ZERO) + rate.max(Fx::ZERO) * days;
                if let Some(most) = p.max_rates.get(res).copied().filter(|m| *m > Fx::ZERO) {
                    got = got.min(most * left);
                }
                let share = (paid + got).min(*cost) / *cost;
                least = least.min(share);
                sum += share;
            }
            (least, sum)
        };
        let now = shares(&cx.goal0, Fx::ZERO, cx.left, &cx.st);
        let step = Fx::ONE.mul_ratio(1, 10_000);
        let (_, chain, alone) = evals
            .iter()
            // (One that could not stand before the run ends is no chain to buy: its
            // stock would count income from past the run's end.)
            .filter(|(chain, ev)| !chain.is_empty() && ev.days < ev.left)
            .map(|(chain, ev)| (shares(&ev.goal, ev.days, ev.left, &ev.st), chain, ev.days))
            .filter(|(s, _, _)| s.0 >= now.0 + step)
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.len().cmp(&a.1.len())))?;
        let sooner = growth
            .iter()
            .filter(|g| matches!(g.chain.first(), Some(Item::Build(_))))
            .take(5)
            .filter_map(|g| {
                // What both chains name is bought once.
                let mut spare = g.chain.clone();
                let rest = chain.iter().filter(|it| match spare.iter().position(|x| x == *it) {
                    Some(i) => {
                        spare.remove(i);
                        false
                    }
                    None => true,
                });
                let both: Vec<Item> = g.chain.iter().chain(rest).cloned().collect();
                Self::eval(cx, &both).map(|ev| (ev.days, g))
            })
            .filter(|(days, _)| *days + Fx::ONE < alone)
            .min_by_key(|(days, _)| *days)
            .map(|(_, g)| Proposal { chain: g.chain.clone(), recoup: Fx::ZERO, why: "least, growth first" });
        Some(sooner.unwrap_or(Proposal { chain: chain.clone(), recoup: Fx::ZERO, why: "least" }))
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

    /// The way to go on from here. The build slot holds the model's pick (an empty chain:
    /// buy nothing for now). The research slot is filled beside it: the research of the chain
    /// followed (a growth chain's too, while nothing critical is being bought), else what
    /// the critical path waits on, else the best growth research.
    /// `side`: processors on the author's side programs but Fund's and the market's;
    /// `funding`: on Fund.
    pub fn propose(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        let mut offer = self.propose_inner(s, v, dir, side, funding);
        // With the strategy's `learn` (200): a free research slot buys the cheapest
        // research an event of this run showed that no run of the career has bought, so
        // every later run starts with it shown. Content-blind: any such research.
        if self.strat.learn && offer.research.is_none() {
            let c = content();
            let found_this_run = |id: &str| {
                c.research.iter().any(|x| x.id == id && !s.state.career.researched.contains(&x.id) && matches!(x.visible_when, hh_core::content::Visibility::EventCompleted { .. }))
            };
            offer.research = v.research.iter().filter(|r| r.visible && !r.done && !roles::only_a_flag(r.id) && found_this_run(r.id)).min_by_key(|r| r.cost).map(|r| r.id.to_string());
            // (A research slot in use keeps the labs running.)
            if offer.research.is_some() {
                self.idle.retain(|id| !v.building(id).is_some_and(|b| b.produces.contains_key("science")));
            }
        }
        // With the strategy's `rest` (197): while nothing is being bought and no goal
        // still owes credits, the spare steps leave a command that adds boredom for the
        // best that adds none. Credits with no use are not worth the run's days.
        let buying = !offer.build.chain.is_empty() || offer.research.is_some();
        if self.strat.rest && !buying && !self.owes_credits {
            self.fill = self.fill_quiet.clone();
        }
        offer
    }

    fn propose_inner(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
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
        // Against a goal out of reach (199): the chain that most raises the goal's
        // least-paid cost by the run's end, from the strategy's `goal_from` day.
        let main = main.or_else(|| self.least_growth(&cx, &evals, &growth));
        let main = main.or_else(|| growth.first().filter(|g| !pressed && !head_build(g)).cloned());
        // The build slot until something fills it: buy nothing for now.
        let wait = Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "wait" };
        let mut offer = Offer { build: wait, research: waiting, main_head: false, rest: Vec::new(), note };
        let shown = |id: &str| v.research.iter().any(|r| r.id == id && r.visible && !r.done);
        match main {
            Some(p) if head_build(&p) => {
                // A research further down the chain is saved for from now.
                if offer.research.is_none() {
                    offer.research = p.chain.iter().find_map(|x| if let Item::Research(id) = x { Some(id.clone()).filter(|id| shown(id)) } else { None });
                }
                offer.build = p;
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
                    offer.build = Proposal { chain: vec![it], recoup: Fx::ZERO, why: "ahead" };
                    return offer;
                }
                offer.rest = rest;
            }
            None => {}
        }
        // Pressed with nothing critical to buy: the goal's basket takes the income.
        if pressed {
            offer.build = Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "pressed" };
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
        if let Some(g) = growth.into_iter().find(|g| head_build(g)) {
            offer.build = g;
        }
        offer
    }

    /// Takes the offer's build as the standing advice.
    pub fn settle(&mut self, v: &View, offer: &Offer) {
        let p = &offer.build;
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
