//! `author`: the expert's player (`agents::expert`), and hands-off's before its `if`
//! (casual, medium and skilled are the generalist since 221). The planner
//! under it (`planner/under/`) picks what to build and research; the author buys its
//! pick and nothing else, and writes programs from templates. After acting it picks
//! the ticks to its next look, `gap` (`plan_gap`: the soonest its
//! target or next research is affordable, boredom reaches `dream_at`, the pad
//! cools down or a stale run would retire; `min_gap`..`max_gap`). How it writes
//! the main program depends on that gap. How it writes each program, by gap:
//! docs/author.md (the table).
//!
//! With `cond` (default 1; the expert runs 0) and program logic open, the
//! table gives way to condition programs, one text each, saved by name
//! ([`SHIP`], [`DREAM_WATCH`], [`FUND_NAME`], [`MARKET_NAME`], [`BUILD_ORDER`])
//! and loaded back (side programs at each new run, where they keep their
//! lines while without a processor): the main program is [`ship_cycle`]
//! (the hand plan, unsaved, while the target waits on a bought input),
//! Program 2 the [`dream_watch`] on one processor once Dream is unlocked,
//! Program 5 the [`build_order_program`] learned from the last run (rewritten
//! only when a run bought past it; run 1 writes the one-target program).
//!
//! A program is rewritten only when its text changes (a rewrite restarts its
//! pointer), or, for the main plan, to run its due lines again once the
//! pointer has passed into the filler; a plan with nothing due isn't written
//! over one already in its filler. Extra pads carry a good other than He-3
//! that sits at its cap.
//! While looking often, it pauses buildings that eat a material its target is
//! short of, so the stock builds up.
//!
//! It buys the planner's research, funds only the goal's projects (a plan phase's
//! side-by-side ones at the caps, credits past the phase's `reserve`, science only
//! when no research waits; else the act's capstone from what is on hand), and
//! retires once the run has bought nothing for `stale_days` days. docs/author.md
//! says the same.
//!
//! A plan's phase and the `commit` knob steer it through [`Directives`] (labs, a
//! build order, research, funding, Dream held, market, pads, program order); each
//! one set changes the rules above where its doc says. Unset, they change nothing.

use std::collections::BTreeMap;

use hh_core::state::{Amount, Clause, Cmp, Condition, Entry, Join, Joined, Op, Reading, Verb};
use hh_core::view::PadView;
use hh_core::{Action, Fx, View};

use super::builder::Builder;
use super::buy::{buy_land_for, try_buy};
use super::planner::under::{Advice, Brain};
use super::roles;

mod directives;
mod plan_follow;
mod templates;
use super::{
    amount, at_cap, cap, command_cost, command_unlocked, credits_price, made, pad_takes, rate, starved_inputs, Agent,
    Knobs, Player,
};
pub use directives::Directives;
use directives::BANK_LABS;
use templates::*;

pub const KNOBS: &[&str] = &[
    "buys",
    "dream_at",
    "stale_days",
    "fund",
    "market",
    "hand_gap",
    "loads",
    "pause",
    "wait_demand",
    "min_gap",
    "max_gap",
    "construct",
    "cond",
    "diversify",
    "ship_loads",
    "fill",
    "dream_fill",
    "commit",
    "fund_procs",
    "tool",
    "promote",
    "appease",
];

/// Library names of the condition programs (`cond`): one saved copy each,
/// loaded back at every new run.
pub(crate) const SHIP: &str = "ship";
pub(crate) const DREAM_WATCH: &str = "dream watch";
pub(crate) const BUILD_ORDER: &str = "build order";
pub(crate) const FUND_NAME: &str = "fund";
pub(crate) const MARKET_NAME: &str = "market";

/// The projects the author may fund, in order (order only breaks ties); of them it
/// funds only the goal's (`Author::projects`).
pub(crate) const PROJECTS: &[&str] = &[
    "blueprint_archive",
    "conditional_logic",
    "deep_space_telescope",
    "artificial_cognition",
    "lunar_cartography",
    "foundation_grant",
    "ai_consciousness",
    "research_archive",
    "power_exchange",
    "speculator_dossier",
    "market_cornering",
];

/// Act-ending capstones (177), each with the quest it completes: while that quest
/// is not yet done, funded before the other non-`run` projects, from what is on
/// hand. A later timeline's rebuild is not one.
/// 258: Artificial Cognition, Act 2's economic goal (2.2), is funded the same way.
pub(crate) const CAPSTONES: &[(&str, &str)] =
    &[("deep_space_telescope", "qdeep_space_telescope"), ("artificial_cognition", "qartificial_cognition")];

/// Whether project `id` is a capstone whose quest is still open.
pub(crate) fn is_capstone(v: &View, id: &str) -> bool {
    CAPSTONES.iter().any(|(p, q)| *p == id && !v.completed_quests.contains(q))
}

/// Days a capstone's take of what is on hand is spread over (strategy, 177).
const CAPSTONE_DAYS: i64 = 10;

/// What a capstone still takes during a plan's build-out (178): what the build-out's
/// buildings don't cost much of (science), and circuits, which the labs would otherwise
/// eat (strategy).
const BUILD_OUT_TAKES: &[&str] = &["science", "circuits"];

/// Dream's fuel (what a Dream step spends beside energy: content): its maker is bought
/// first while the fuel on hand is under `DREAM_FUEL_LOW` and nothing makes it (strategy, 180).
const DREAM_FUEL_LOW: i64 = 5;

/// Days without build-out progress after which a plan's build-out stops holding a
/// capstone back (strategy, 178; the author's own stale-run days).
const BUILD_STALL_DAYS: u64 = 300;

/// Ideology axes in funding order (strategy; each axis's rank project is
/// [`roles::rank_project`]'s). Not the `commit` knob's numbering: that is
/// `hh_core::content::AXES`'s order (`agents::axis_knob`: 1 Nationalist, 2 Humanist,
/// 3 Rationalist).
pub(crate) const AXES: &[&str] = &["humanist", "rationalist", "nationalist"];

/// Tradeable goods by base value, dearest first (ties by id): the shipments config's
/// `base_values`, as the generalist reads them (the view shows no prices).
fn dearest(r: &hh_core::Rules) -> Vec<String> {
    let values = r.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
    let mut goods: Vec<(String, Fx)> = values.into_iter().collect();
    goods.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    goods.into_iter().map(|(g, _)| g).collect()
}

/// The pads' fuel (a resource: the engine's fixed id, `shipments.rs`).
const FUEL_RES: &str = super::planner::model::FUEL;

pub(crate) const MAIN: usize = 0;
pub(crate) const DREAM: usize = 1;
pub(crate) const FUND: usize = 2;
pub(crate) const MARKET: usize = 3;
pub(crate) const BUILD: usize = 4;

