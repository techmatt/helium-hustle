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
//! **Where each rule is modeled** (this file holds the look's decision: the strategy,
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
mod propose;

pub const KNOBS: &[&str] = &[
    "econ",
    "demand",
    "promoted",
    "feasible",
    "pause_idle",
    "promo",
    "late_power",
    "slow_makers",
    "quick",
    "margin",
    "rank_run",
    "acts",
    "replan",
    "fit",
    "sci_buy",
];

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
    /// boredom tool that spends science (none at present) waits.
    pub science_spoken: bool,
    /// The research to buy is a step the goal can't move without (`must`): an act's
    /// capstone leaves the science to it (430: seed 4's Telescope took a tenth of every
    /// day's science while Panel Efficiency, its must, waited on that science for
    /// thousands of days).
    pub research_must: bool,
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
    /// That research is a step the goal can't move without (`must`).
    must_research: bool,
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
    /// The first run that goes for the quest's ideology rank (288: run 1, Act 1 being one run).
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
    /// Each land purchase's price step (the view's `land_step`: `land_cost_scaling` at the
    /// talents' `land_cost_growth_mult`, 281), read at each look ([`Brain::settle`]'s land hold).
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
    /// The planner, under every author since 200 (`agents::build` refuses `econ=0`).
    pub fn new(k: &Knobs) -> Brain {
        Brain {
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
            rank_run: k.get("rank_run", 1).max(1) as u32,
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
        }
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
        self.strat.pay_from == 0
            || self.pay_due == Some(v.run)
            || (total > 0 && (v.day as i64) * 100 >= i64::from(self.strat.pay_from) * total)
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
        let Some(Requirement::Research { research }) = c
            .commands
            .iter()
            .find(|x| matches!(&x.effect, Some(CommandEffect::Promote { good: g }) if g == good))
            .map(|x| &x.requires)
        else {
            return Vec::new();
        };
        let mut path = Vec::new();
        if let Some(hh_core::content::Visibility::ResearchPurchased { research: first }) =
            c.research.iter().find(|r| &r.id == research).map(|r| &r.visible_when)
        {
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
    /// (`agents/arc.rs`: Proving Grounds and the rest) stays out of its run.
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
            Some(at) => {
                at.0 != now.0
                    || at.2 != now.2
                    || at.3 != now.3
                    || at.4 != now.4
                    || now.1.saturating_sub(at.1) >= self.replan
            }
            None => true,
        }
    }

    /// Days until boredom ends the run: its growth rate now scaled by the config's phases
    /// (none before Burnout has fired: from the day it does, the second phase's first),
    /// plus `extra` a day from the commands the steps run (191: a command's boredom
    /// counts from day 0 of every run).
    fn days_left(s: &Session, v: &View, extra: Fx) -> Fx {
        Self::days_left_capped(s, v, extra, Fx::ZERO, Fx::ZERO)
    }

    /// [`Brain::days_left`] with `cap_add` more boredom cap and `cut_add` more daily cut (a
    /// chain's Recreation Domes). The buildings owned now cut theirs each day too (361).
    fn days_left_capped(s: &Session, v: &View, extra: Fx, cap_add: Fx, cut_add: Fx) -> Fx {
        let cut = hh_core::modules::boredom::building_relief(&s.rules, &s.state).saturating_add(cut_add);
        let bm = s.rules.config.module("boredom").expect("boredom module");
        let (days, rates) = (bm.int_list("phase_days"), bm.fx_list("phase_rates"));
        // The phase and the engine's escalation past the last phase (1 before it) on
        // boredom's clock (the run's days less Sandbox's), shifted by the projected run day.
        let clock = hh_core::modules::boredom::clock(&s.state) as i64 - v.day as i64;
        let phase =
            |d: i64| days.iter().rposition(|&x| x <= clock + d).and_then(|i| rates.get(i)).copied().unwrap_or(Fx::ONE);
        let per_year = hh_core::modules::boredom::escalation_per_year(&s.rules, &s.state);
        let esc = |d: i64| hh_core::modules::boredom::escalation(&s.rules, per_year, (clock + d).max(0) as u64);
        let now = phase(v.day as i64);
        let started = hh_core::modules::boredom::started(&s.state);
        let burnout = days.get(1).copied().unwrap_or(0) - clock;
        // The view's rate is the last day's (escalated): none at a run's first look.
        // 319: escalation saturates at `Fx::MAX` deep past the last phase (a long run), so the
        // products are checked: one past the range is boredom at its cap at once.
        let scale = match now.checked_mul(esc(v.day as i64)) {
            Some(den) if started && v.day > 0 && den > Fx::ZERO && v.boredom.rate > Fx::ZERO => v.boredom.rate / den,
            _ => Fx::ONE,
        };
        // Act 1 has no cap (288): its run never runs out of days.
        let Some(cap) = v.boredom.cap else { return Fx::from_int(FAR) };
        let mut b = v.boredom.amount;
        let mut d = v.day as i64;
        let step = 10;
        while b < cap + cap_add && d - (v.day as i64) < FAR {
            let growth = if started || d >= burnout {
                match phase(d).checked_mul(esc(d)).and_then(|g| g.checked_mul(scale)) {
                    Some(g) => g,
                    None => break,
                }
            } else {
                Fx::ZERO
            };
            // The daily cut comes off after growth, never below zero (as the engine's).
            match growth.saturating_add(extra).checked_mul(Fx::from_int(step)) {
                Some(x) => b = b.saturating_add(x).saturating_sub(cut.mul_int(step)).max(Fx::ZERO),
                None => break,
            }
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
            .map(|c| {
                c.costs.iter().filter_map(|(res, x)| m.res.iter().position(|r| r == res).map(|i| (i, *x))).collect()
            })
            .unwrap_or_default();
        let n0: Counts = m
            .recipes
            .iter()
            .map(|r| match r.kind {
                Kind::Building => v
                    .buildings
                    .iter()
                    .find(|b| b.id == r.id.as_str())
                    .map_or(Fx::ZERO, |b| Fx::from_int(i64::from(b.owned))),
                _ => Fx::ZERO,
            })
            .collect();
        let st: Vec<Fx> = m.res.iter().map(|id| if id.starts_with('~') { Fx::ZERO } else { amount(v, id) }).collect();
        let flow0 = e.flow(&m, &n0, side, false, &[]);
        let goal0 = e.flow(&m, &n0, side, true, &[]);
        let left = Self::days_left(s, v, flow0.bored);
        Cx {
            s,
            v,
            m,
            e,
            n0,
            st,
            flow0,
            goal0,
            feasible: self.feasible,
            late_power: self.late_power,
            slow_makers: self.slow_makers,
            side,
            left,
            procs: self.strat.procs.min(4) as usize,
            no_tool: dir.no_tool,
        }
    }
}