pub struct Author {
    /// The plan phase's and the axis's goals.
    dir: Directives,
    /// Only its `horizon` is read (sparse looks; the author buys through
    /// [`try_buy`] and [`buy_land_for`], never its scores).
    b: Builder,
    buys: u32,
    dream_at: i64,
    stale_days: u64,
    fund: bool,
    market: bool,
    /// Writes the construction program (Program 5) once the game allows it.
    construct: bool,
    /// Buildings built this run at the last look, and the day that count last rose.
    built: u32,
    built_day: u64,
    run: u32,
    hand_gap: u64,
    loads: u32,
    /// The ship cycle's loads a batch ([`ship_cycle`]), and the filler's count
    /// a loop in the ship cycle (`fill`) and the Dream watch (`dream_fill`):
    /// each `if` costs its tab a day (rev 19; 430), so a longer filler spends fewer on
    /// guards (and dreams less often in the watch).
    ship_loads: i64,
    fill: u32,
    dream_fill: u32,
    min_gap: u64,
    max_gap: u64,
    /// The ticks to its next look, chosen at this one.
    gap: u64,
    /// (406) The launch hold was on at the last look: it stays on while the pad still waits
    /// on its energy (the held rate alone would end it before the launch).
    held: bool,
    income: super::Income,
    pause: bool,
    wait_demand: bool,
    last_note: String,
    /// Writes condition programs (once program logic is open): the ship
    /// cycle, the Dream watch and the build order, kept in the library.
    cond: bool,
    /// This run's purchases as seen look to look: each building's count, and
    /// each rise in order (`(building, owned after)`).
    seen_run: u32,
    owned: BTreeMap<String, u32>,
    order: Vec<(String, u32, Vec<Bridge>)>,
    /// Per building, the buyable inputs of its price that no building made
    /// or that were short at the last look ([`Bridge`]).
    unmade: BTreeMap<String, Vec<Bridge>>,
    /// The build order program, from the last run that bought past what it
    /// covers, and how many of that run's purchases its lines cover (64
    /// lines may stop short of them all).
    plan: Vec<Entry>,
    plan_from: usize,
    /// The plan it runs (`plan.rs`): its phase's choices set on `dir` each look.
    run_plan: Option<super::plan::Plan>,
    /// The stale-run days without a plan's (the `stale_days` knob).
    own_stale: u64,
    /// The run and plan phase seen at the last look and the build-out's best progress in
    /// them (a new high, not any change).
    out_seen: (u32, Option<usize>),
    out_best: u32,
    /// The capstone's stall clock (`BUILD_STALL_DAYS` count from it; 178: a build-out
    /// that stops progressing stops holding a capstone back): the day the build-out last
    /// grew or its phase began.
    grew_day: u64,
    /// The planner under the author (189; always, 200): what to build and research
    /// ([`Author::consult`]).
    brain: Brain,
    /// The `tool` knob at 0 (191): no boredom tool, whatever the planner's strategy.
    no_tool: bool,
    /// The strategy each run plays (197; `agents/strategy.rs`), by run number.
    pub strategies: BTreeMap<u32, super::strategy::Strategy>,
    /// The run whose strategy the note last named, and that strategy until the note takes it.
    strategy_run: u32,
    strategy_note: String,
    /// ATLAS's Insight rate (317, copied from the generalist's 307 behavior; `appease=N`,
    /// percent of his ask, 120 by default, 0 pays nothing: [`super::appease_atlas`]).
    appease: u32,
}

impl Author {
    pub fn new(k: &Knobs) -> Self {
        let min_gap = k.get("min_gap", 1).max(1) as u64;
        let b = Builder::new(k);
        Author {
            // `diversify` (default 0): the directive of that name, for the debug
            // autopilot, whose boosted runs fill no cap with the plain rule's goods.
            dir: Directives {
                diversify: k.get("diversify", 0) != 0,
                // `commit` (130): one axis (1 Nationalist, 2 Humanist, 3
                // Rationalist), funded on `fund_procs` processors (default 2).
                fund_procs: k.get("fund_procs", 2).clamp(1, 64) as u32,
                commit: super::axis_knob(k.get("commit", 0)).map(String::from),
                // `tool` and `promote` (191, default 1): 0 plays without any boredom
                // tool, without Promote.
                no_tool: k.get("tool", 1) == 0,
                no_promote: k.get("promote", 1) == 0,
                ..Directives::default()
            },
            b,
            buys: k.get("buys", 3).max(1) as u32,
            dream_at: k.get("dream_at", 60).clamp(0, 100),
            stale_days: k.get("stale_days", 300).max(1) as u64,
            fund: k.get("fund", 1) != 0,
            market: k.get("market", 1) != 0,
            construct: k.get("construct", 1) != 0,
            built: 0,
            built_day: 0,
            run: 0,
            hand_gap: k.get("hand_gap", 60).max(0) as u64,
            loads: k.get("loads", 20).clamp(1, 1000) as u32,
            ship_loads: k.get("ship_loads", 2).clamp(1, 100),
            fill: k.get("fill", 8).clamp(1, 1000) as u32,
            dream_fill: k.get("dream_fill", 1).clamp(1, 1000) as u32,
            min_gap,
            max_gap: (k.get("max_gap", 10).max(1) as u64).max(min_gap),
            gap: min_gap,
            held: false,
            income: super::Income::default(),
            pause: k.get("pause", 1) != 0,
            wait_demand: k.get("wait_demand", 0) != 0,
            last_note: String::new(),
            cond: k.get("cond", 1) != 0,
            seen_run: 0,
            owned: BTreeMap::new(),
            order: Vec::new(),
            unmade: BTreeMap::new(),
            plan: Vec::new(),
            plan_from: 0,
            run_plan: None,
            own_stale: k.get("stale_days", 300).max(1) as u64,
            out_seen: (0, None),
            out_best: 0,
            grew_day: 0,
            // One player (200): the planner always plays under the author, whatever the
            // `econ` knob says (the plain author, its builder weights and research lists,
            // is gone; `agents::build` refuses `econ=0`).
            brain: Brain::new(k),
            no_tool: k.get("tool", 1) == 0,
            strategies: BTreeMap::new(),
            strategy_run: 0,
            strategy_note: String::new(),
            appease: k.get("appease", 120).clamp(0, 400) as u32,
        }
    }

    /// Plays `plan` (the plan-runner).
    pub fn with_plan(mut self, plan: super::plan::Plan) -> Self {
        self.run_plan = Some(plan);
        self
    }

    /// What fills the main program's spare steps. Under the planner (197), the credit
    /// command its model picked at its last look from the ones its strategy allows
    /// ([`Brain::filler`]; before its first look, the command that spends nothing).
    /// A fixed script's: the credit earner.
    fn filler(&self) -> String {
        if self.dir.only {
            return roles::earner().to_string();
        }
        self.brain.filler().unwrap_or(roles::rest()).to_string()
    }

    /// The planner's standing advice.
    fn advice(&self) -> &Advice {
        self.brain.advice()
    }

    /// Asks the planner (189) what to build and research when its advice is stale, under
    /// the run's strategy (197: found offline; nothing is rolled out here).
    fn consult(&mut self, p: &mut Player) {
        let brain = &mut self.brain;
        let run = p.view().run;
        let strat = super::strategy::for_run(&self.strategies, run).cloned().unwrap_or_default();
        if brain.apply(&strat) || self.strategy_run != run {
            self.strategy_run = run;
            self.strategy_note = strat.label();
        }
        self.dir.no_tool = self.no_tool || !strat.tool;
        if brain.stale(p.view()) {
            let v = p.view().clone();
            // Processors off the main program: Fund's, and the other side programs' (the
            // market's is the model's to count).
            let (main, _) = self.dir.program_slots(v.programs.len());
            let seated = |keep: &dyn Fn(usize) -> bool| -> i64 {
                v.programs
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != main && keep(*i))
                    .map(|(_, x)| i64::from(x.processors))
                    .sum()
            };
            let (side, funding) = (seated(&|i| i != FUND && i != MARKET), seated(&|i| i == FUND));
            let offer = brain.propose(p.session(), &v, &self.dir, side, funding);
            brain.settle(&v, &offer);
        }
        self.dir.buy_science = brain.advice().buy_science;
    }

    /// Notes purchases since the last look. At a new run, a last run that
    /// bought more than the build order covers rewrites it (the order fell
    /// short); otherwise the saved one stands.
    pub(crate) fn track(&mut self, v: &View) {
        if !self.cond {
            return;
        }
        if v.run != self.seen_run {
            if self.seen_run != 0 && self.order.len() > self.plan_from {
                let filler = self.filler();
                let filler: &str = &filler;
                // What it covers (the line cap may cut it short): a later run
                // that buys past that rewrites it.
                (self.plan, self.plan_from) = build_order_program(v, &self.order, filler);
            }
            self.seen_run = v.run;
            self.order.clear();
            self.owned = v.buildings.iter().map(|b| (b.id.to_string(), b.owned)).collect();
        } else {
            for b in &v.buildings {
                let had = self.owned.get(b.id).copied().unwrap_or(0);
                let bridged = self.unmade.get(b.id).cloned().unwrap_or_default();
                for n in had + 1..=b.owned {
                    self.order.push((b.id.to_string(), n, bridged.clone()));
                }
                self.owned.insert(b.id.to_string(), b.owned);
            }
        }
        // Each building's buyable inputs that nothing makes now or that are
        // short of its price: the purchase seen at the next look may have
        // needed them bought. (Remembering an input short at any look since
        // the last purchase bought more and earned less: dev seeds 1-8.)
        self.unmade = v
            .buildings
            .iter()
            .map(|b| {
                let res = roles::input_bridges()
                    .iter()
                    .filter_map(|&(r, cmd)| {
                        let rich = credits_price(b) + command_cost(v, cmd, "credits");
                        b.cost
                            .get(r)
                            .filter(|&&n| n > Fx::ZERO && (!made(v, r) || amount(v, r) < n))
                            .map(|&n| (r.to_string(), n, rich))
                    })
                    .collect();
                (b.id.to_string(), res)
            })
            .collect();
    }

    /// Whether a plan's build-out holds an open capstone back (178). One that hasn't moved
    /// for `BUILD_STALL_DAYS` no longer does (a build order short of a building it couldn't
    /// reach, a Fabricator without ice or land, kept the Telescope at its science alone for
    /// 15 runs).
    fn building_out(&self, v: &View) -> bool {
        self.dir.building_out(v) && v.day.saturating_sub(self.grew_day) < BUILD_STALL_DAYS
    }

    /// Whether an open capstone this player funds still owes credits (180).
    fn capstone_owes_credits(&self, v: &View) -> bool {
        self.dir.capstone_funded(v)
            && v.projects.iter().any(|x| {
                x.unlocked
                    && !x.completed
                    && is_capstone(v, x.id)
                    && x.costs
                        .get("credits")
                        .is_some_and(|c| x.progress.get("credits").copied().unwrap_or(Fx::ZERO) < *c)
            })
    }

    /// Pauses buildings that eat a material the target is short of (regolith,
    /// ice, titanium, circuits), so the stock can build up; runs everything
    /// else at full. At sparse looks (`sparse`) it also pauses a building whose
    /// every product sits at its cap, with no pad taking it and no building
    /// eating it, while another building is short of an input it eats: three
    /// Smelters at a full titanium store ate the regolith 1.3's Refinery needed
    /// for a whole look (154). Never a power maker.
    /// (406) While `hold` (a launch waits on its energy, `launch_energy_short`), every maker
    /// with energy upkeep pauses too, so the launch's energy gathers.
    fn pause_for(&self, p: &mut Player, target: Option<&str>, sparse: bool, hold: bool) {
        let v = p.view();
        // The inputs a starved building is actually short of.
        let starved = starved_inputs(v);
        let eaten = |res: &str| v.buildings.iter().any(|x| x.owned > 0 && x.upkeep.contains_key(res));
        let wasted = |b: &hh_core::view::BuildingView| {
            sparse
                && !b.produces.is_empty()
                && !b.produces.contains_key("energy")
                && b.produces.keys().all(|r| at_cap(v, r) && !pad_takes(v, r) && !eaten(r))
                && b.upkeep.keys().any(|r| r != "energy" && starved.contains(&r.as_str()))
        };
        let short: Vec<String> = target
            .and_then(|t| v.building(t))
            .map(|b| {
                b.cost
                    .iter()
                    .filter(|(res, need)| *res != "credits" && *res != "energy" && amount(v, res) < **need)
                    .map(|(res, _)| res.clone())
                    .collect()
            })
            .unwrap_or_default();
        // An open capstone's unpaid costs (178): a building eating one the capstone is
        // taking now ([`BUILD_OUT_TAKES`] alone during a build-out) whose every product the
        // capstone no longer needs pauses, so its input goes to the capstone (Research Labs
        // ate the circuits the Telescope waited on for runs; gated also on no research
        // wanting science, they never paused: some research always waits).
        let building_out = self.building_out(v);
        let unpaid: Vec<&str> = v
            .projects
            .iter()
            .filter(|x| self.dir.capstone_funded(v) && x.unlocked && !x.completed && is_capstone(v, x.id))
            .flat_map(|x| {
                x.costs
                    .iter()
                    .filter(|(r, c)| x.progress.get(*r).copied().unwrap_or(Fx::ZERO) < **c)
                    .map(|(r, _)| r.as_str())
            })
            .collect();
        let feeds_capstone = |b: &hh_core::view::BuildingView| {
            !unpaid.is_empty()
                && !b.produces.is_empty()
                && b.upkeep
                    .keys()
                    .any(|r| unpaid.contains(&r.as_str()) && (!building_out || BUILD_OUT_TAKES.contains(&r.as_str())))
                && b.produces.keys().all(|r| !unpaid.contains(&r.as_str()))
        };
        // Once the capstone owes no credits (outside a build-out), a building eating an input
        // that a maker of one of its unpaid costs needs, where every owned copy running would
        // eat more of it than the owned buildings make, pauses, when none of what it makes is
        // an unpaid cost, any input of those makers, or a power maker's input: credits have no use left, so the input goes to the
        // capstone's makers. (430: seed 4's four Refineries ate the regolith its Smelters and
        // Fabricator starved for, its Labs then starved of circuits, and the Telescope sat at
        // no science or circuits for 38,000 days with 80,000 credits on hand.) By owned
        // counts, not this tick's starving, so it holds while they are paused.
        let full = |res: &str, of: fn(&hh_core::view::BuildingView) -> &hh_core::content::Amounts| -> Fx {
            v.buildings.iter().map(|b| of(b).get(res).copied().unwrap_or(Fx::ZERO).mul_int(i64::from(b.owned))).sum()
        };
        let contested = |res: &str| full(res, |b| b.upkeep) > full(res, |b| b.produces);
        let owes_credits = self.capstone_owes_credits(v);
        // Every input of an owned maker of an unpaid cost, contested or not, and every input of
        // an owned power maker: a building making one of these never pauses here (a Smelter
        // making a Foundry's titanium, a Refinery fueling a Fusion Plant), or the pause, held by
        // owned counts, would starve what it means to feed.
        let feeder_needs: Vec<&str> = if owes_credits || building_out || unpaid.is_empty() {
            Vec::new()
        } else {
            v.buildings
                .iter()
                .filter(|b| b.owned > 0 && b.produces.keys().any(|r| unpaid.contains(&r.as_str())))
                .flat_map(|b| b.upkeep.keys().map(String::as_str))
                .filter(|r| *r != "energy")
                .collect()
        };
        let feeder_inputs: Vec<&str> = feeder_needs.iter().copied().filter(|r| contested(r)).collect();
        let feeds_power = |r: &str| {
            v.buildings.iter().any(|o| o.owned > 0 && o.produces.contains_key("energy") && o.upkeep.contains_key(r))
        };
        let crowds_capstone = |b: &hh_core::view::BuildingView| {
            !feeder_inputs.is_empty()
                && !b.produces.is_empty()
                && !b.produces.contains_key("energy")
                && b.produces.keys().all(|r| {
                    let r = r.as_str();
                    !unpaid.contains(&r) && !feeder_needs.contains(&r) && !feeds_power(r)
                })
                && b.upkeep.keys().any(|r| feeder_inputs.contains(&r.as_str()))
        };
        let sets: Vec<Action> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0)
            .filter_map(|b| {
                // The planner's idle makers (189): every product unwanted now.
                let idle = self.advice().pause.iter().any(|id| id == b.id);
                let eats_energy =
                    !b.produces.is_empty() && !b.produces.contains_key("energy") && b.upkeep.contains_key("energy");
                let pause = (self.pause && b.upkeep.keys().any(|res| short.contains(res)))
                    || (hold && eats_energy)
                    || wasted(b)
                    || feeds_capstone(b)
                    || crowds_capstone(b)
                    || idle;
                let want = if pause { 0 } else { b.owned };
                (b.active != want).then(|| Action::SetActive { building: b.id.to_string(), active: want })
            })
            .collect();
        for a in sets {
            let _ = p.apply(&a);
        }
    }

    /// Builds toward the target, and nothing else (the planner's pick is the only one).
    /// Returns the target.
    fn build(&mut self, p: &mut Player) -> Option<String> {
        let mut target = None;
        if self.dir.only && !self.dir.building_out(p.view()) {
            return None;
        }
        // Dream's fuel (180): a committed plan-runner holding boredom with Dream buys a
        // Refinery first when nothing makes He-3 (a Nationalist at rank 5 had Dream and no
        // He-3, the builder's target a panel, then depots, until boredom ended the run).
        if self.dir.commit.is_some()
            && self.dir.sustain
            && self.dir.planned
            && command_unlocked(p.view(), roles::dream())
        {
            let v = p.view();
            let fuel: Option<String> = v
                .commands
                .iter()
                .find(|c| c.id == roles::dream())
                .and_then(|c| c.costs.keys().find(|r| *r != "energy").cloned());
            if let Some(fuel) = fuel {
                if !v.buildings.iter().any(|b| b.owned > 0 && b.produces.contains_key(&fuel))
                    && amount(v, &fuel) < Fx::from_int(DREAM_FUEL_LOW)
                {
                    try_buy(p, roles::maker(&fuel));
                }
            }
        }
        // An open capstone's credits come before the builder's own picks (180): once the
        // phase's build order is done (or stalled), nothing more is bought while the capstone
        // it funds still owes credits. The fallback builder spent run 3's credits on
        // ever-dearer depots and panels: a Rationalist run 3 earned 8,846 and paid 552.
        if !self.dir.build.is_empty() && !self.building_out(p.view()) && self.capstone_owes_credits(p.view()) {
            return None;
        }
        let sparse = self.b.sparse();
        for _ in 0..self.buys {
            let v = p.view();
            let found = self.reachable_target(v);
            target = found.clone();
            let Some(t) = found else { break };
            // Committed or planned: nothing bought into the projects' bank, but
            // labs and a plan's build order (131, 147).
            let may_buy = |v: &View, id: &str| {
                v.building(id).is_some_and(|b| {
                    (b.id == roles::maker("science") && b.owned < BANK_LABS.max(self.dir.labs))
                        || self.dir.builds_first(b.id, b.owned)
                        || self.dir.keeps_bank(v, &b.cost)
                })
            };
            if !may_buy(v, &t) {
                break;
            }
            if try_buy(p, &t) {
                // The planner's next pick stands on what was just bought.
                self.consult(p);
                continue;
            }
            // A price part no owned building makes and no command buys: its maker first
            // (317: a Research Lab's circuits in a launch-only Act 2 economy walled quest
            // 2.1 for a whole timeline, the planner's model not seeing circuits unmade).
            let wall = {
                let v = p.view();
                v.building(&t).and_then(|b| {
                    b.cost
                        .iter()
                        .find(|(r, n)| {
                            r.as_str() != "credits"
                                && amount(v, r) < **n
                                && roles::buy(r).is_empty()
                                && !v.buildings.iter().any(|x| x.owned > 0 && x.produces.contains_key(r.as_str()))
                        })
                        .map(|(r, _)| roles::maker(r))
                })
            };
            if let Some(m) = wall.filter(|m| !m.is_empty() && *m != t) {
                if may_buy(p.view(), m) && try_buy(p, m) {
                    self.consult(p);
                    continue;
                }
                // Not affordable yet (or the bank's): the maker is the look's target, so the programs'
                // bridge buys its own bought inputs (the Fabricator's ice).
                target = Some(m.to_string());
                break;
            }
            // At sparse looks land is a step of the chain (171): bought once credits cover
            // the land alone, then the step tried again.
            if sparse && buy_land_for(p, &t) && try_buy(p, &t) {
                continue;
            }
            // The planner's pick is the only one: nothing else from spare credits.
            break;
        }
        target
    }

    /// The planner's pick (189), with the directives' own firsts (a tactic's target, the
    /// committed Nationalist's Recreation Dome) ahead of it; no builder weights. A
    /// building over a cap is skipped (the planner resolves its own chains).
    /// A fixed script (a plan phase's `only`, 189: the reference opening) plays its build
    /// order's next entry instead.
    fn reachable_target(&self, v: &View) -> Option<String> {
        let picks = if self.dir.only { None } else { self.advice().target.clone() };
        let mut ranked: Vec<(String, i64)> = picks.into_iter().map(|t| (t, 1)).collect();
        self.dir.rank_target(v, &mut ranked);
        ranked
            .into_iter()
            .find(|(id, s)| *s > 0 && v.building(id).is_some_and(|b| b.unlocked && !over_cap(v, b)))
            .map(|(id, _)| id)
    }

    /// The research it wants next: the planner's pick (189), or a fixed script's next.
    fn next_research<'v>(&self, v: &'v View) -> Option<&'v hh_core::view::ResearchView> {
        let open = |id: &str| v.research.iter().find(|r| r.id == id && r.visible && !r.done);
        if self.dir.only {
            return self.dir.first_research.iter().find_map(|id| open(id));
        }
        self.advice().research.as_deref().and_then(open)
    }

    fn research(&self, p: &mut Player) {
        let v = p.view();
        if let Some(r) = self.next_research(v) {
            if r.affordable {
                let a = Action::Research { research: r.id.to_string() };
                let _ = p.apply(&a);
            }
        }
    }

    /// Science still short of the next research wanted (a plan's `science`, 148),
    /// whole units rounded up, while Buy Science is open.
    fn science_for_research(&self, v: &View) -> Option<u32> {
        let r = self.next_research(v)?;
        let short = (r.cost - amount(v, "science")).ceil_int();
        (short > 0 && command_unlocked(v, roles::buy("science"))).then_some(short as u32)
    }

    /// Science is spoken for while research worth it is visible and unbought.
    fn science_wanted(&self, v: &View) -> bool {
        self.next_research(v).is_some()
    }

    fn projects(&self, p: &mut Player) {
        let v = p.view();
        // Under a strategy (197), nothing is paid in before its `pay_from` day but what a
        // full store would spill (below). (Paying everything but credits meanwhile, or a
        // tenth of a full store a day, took what later pieces of a chain needed: both
        // read worse.)
        let waiting = !self.brain.paying(v);
        if self.dir.only {
            let stops: Vec<Action> = v
                .projects
                .iter()
                .flat_map(|o| o.rates.iter().filter(|(_, r)| **r > Fx::ZERO).map(move |(res, _)| (o.id, res)))
                .map(|(id, res)| Action::SetProjectRate {
                    project: id.to_string(),
                    resource: res.clone(),
                    rate: Fx::ZERO,
                })
                .collect();
            for a in stops {
                let _ = p.apply(&a);
            }
            return;
        }
        // The side-by-side ones together; else the cheapest movable open `run` project
        // (its reward is live for the rest of this run) beside the capstone.
        let open: Vec<&hh_core::view::ProjectView> = PROJECTS
            .iter()
            .filter_map(|id| v.projects.iter().find(|p| p.id == *id))
            .filter(|p| p.unlocked && !p.completed)
            // Under the planner (189) only the goal's projects: the plan phase's and the
            // act's capstone. Another's credits and science are the goal's.
            .filter(|p| self.dir.side(p.id) || is_capstone(v, p.id))
            .collect();
        // Every cost must be able to move: on hand, or made by a building.
        // Committed: Blueprint Archive and Lunar Cartography side by side, at
        // the cap, while either is open (131: about 70 days from the bank).
        let parallel: Vec<&hh_core::view::ProjectView> = open.iter().filter(|p| self.dir.side(p.id)).copied().collect();
        // An act's capstone (177: the Telescope, the quest's own goal) once open
        // comes before the order's other projects (none has run scope since 246).
        let capstone = open.iter().find(|p| is_capstone(v, p.id)).copied();
        let chosen: Vec<&hh_core::view::ProjectView> = if !parallel.is_empty() {
            parallel.clone()
        } else {
            capstone.or_else(|| open.first().copied()).into_iter().collect()
        };
        if chosen.is_empty() {
            return;
        }
        let advice = self.advice();
        let plan_research_waits = self.science_wanted(v);
        // The planner's pending purchase (189) is a build-out too: a project takes nothing
        // its price asks for.
        let growing = advice.growing;
        let held = |res: &str| advice.growing && advice.hold.contains_key(res);
        let out_takes = |res: &str| !held(res);
        let building_out = self.building_out(v) || growing;
        let mut want = Vec::new();
        // Every chosen project is side by side or the capstone (the filter on `open`), so
        // each funds whether or not its every cost can move (147 found the rates flapping
        // on and off every look; fixed for every player, 148).
        for proj in &chosen {
            let capstone = is_capstone(v, proj.id);
            for res in proj.costs.keys() {
                let max = proj.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let rate = if capstone {
                    // A capstone takes what is on hand spread over `CAPSTONE_DAYS`
                    // (about a look's gap), so the run's own production funds it and
                    // the economy still grows (177: at the caps from a run's first day
                    // it took every credit and bar of titanium and the run never built;
                    // at half a cap, circuits the labs use never qualified; credits only
                    // past the target's price never moved, the builder always having a
                    // next target; nor from all on hand, a look's purchases coming
                    // first): credits at the most a day, so each day's drain takes the
                    // day's income before the next look's purchases.
                    let spare = amount(v, res).max(Fx::ZERO).mul_ratio(1, CAPSTONE_DAYS);
                    let share = (!self.dir.capstone_share.is_empty())
                        .then(|| i64::from(self.dir.capstone_share.get(res).copied().unwrap_or(0)));
                    match res.as_str() {
                        // (430) A research the goal can't move without keeps the science.
                        "science" if advice.research_must && plan_research_waits => Fx::ZERO,
                        // A `share` phase's wanted research waiting, Fund's
                        // and the tool's included, keeps the science (186: at a full science
                        // share run 3 never bought Propellant Synthesis, so never an Ice
                        // Extractor, and its Fabricators starved of ice).
                        "science" if share.is_some() && plan_research_waits => Fx::ZERO,
                        // A plan's `share` (183): its percent of the surplus, in place of
                        // the rules below; during the build-out still only what it spares
                        // (`BUILD_OUT_TAKES`: taking credits from a run's first day starved
                        // its Blueprints and buildings, a humanist run 3 funding credits alone).
                        r if share.is_some() && building_out && !out_takes(r) => Fx::ZERO,
                        _ if share.is_some() => spare.mul_ratio(share.unwrap_or(0), 100).min(max),
                        // A plan's build-out first (178): while its phase's labs or build
                        // order are short, the capstone takes only spare science and
                        // circuits (`BUILD_OUT_TAKES`), and the run grows the economy it
                        // is then funded from.
                        r if building_out && out_takes(r) => spare.min(max),
                        _ if building_out => Fx::ZERO,
                        "credits" => max,
                        _ => spare.min(max),
                    }
                } else {
                    // Side by side (the only other kind chosen).
                    match res.as_str() {
                        // The planner's research waiting keeps the science (170: a
                        // project's share of it over a casual gap left run 1 at the
                        // Blueprints wherever 1.4 opened the projects first).
                        "science" if plan_research_waits => Fx::ZERO,
                        "science" => max,
                        // All on hand, at most the cap (they come before the next
                        // building, 131); credits past the plan's `reserve`.
                        r if held(r) => Fx::ZERO,
                        "credits" => {
                            let keep = Fx::from_int(i64::from(self.dir.reserve.unwrap_or(0)));
                            (amount(v, "credits") - keep).max(Fx::ZERO).min(max)
                        }
                        _ => max,
                    }
                };
                // Before the strategy's `pay_from` day: only what a store within a tenth of
                // its cap would spill, at the rate the model says the buildings make it
                // (the stock itself stays), and never what the pending purchase asks for.
                let rate = if waiting {
                    let full = cap(v, res).is_some_and(|c| amount(v, res).mul_int(10) >= c.mul_int(9));
                    let made = self.brain.made(res);
                    if full && !held(res) {
                        made.max(Fx::ZERO).min(max)
                    } else {
                        Fx::ZERO
                    }
                } else {
                    rate
                };
                if proj.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    want.push(Action::SetProjectRate { project: proj.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        // Rates left on other projects stop.
        for other in v.projects.iter().filter(|o| !chosen.iter().any(|c| c.id == o.id)) {
            for (res, r) in &other.rates {
                if *r > Fx::ZERO {
                    want.push(Action::SetProjectRate {
                        project: other.id.to_string(),
                        resource: res.clone(),
                        rate: Fx::ZERO,
                    });
                }
            }
        }
        for a in want {
            let _ = p.apply(&a);
        }
    }

    /// Extra pads carry a good at its cap (not He-3, not the target's).
    fn pads(&self, p: &mut Player, target: Option<&str>) {
        let order = dearest(&p.session().rules);
        let v = p.view();
        let mut sets = Vec::new();
        if self.dir.diversify {
            // Goods with a maker running, dearest first (the view has no
            // prices: [`dearest`], the config's order).
            let first: Option<String> = v.pads.first().and_then(|p| p.good.clone());
            let others: Vec<String> = order
                .into_iter()
                .filter(|g| v.markets.iter().any(|m| m.good == *g))
                .filter(|g| v.buildings.iter().any(|b| b.active > 0 && b.produces.contains_key(g.as_str())))
                .filter(|g| Some(g) != first.as_ref())
                .collect();
            for (i, pad) in v.pads.iter().enumerate().skip(1) {
                let Some(good) = others.get(i - 1).or(first.as_ref()) else { continue };
                if pad.cargo == Fx::ZERO && pad.good.as_ref() != Some(good) {
                    sets.push(Action::SetPadGood { pad: i as u32, good: Some(good.clone()) });
                }
            }
            for a in sets {
                let _ = p.apply(&a);
            }
            return;
        }
        for (i, pad) in v.pads.iter().enumerate().skip(1) {
            if pad.cargo > Fx::ZERO {
                continue;
            }
            let full = v
                .markets
                .iter()
                .map(|m| m.good.clone())
                .filter(|g| g != "he3" && target.is_none_or(|t| price(v, t, g) == Fx::ZERO))
                .find(|g| cap(v, g).is_some_and(|c| amount(v, g) >= c));
            let good = full.unwrap_or_else(|| "he3".to_string());
            if pad.good.as_ref() != Some(&good) {
                sets.push(Action::SetPadGood { pad: i as u32, good: Some(good) });
            }
        }
        for a in sets {
            let _ = p.apply(&a);
        }
    }

    /// The programs' templates and processors; `gap` is the ticks to the next
    /// look.
    fn programs(&self, p: &mut Player, target: Option<&str>, gap: u64, hold: bool) {
        if self.cond && p.view().if_open {
            self.load_at_reset(p);
        }
        let order = dearest(&p.session().rules);
        let v = p.view();
        let total = v.processors;
        let mut want: Vec<Vec<Entry>> = vec![Vec::new(); v.programs.len()];
        let mut procs = vec![0u32; v.programs.len()];
        let mut left = total;
        let e = Entry::command;
        let pads: Vec<_> = v.pads.iter().filter(|p| p.active).collect();
        // Holding boredom down, Dream runs first (programs run in order), so
        // loading can't take the He-3 and energy it needs.
        // With `main_last`, every other program runs before the main one.
        let (main, dream) = self.dir.program_slots(want.len());
        // Main: by hand while looks come often, else a standing cycle.
        let filler = self.filler();
        let filler: &str = &filler;
        // Condition programs once the game allows them: one fixed text each.
        // (Its templates guard with `if`, a global project's unlock.)
        let cond = self.cond && v.if_open;
        // The ship cycle falls short while the target waits on an input only
        // a purchase brings: then the main program is a hand plan that buys it.
        let ship = cond && !bridge_due(v, target);
        // The main program is written last (below), once the side programs have taken
        // their processors: its counts are days, each running once per processor (430).
        // Dream, while the run still builds.
        // Act 1 has no cap (288): never bored enough to Dream.
        let bored = v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(self.dream_at));
        let building = v.day.saturating_sub(self.built_day) < self.stale_days;
        if let Some(tool) = self.dir.tool_command() {
            // Holding boredom down: Dream (or the committed axis's Theorize)
            // from a third of the cap ([`sustain_dreamers`] processors).
            let third = v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(3) >= c);
            // A tool that spends science (none at present: Theorize makes it) waits
            // while Fund's research (or the Blueprints before it) waits on it.
            let spends_science =
                v.commands.iter().find(|c| c.id == tool).is_some_and(|c| c.costs.contains_key("science"));
            let science_free =
                !spends_science || self.next_research(v).is_none_or(|r| r.affordable || !self.dir.fund_research(r.id));
            // Fund's processors come first: late in a long run the tool's
            // count grows with boredom and took them all (131).
            let fund_seat = self
                .dir
                .funded_axis()
                .filter(|(a, _)| command_unlocked(v, roles::fund(a)) && FUND < want.len())
                .map_or(0, |(_, n)| n);
            // Nor, under the planner (189), while the goal asks for science.
            let science_free = science_free && !(spends_science && self.advice().science_spoken);
            // A tool whose step relieves less than a day's growth holds nothing on one
            // processor (Theorize's small cut): it takes the spare processors, never the
            // seat Fund would have. One that does (Dream) always gets a processor.
            let relief = v.commands.iter().find(|c| c.id == tool).map_or(Fx::ZERO, |c| -c.boredom);
            let seat = u32::from(relief >= v.boredom.rate);
            let n = sustain_dreamers(v, total, tool).min(left.saturating_sub(1 + fund_seat).max(seat));
            if third && science_free && command_unlocked(v, tool) && left > 1 && dream < want.len() && n > 0 {
                want[dream] = vec![e(tool, 1)];
                procs[dream] = n;
                left -= n;
            }
        } else if self.dir.commit.is_some() {
            // Committed to an axis whose tool is a building: no Dream.
        } else if cond && building && command_unlocked(v, roles::dream()) && left > 1 && dream < want.len() {
            // The Dream watch: dreams past `dream_at`% of the cap, else computes.
            want[dream] = dream_watch(self.dream_at, filler, self.dream_fill);
            procs[dream] = 1;
            left -= 1;
        } else if !cond && bored && building && command_unlocked(v, roles::dream()) && left > 1 && dream < want.len() {
            want[dream] = vec![e(roles::dream(), 1)];
            procs[dream] = 1;
            left -= 1;
        }
        // Fund an ideology axis; not while a capstone is open (177: Fund's 5 credits
        // a day ran before the projects' drain and left the Telescope no credits).
        let capstone_open = v.projects.iter().any(|p| p.unlocked && !p.completed && is_capstone(v, p.id));
        if capstone_open {
        } else if let Some((axis, fund_procs)) = self.dir.funded_axis() {
            let cmd = roles::fund(axis).to_string();
            // The planner's pending purchase (189) comes before Fund's steps, as before a
            // project's funding: Fund's credits a step would keep its price out of reach.
            // Fund seats only the processors the credits past that price pay for until
            // the next look (seated whenever the price was on hand, its steps took it
            // back under and a rank run flapped to 96%).
            let hold = Some(self.advice()).filter(|a| a.growing).and_then(|a| a.hold.get("credits").copied());
            let a_step = command_cost(v, &cmd, "credits").mul_int(gap.max(1) as i64);
            let paid_for = match hold {
                Some(c) if a_step > Fx::ZERO => {
                    ((amount(v, "credits") - c) / a_step).floor_int().clamp(0, i64::from(u32::MAX)) as u32
                }
                _ => u32::MAX,
            };
            // Nor before the strategy's `pay_from` day (197).
            let paying = self.brain.paying(v);
            if command_unlocked(v, &cmd) && left > 1 && FUND < want.len() && paid_for > 0 && paying {
                // Under the planner, no more seats than the credits a day pay for (191).
                let worth = self.brain.fund_seats();
                let n = fund_procs.min(left - 1).min(paid_for).min(worth);
                want[FUND] = vec![e(&cmd, 1)];
                procs[FUND] = n;
                left -= n;
            }
        } else if self.fund && left > 2 && FUND < want.len() {
            if let Some(axis) = own_axis(v) {
                let cmd = roles::fund(axis).to_string();
                if command_unlocked(v, &cmd) {
                    want[FUND] = vec![e(&cmd, 1)];
                    procs[FUND] = 1;
                    left -= 1;
                }
            }
        }
        if self.dir.market_runs(self.market, left) && !pads.is_empty() && MARKET < want.len() {
            let lines = market_program(v, &pads, !self.dir.no_promote);
            if !lines.is_empty() {
                want[MARKET] = lines;
                procs[MARKET] = 1;
                left -= 1;
            }
        }
        // Construction: buy the target the day it comes within reach, between
        // looks. Its `if`s cost a day each (one when false), so the filler
        // computes less than it did while they were free (rev 19). One processor.
        // With conditions, the build order from the last runs, once there is one.
        if self.construct && cond && !self.plan.is_empty() && left > 1 && BUILD < want.len() && BUILD != main {
            want[BUILD] = self.plan.clone();
            procs[BUILD] = 1;
            left -= 1;
        } else if self.construct && v.if_open && left > 1 && BUILD < want.len() && BUILD != main {
            if let Some(b) = target.and_then(|t| v.building(t)).filter(|b| b.unlocked) {
                want[BUILD] = construction(v, b, filler);
                procs[BUILD] = 1;
                left -= 1;
            }
        }
        procs[main] = left;
        // (430) A line runs once per processor on its tab each day, for as many days as its
        // count: a count sized in units is that over the main program's processors, rounded
        // up, and the filler's count is days.
        let main_procs = left.max(1);
        want[main] = if ship {
            ship_cycle(v, &order, filler, self.ship_loads, self.fill, main_procs)
        } else if gap <= self.hand_gap {
            // Twice the days to the latest next look; a constant, so the text changes only
            // when what is due does.
            let fill = (2 * self.max_gap.max(gap)).min(1000) as u32;
            hand_plan(v, &pads, target, filler, fill, self.wait_demand, self.loads, main_procs)
        } else {
            standing_cycle(v, &pads, target, filler, self.loads, gap, main_procs)
        };
        // The planner's research advice says what science is bought (`buy_science`): for
        // the next wanted research, from every credit.
        let short = if self.dir.buy_science { self.science_for_research(v) } else { None };
        if let Some(short) = short {
            let each = command_cost(v, roles::buy("science"), "credits");
            let spare = amount(v, "credits");
            let n = if each > Fx::ZERO { (spare / each).floor_int().min(i64::from(short)) } else { 0 };
            if n > 0 {
                want[main].insert(0, e(roles::buy("science"), days(n, main_procs)));
            }
        }
        // A side program that loses its processor keeps its lines (idle with
        // none), so it needn't be written or loaded again when one comes back.
        if cond {
            let n = want.len();
            for i in [dream, FUND, MARKET, BUILD].into_iter().filter(|&i| i != main && i < n) {
                if want[i].is_empty() && procs[i] == 0 {
                    want[i] = v.programs[i].entries.clone();
                }
            }
        }
        // (406) While a launch waits on its energy: no line that spends energy (loads,
        // Promote, Fund, the filler, bridge buys), and the main program launches as soon
        // as the energy is there.
        if hold {
            let eats = |l: &Entry| l.command_id().is_some_and(|c| command_cost(v, c, "energy") > Fx::ZERO);
            for lines in want.iter_mut() {
                lines.retain(|l| !eats(l));
            }
            if command_unlocked(v, roles::launch())
                && !want[main].iter().any(|l| l.command_id() == Some(roles::launch()))
            {
                want[main].insert(0, e(roles::launch(), 1));
            }
        }
        let hand = !ship && gap <= self.hand_gap;
        let due: u64 = if hand {
            want[main].iter().filter(|l| l.command_id() != Some(filler)).map(|l| u64::from(l.count())).sum()
        } else {
            0
        };
        // Lower first, then raise, so the total never passes the processors.
        let cur: Vec<u32> = v.programs.iter().map(|p| p.processors).collect();
        // A hand plan is rewritten when its text changes, or to run its due
        // lines again once the pointer has passed them into the filler. One
        // with nothing due isn't written over a plan in its filler with
        // enough filler left to reach the next look: it would do the same.
        let in_filler = |i: usize| {
            let p = &v.programs[i];
            p.entries.len() > 1 && p.entry as usize + 1 >= p.entries.len()
        };
        let idle_same = |i: usize| {
            let p = &v.programs[i];
            // (430) Days: the filler's count is days whatever the processors.
            let left_days = p.entries.last().map_or(0, |l| u64::from(l.count().saturating_sub(p.step)));
            hand && i == main && due == 0 && in_filler(i) && p.entries.last() == want[i].last() && left_days >= gap
        };
        let rearm = |i: usize| hand && i == main && due > 0 && in_filler(i);
        let writes: Vec<(usize, Vec<Entry>)> = (0..want.len())
            .filter(|&i| (v.programs[i].entries != want[i] && !idle_same(i)) || rearm(i))
            .map(|i| (i, want[i].clone()))
            .collect();
        // Standing programs go through the loadout library, so a new run loads
        // them back; a hand plan is one look's, not worth keeping, nor is a
        // construction program for one target once conditions are open.
        let role = |i: usize| match i {
            _ if ship && i == main => SHIP,
            _ if cond && i == main => "author: main",
            _ if cond && i == dream => DREAM_WATCH,
            _ if cond && i == FUND => FUND_NAME,
            _ if cond && i == MARKET => MARKET_NAME,
            _ if cond => BUILD_ORDER,
            _ if i == main => "author: main",
            _ if i == dream => "author: dream",
            FUND => "author: fund",
            MARKET => "author: market",
            _ => "author: build",
        };
        let one_target = |i: usize| cond && i == BUILD && want[i] != self.plan;
        for (i, entries) in writes {
            let keep = if (hand && i == main) || one_target(i) { None } else { Some(role(i)) };
            p.put_program(i as u32, entries, keep);
        }
        p.set_seats(&cur, &procs);
    }

    /// At a new run (its side programs still empty), loads each saved side
    /// program into its slot: the Dream watch, fund, market, and the build
    /// order unless the last run rewrote it. Processors come as it gains them.
    fn load_at_reset(&self, p: &mut Player) {
        // The slots `programs` uses (a directive can move main and Dream).
        let (main, dream) = self.dir.program_slots(p.view().programs.len());
        let slots = [(dream, DREAM_WATCH), (FUND, FUND_NAME), (MARKET, MARKET_NAME), (BUILD, BUILD_ORDER)];
        for (slot, name) in slots.into_iter().filter(|&(s, _)| s != main) {
            let v = p.view();
            if v.programs.get(slot).is_none_or(|p| !p.entries.is_empty()) {
                continue;
            }
            let Some(i) = v.library.iter().position(|l| l.name == name) else { continue };
            if slot == BUILD && v.library[i].entries != self.plan {
                continue;
            }
            let _ = p.apply(&Action::LoadLoadout { loadout: i as u32, program: slot as u32 });
        }
    }

    /// The ticks until a decision is next useful, from what it can see: its
    /// target or the next research coming within reach (at its credit income
    /// and the view's rates), boredom reaching `dream_at`, a returning pad
    /// back (403), and the day a stale run would retire; at least `min_gap`, at
    /// most `max_gap` (what it can't foresee: events, demand, a stall).
    fn plan_gap(&self, v: &View, target: Option<&str>) -> u64 {
        let mut soon = u64::MAX;
        if let Some(b) = target.and_then(|t| v.building(t)) {
            if let Some(t) = super::ticks_to_afford(v, &b.cost, self.income.rate) {
                sooner(&mut soon, t);
            }
        }
        if let Some(r) = self.next_research(v) {
            if let Some(t) = super::ticks_to(amount(v, "science"), r.cost, rate(v, "science")) {
                sooner(&mut soon, t);
            }
        }
        if let Some(cap) = v.boredom.cap.filter(|_| command_unlocked(v, roles::dream())) {
            let at = cap.mul_ratio(self.dream_at, 100);
            if let Some(t) = super::ticks_to(v.boredom.amount, at, v.boredom.rate) {
                sooner(&mut soon, t);
            }
        }
        // (403: the soonest back of the returning pads, not the first.)
        if let Some(days) = v.pads.iter().filter(|p| p.active && p.cooldown > 0).map(|p| p.cooldown).min() {
            sooner(&mut soon, u64::from(days));
        }
        if v.can_retire && self.dir.retires_stale(v) {
            let stale = v.day.saturating_sub(self.built_day);
            sooner(&mut soon, self.stale_days.saturating_sub(stale));
        }
        soon.clamp(self.min_gap, self.max_gap)
    }
}

/// Keeps the sooner of `soon` and `t`; a `t` of 0 (it holds already, yet this
/// look didn't act on it) gives no reason to look again sooner.
fn sooner(soon: &mut u64, t: u64) {
    if t > 0 {
        *soon = (*soon).min(t);
    }
}

/// (430) Days of a line on a tab of `procs` processors that run it `units` times or more:
/// each day runs it once per processor. At least 1.
pub(crate) fn days(units: i64, procs: u32) -> u32 {
    let p = i64::from(procs.max(1));
    ((units.max(1) + p - 1) / p).clamp(1, i64::from(u32::MAX)) as u32
}

fn price(v: &View, id: &str, res: &str) -> Fx {
    v.building(id).and_then(|b| b.cost.get(res).copied()).unwrap_or(Fx::ZERO)
}

/// Whether `b` costs more of some capped resource than its cap holds: it
/// can't be bought until the cap rises.
fn over_cap(v: &View, b: &hh_core::view::BuildingView) -> bool {
    b.cost.iter().any(|(res, &need)| cap(v, res).is_some_and(|c| need > c))
}

impl Agent for Author {
    fn next_look(&mut self, _p: &mut Player) -> u64 {
        self.gap
    }

    fn note(&self) -> String {
        self.last_note.clone()
    }

    fn act(&mut self, p: &mut Player) {
        let (run, day, built) = {
            let v = p.view();
            self.income.read(v);
            (v.run, v.day, v.run_stats.buildings_built)
        };
        super::appease_atlas(p, self.appease);
        self.follow_plan(p.view());
        // The planner under the author (189) replaces the plan's build order, labs and
        // research; the phase's other fields stand. A fixed script (`only`) is played as
        // written, the planner not asked.
        if !self.dir.only {
            self.dir.labs = 0;
            self.dir.build.clear();
            self.dir.first_research.clear();
            self.consult(p);
            // Side-by-side projects it puts out of this run's reach give way to the rest.
            let a = self.brain.advice();
            self.dir.side_by_side.retain(|id| !a.drop.contains(id));
        }
        // The last gap stands in for the next (it is chosen after building).
        self.b.horizon = if self.gap > self.hand_gap { self.gap } else { 0 };
        self.track(p.view());
        if run != self.run || built != self.built {
            self.run = run;
            self.built = built;
            self.built_day = day;
        }
        let v = p.view();
        // A plan phase's `retire` (180; no Act 1 phase uses it since 288).
        // Under the planner (189) a run earning above its own average is not stale.
        let earning = self.brain.above_average(v);
        if v.can_retire
            && (self.dir.retire_now
                || (self.dir.retires_stale(v) && !earning && day.saturating_sub(self.built_day) >= self.stale_days))
        {
            let _ = p.apply(&Action::Retire);
            let v = p.view();
            self.run = v.run;
            self.built = v.run_stats.buildings_built;
            self.built_day = v.day;
            self.track(p.view());
            // Under the planner (189) the look ends here too: its advice was the ended
            // run's, and a watch (`axes --reference`) forks the new run before anything
            // is spent in it. The new run's first look comes a day on.
            self.gap = 1;
            return;
        }
        // At sparse looks a full pad launches before building, so the look sees
        // it empty (154).
        if self.b.sparse() {
            super::hand_launch(p);
        }
        self.research(p);
        let target = self.build(p);
        let v = p.view();
        if v.run_stats.buildings_built != self.built {
            self.built = v.run_stats.buildings_built;
            self.built_day = v.day;
        }
        // (406) A full, fueled pad waiting only on a launch's energy (`launch_energy_short`):
        // energy eaters idle and energy-cost lines drop until it launches, and the next look
        // comes at once (energy sat at 0 for 57,000 days on seed 1 with the pad full, fueled
        // and back, filler, Promote and Fund eating every unit). Once on, it holds while that
        // pad still waits (`launch_energy_waits`): under the hold the rate is the held rate.
        let hold = super::launch_energy_short(p.view()) || (self.held && super::launch_energy_waits(p.view()));
        self.held = hold;
        // How long until it looks again decides how it writes programs.
        let gap = if hold { self.min_gap } else { self.plan_gap(p.view(), target.as_deref()) };
        // Pausing pays only while it looks often enough to undo it.
        let paused =
            if gap <= self.hand_gap && self.dir.pause.unwrap_or(self.pause) { target.as_deref() } else { None };
        self.pause_for(p, paused, gap > self.hand_gap, hold);
        self.projects(p);
        super::pick_cargo(p);
        super::hand_launch(p);
        super::pick_branches(p);
        self.pads(p, target.as_deref());
        self.programs(p, target.as_deref(), gap, hold);
        self.gap = gap;
        // Last, so its project funding (the Dyson Sphere) outlives the
        // author's own stop of every project but its pick.
        if self.brain.later_acts() {
            super::arc::act(p);
        }
        let v = p.view();
        self.last_note = format!(
            "target {}, credits {}, processors {}, gap {gap}",
            target.as_deref().unwrap_or("-"),
            amount(v, "credits").floor_int(),
            v.processors
        );
        {
            let a = self.brain.advice();
            self.last_note = format!("{}; {}", self.last_note, a.note);
            // The run's strategy, at the look that takes it.
            if !self.strategy_note.is_empty() {
                self.last_note =
                    format!("{}; strategy {{{}}}", self.last_note, std::mem::take(&mut self.strategy_note));
            }
        }
    }
}
