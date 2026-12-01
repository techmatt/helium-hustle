//! `author`: the heuristic program author, the rung that matters most
//! (program authoring is the core skill). It builds with the builder's scored
//! order but saves for its target (buying another only from credits past the
//! target's price), and writes programs from templates. After acting it picks
//! the ticks to its next look, `gap` (`plan_gap`: the soonest its
//! target or next research is affordable, boredom reaches `dream_at`, the pad
//! cools down or a stale run would retire; `min_gap`..`max_gap`). How it writes
//! the main program depends on that gap. How it writes each program, by gap:
//! docs/author.md (the table).
//!
//! With `cond` (default 1; the oracle runs 0) and program logic open, the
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
//! It buys research in [`RESEARCH`] order, funds the cheapest open `run`
//! project whose costs can move beside the first open other one in
//! [`PROJECTS`] order (each only when every cost can move; science at the most a
//! day when no research waits, else `science_share` percent of the most; a
//! tenth of the credits past twice its target's price plus 200; anything else
//! `project_rate`), and retires once the run has bought nothing for
//! `stale_days` days. docs/author.md says the same.
//!
//! The oracle steers it through [`Directives`] (a target, research, a
//! project, funding, Dream held, market, pads, hoarding, program order); each
//! one set changes the rules above where its doc says. Unset, as for the
//! `author` and `casual` rungs, they change nothing.

use std::collections::BTreeMap;

use hh_core::content::Requirement;
use hh_core::state::{Amount, Clause, Cmp, Condition, Entry, Join, Joined, Op, Reading, Verb};
use hh_core::view::PadView;
use hh_core::{Action, Fx, View};

use super::builder::{Builder, BRIDGES, INPUT_BRIDGES};
use super::planner::under::{Advice, Brain};

mod directives;
mod templates;
pub use directives::Directives;
pub(crate) use directives::{PARALLEL, TRADE_QUEST, VOICE_QUEST};
use directives::BANK_LABS;
use templates::*;
use super::{
    amount, at_cap, cap, ceil_int, command_cost, command_unlocked, credits_price, made, pad_takes, rate, starved_inputs, Agent, Knobs, Player,
};

pub const KNOBS: &[&str] = &[
    "decay", "starved", "reserve", "buys", "compute", "dream_at", "stale_days", "project_rate", "fund", "market",
    "hand_gap", "loads", "pause", "wait_demand", "min_gap", "max_gap", "construct", "cond", "diversify",
    "all_research", "science_share", "ship_loads", "fill", "dream_fill", "commit", "fund_procs", "tool", "promote",
];

/// Library names of the condition programs (`cond`): one saved copy each,
/// loaded back at every new run.
pub(crate) const SHIP: &str = "ship";
pub(crate) const DREAM_WATCH: &str = "dream watch";
pub const BUILD_ORDER: &str = "build order";
pub(crate) const FUND_NAME: &str = "fund";
pub(crate) const MARKET_NAME: &str = "market";

/// Research, first wanted first.
pub const RESEARCH: &[&str] = &[
    "basic_blueprints",
    "advanced_blueprints",
    "propellant_synthesis",
    "market_awareness",
    "dream_protocols",
    "stress_tolerance",
    "shipping_efficiency",
    "geopolitical_intelligence",
    "efficient_dreaming",
    "trade_promotion",
    "speculator_analysis",
    "overclock_protocols",
    "overclock_boost",
];

/// Research the main plan buys by program line every run, once science
/// covers its price (the rest the author buys on its looks).
pub(crate) const PLAN_RESEARCH: &[&str] = &[
    "propellant_synthesis",
    "market_awareness",
    "dream_protocols",
    "stress_tolerance",
    "geopolitical_intelligence",
];

/// Projects the author funds: the first open non-`run` one in this order,
/// beside the cheapest open `run` one whose costs can move (order only
/// breaks ties).
pub(crate) const PROJECTS: &[&str] = &[
    "blueprint_archive",
    "conditional_logic",
    "deep_space_telescope",
    "lunar_cartography",
    "foundation_grant",
    "ai_consciousness",
    "research_archive",
    "microwave_power",
    "chemical_energy",
    "deep_core_survey",
    "speculator_dossier",
    "market_cornering",
    "grid_recalibration",
];

/// Act-ending capstones (177), each with the quest it completes: while that quest
/// is not yet done, funded before the other non-`run` projects, from what is on
/// hand. A later timeline's rebuild is not one.
pub(crate) const CAPSTONES: &[(&str, &str)] = &[("deep_space_telescope", "qdeep_space_telescope")];

/// A rollout's score ([`Author::rollout`]): goals done, plan-retired, minus the goal's
/// share left unpaid, side quests done, then days or credits.
type Score = (usize, bool, i64, usize, Fx);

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

/// Dream's fuel maker (mirrors content: Dream costs He-3, a Refinery makes it), bought
/// first while He-3 on hand is under `DREAM_FUEL_LOW` and nothing makes it (strategy, 180).
const DREAM_FUEL: &str = "refinery";
const DREAM_FUEL_LOW: i64 = 5;

/// Days without build-out progress after which a plan's build-out stops holding a
/// capstone back (strategy, 178; the author's own stale-run days).
const BUILD_STALL_DAYS: u64 = 300;

/// Days a `skip` phase's build-order entry may make no progress before it is dropped
/// (strategy, 183: the arc plans' unbuildable targets).
pub(crate) const SKIP_DAYS: u64 = 60;

/// Ideology axes in funding order, each with its rank-5 persistent project
/// (mirrors content/projects.json; the order is strategy).
pub(crate) const AXES: &[(&str, &str)] = &[
    ("humanist", "ai_consciousness"),
    ("rationalist", "research_archive"),
    ("nationalist", "microwave_power"),
];

/// Tradeable goods by base value, dearest first (mirrors configs/baseline.json
/// `base_values`: circuits 15, He-3 10, titanium 6, propellant 4; the view
/// shows no prices).
const DEAREST: &[&str] = &["circuits", "he3", "titanium", "propellant"];

pub(crate) const MAIN: usize = 0;
pub(crate) const DREAM: usize = 1;
pub(crate) const FUND: usize = 2;
pub(crate) const MARKET: usize = 3;
pub(crate) const BUILD: usize = 4;

#[derive(Clone)]
pub struct Author {
    /// The planner's goals (unset for the plain author).
    pub dir: Directives,
    b: Builder,
    /// The builder's own energy reserve (its `reserve` knob).
    reserve: Fx,
    buys: u32,
    compute: bool,
    dream_at: i64,
    stale_days: u64,
    project_rate: Fx,
    /// Percent of a project's most a day of science while research waits.
    science_share: i64,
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
    /// each `if` costs a step (rev 19), so a longer filler spends fewer on
    /// guards (and dreams less often in the watch).
    ship_loads: i64,
    fill: u32,
    dream_fill: u32,
    min_gap: u64,
    max_gap: u64,
    /// The ticks to its next look, chosen at this one.
    gap: u64,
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
    /// Ends the look at a retirement (the hands-off player plays the new run).
    pub stop_at_retire: bool,
    /// The plan it runs (`plan.rs`): its phase's choices set on `dir` each look.
    pub run_plan: Option<super::plan::Plan>,
    /// The stale-run days without a plan's (the `stale_days` knob).
    own_stale: u64,
    /// The run and plan phase seen at the last look, the build-out's best progress in
    /// them, and the day it was reached or they changed (178: a build-out that stops
    /// progressing stops holding a capstone back; a new high, not any change, since the
    /// oracle's plan options move the lab count up and down).
    out_seen: (u32, Option<usize>),
    out_best: u32,
    out_day: u64,
    /// The day the build-out last grew or its phase began (186): a `skip` phase's stall
    /// clock restarts at each dropped or deferred entry, so the capstone's
    /// `BUILD_STALL_DAYS` count from this one (a long order deferring entry after entry
    /// held run 3's credits back to its end).
    grew_day: u64,
    /// Build-order entries a `skip` phase dropped (183), cleared at a new phase or run.
    skipped: Vec<(String, u32)>,
    /// Build-order entries a `skip` phase moved to its order's end at their first stall
    /// (186), cleared with `skipped`.
    deferred: Vec<(String, u32)>,
    /// The planner under the author (189, the `econ` knob): what to build and research,
    /// in place of the builder's weights and [`RESEARCH`] ([`Author::consult`]).
    pub brain: Option<Brain>,
    /// The `tool` knob at 0 (191): no boredom tool, whatever the planner's strategy.
    no_tool: bool,
    /// The last strategy choice's scores, for the note.
    policy_note: String,
}

impl Author {
    pub fn new(k: &Knobs) -> Self {
        let min_gap = k.get("min_gap", 1).max(1) as u64;
        let b = Builder::new(k);
        Author {
            // `diversify` and `all_research` (default 0): the directives of those
            // names, for the debug autopilot, whose boosted runs fill no cap with
            // the plain rule's goods (`all_research` is a no-op today: see
            // `Directives::all_research`).
            dir: Directives {
                diversify: k.get("diversify", 0) != 0,
                all_research: k.get("all_research", 0) != 0,
                // `commit` (130): one axis (1 Nationalist, 2 Humanist, 3
                // Rationalist), funded on `fund_procs` processors (default 2).
                axis: super::axis_knob(k.get("commit", 0)).map(String::from),
                fund_procs: k.get("fund_procs", 2).clamp(1, 64) as u32,
                commit: super::axis_knob(k.get("commit", 0)).map(String::from),
                // `tool` and `promote` (191, default 1): 0 plays without any boredom
                // tool, without Promote.
                no_tool: k.get("tool", 1) == 0,
                no_promote: k.get("promote", 1) == 0,
                ..Directives::default()
            },
            reserve: b.reserve,
            b,
            buys: k.get("buys", 3).max(1) as u32,
            compute: k.get("compute", 1) != 0,
            dream_at: k.get("dream_at", 60).clamp(0, 100),
            stale_days: k.get("stale_days", 300).max(1) as u64,
            project_rate: Fx::from_int(k.get("project_rate", 3).max(0)),
            science_share: k.get("science_share", 50).clamp(0, 100),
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
            stop_at_retire: false,
            run_plan: None,
            own_stale: k.get("stale_days", 300).max(1) as u64,
            out_seen: (0, None),
            out_best: 0,
            out_day: 0,
            grew_day: 0,
            skipped: Vec::new(),
            deferred: Vec::new(),
            brain: Brain::new(k),
            no_tool: k.get("tool", 1) == 0,
            policy_note: String::new(),
        }
    }

    /// Plays `plan` (the plan-runner).
    pub fn with_plan(mut self, plan: super::plan::Plan) -> Self {
        self.run_plan = Some(plan);
        self
    }

    /// Sets the plan's current phase on the directives.
    pub(crate) fn follow_plan(&mut self, v: &View) {
        if let Some(plan) = &self.run_plan {
            let stale = plan.apply(v, &mut self.dir);
            self.stale_days = stale.unwrap_or(self.own_stale).max(1);
            let seen = (v.run, plan.phase(v));
            if seen != self.out_seen {
                self.skipped.clear();
                self.deferred.clear();
            }
            if self.dir.skip {
                self.dir.build.retain(|x| !self.skipped.contains(x));
                // Deferred entries go last, in the order they stalled.
                self.dir.build.retain(|x| !self.deferred.contains(x));
                self.dir.build.extend(self.deferred.iter().filter(|x| !self.skipped.contains(x)).cloned());
            }
            let progress = self.dir.build_progress(v);
            if seen != self.out_seen || progress > self.out_best {
                self.out_seen = seen;
                self.out_best = progress;
                self.out_day = v.day;
                self.grew_day = v.day;
            }
            // A `skip` phase (183): the first build-order entry short of its count that has
            // made no progress for `SKIP_DAYS` (this look's progress counted) is dropped for
            // the phase, never stalled on, and the progress mark rebased on what is left.
            // With `chain` (186) it is first deferred to the order's end, and dropped alone at
            // its second stall, the building's later entries kept: dropping every entry of
            // the building at a Fabricator's first wait for ice left run 3 one Fabricator.
            // Labs are never dropped, and nothing is while they are short: they come first
            // and are the run's science.
            if self.dir.skip && v.day.saturating_sub(self.out_day) >= SKIP_DAYS {
                let short = |id: &str, n: u32| v.buildings.iter().any(|b| b.id == id && b.unlocked && b.owned < n);
                if !short("research_lab", self.dir.labs) {
                    if let Some(entry) = self.dir.build.iter().find(|(id, n)| short(id, *n)).cloned() {
                        if self.dir.chain && !self.deferred.contains(&entry) {
                            self.dir.build.retain(|x| *x != entry);
                            self.deferred.push(entry.clone());
                            self.dir.build.push(entry);
                        } else if self.dir.chain {
                            self.dir.build.retain(|x| *x != entry);
                            self.skipped.push(entry);
                        } else {
                            let gone: Vec<(String, u32)> = self.dir.build.iter().filter(|x| x.0 == entry.0).cloned().collect();
                            self.dir.build.retain(|x| x.0 != entry.0);
                            self.skipped.extend(gone);
                        }
                        self.out_best = self.dir.build_progress(v);
                        self.out_day = v.day;
                    }
                }
            }
        }
    }

    /// What fills the main program's spare steps: Sell Cloud Compute (the `compute`
    /// knob), unless the planner's strategy leaves them idle (`Policy::quiet`, 191: each
    /// sale adds boredom).
    fn filler(&self) -> &'static str {
        if self.compute && !self.brain.as_ref().is_some_and(|b| b.policy.quiet) {
            "cloud_compute"
        } else {
            "idle"
        }
    }

    /// The planner's standing advice, when it plays under this author.
    fn advice(&self) -> Option<&Advice> {
        self.brain.as_ref().map(Brain::advice)
    }

    /// Asks the planner (189) what to build and research when its advice is stale. Where
    /// it offers more than one way on, the engine decides ([`Author::fork_pick`]).
    fn consult(&mut self, p: &mut Player) {
        let Some(mut brain) = self.brain.take() else { return };
        if brain.policy_due(p.view()) {
            let (policy, scores) = self.choose_policy(p, &brain);
            let v = p.view().clone();
            brain.set_policy(&v, policy);
            self.dir.no_tool = self.no_tool || brain.policy.no_tool;
            self.policy_note = scores;
        }
        if brain.stale(p.view()) {
            let v = p.view().clone();
            // Processors off the main program: Fund's, and the other side programs' (the
            // market's is the model's to count).
            let (main, _) = self.dir.program_slots(v.programs.len());
            let seated = |keep: &dyn Fn(usize) -> bool| -> i64 { v.programs.iter().enumerate().filter(|(i, _)| *i != main && keep(*i)).map(|(_, x)| i64::from(x.processors)).sum() };
            let (side, funding) = (seated(&|i| i != FUND && i != MARKET), seated(&|i| i == FUND));
            let mut offer = brain.propose(p.session(), &v, &self.dir, side, funding);
            let pick = if offer.builds.len() > 1 && brain.forks > 0 {
                let (i, scores) = self.fork_pick(p, &brain, &offer);
                offer.note = format!("{}; forks {scores}", offer.note);
                i
            } else {
                0
            };
            brain.settle(&v, &offer, pick, None);
        }
        self.dir.buy_science = brain.advice().buy_science;
        self.brain = Some(brain);
    }

    /// The rest of the run played on a fork of the game by this author with `brain` under
    /// it (189: the engine decides), the model alone deciding from there (no forks of its
    /// own, the strategy held). Its score, the better the higher: the main line's quests
    /// and the projects kept past a retirement completed at the run's end; then a run its plan's
    /// `retire` ended ahead of one it didn't; then the least of its goal left unpaid at
    /// its last look ([`Brain::goal_left`]: a run that can't finish its goal still plays
    /// toward it); then the side quests done (each a permanent reward); then, for a run
    /// its plan retired, the fewest days (as days short of a million), else the credits
    /// the run earned (191: not its credits a day, which a short run on Sell Cloud Compute
    /// wins while earning less).
    fn rollout(&self, p: &Player, mut brain: Brain) -> Score {
        /// The longest a rollout plays (days): past any run.
        const HORIZON: u64 = 4000;
        brain.forks = 0;
        brain.policy_days = 0;
        let mut s = p.fork();
        let mut a = self.clone();
        a.dir.no_tool = self.no_tool || brain.policy.no_tool;
        a.brain = Some(brain);
        let (run, end) = (s.state.career.run_number, s.state.tick + HORIZON);
        // The main line's quests and the projects kept past a retirement. A side quest
        // counts further down: one a promoted launch completes outranked a rank 97% reached.
        let done = |s: &hh_core::Session| {
            let c = hh_core::content::content();
            let kept = c.projects.iter().filter(|x| x.scope != hh_core::content::Scope::Run && hh_core::modules::projects::completed(&s.state, &x.id));
            let chain = c.events.iter().filter(|e| e.is_chain() && s.state.career.completed_quests.contains(&e.id));
            chain.count() + kept.count()
        };
        let mut last = (done(&s), s.state.run.stats.credits_earned);
        while s.state.tick < end && s.state.career.run_number == run {
            let gap = {
                let mut fp = Player::new(&mut s);
                a.act(&mut fp);
                a.next_look(&mut fp).max(1)
            };
            for _ in 0..gap {
                if s.state.tick >= end || s.state.career.run_number != run {
                    break;
                }
                last = (done(&s), s.state.run.stats.credits_earned);
                s.advance(1);
            }
        }
        // Side quests (each a permanent reward) count once the main goal's are level.
        let side = hh_core::content::content().events.iter().filter(|e| e.is_side() && s.state.career.completed_quests.contains(&e.id)).count();
        let ended = s.state.career.last_run.as_ref().filter(|r| r.run == run && s.state.career.run_number != run);
        let days = ended.map_or(s.state.run.day, |r| r.days).max(1) as i64;
        match ended {
            Some(r) if !r.forced && a.dir.retire_now => (done(&s), true, 0, side, Fx::from_int(1_000_000 - days)),
            _ => (last.0, false, -a.brain.as_ref().map_or(0, Brain::goal_left), side, last.1),
        }
    }

    /// The engine decides the run's strategy (189): the rest of the run is played on a fork
    /// under each strategy the planner proposes ([`Brain::policies`], the standing one
    /// first) and the best run wins ([`Author::rollout`]); a tie keeps the earlier one.
    /// Returns it and the scores, for the note.
    fn choose_policy(&self, p: &Player, brain: &Brain) -> (super::planner::under::Policy, String) {
        let mut best: Option<(Score, super::planner::under::Policy)> = None;
        let mut scores = Vec::new();
        let has_tool = !self.no_tool && self.dir.commit.is_some();
        for policy in brain.policies(p.view_now(), has_tool) {
            let mut b = brain.clone();
            b.set_policy(p.view_now(), policy.clone());
            let score = self.rollout(p, b);
            if std::env::var("PLANNER_POLICY").is_ok() {
                eprintln!("  policy run {} day {}: {}: {} done, retired {}, {} left, {}", p.view_now().run, p.view_now().day, policy.label(), score.0, score.1, -score.2, score.4.floor_int());
            }
            scores.push(format!("{}: {} done, {}", policy.label(), score.0, score.4.floor_int()));
            if best.as_ref().is_none_or(|(b, _)| score > *b) {
                best = Some((score, policy));
            }
        }
        (best.map_or_else(|| brain.policy.clone(), |x| x.1), scores.join("; "))
    }

    /// The engine decides the purchase (189): the rest of the run is played on a fork with
    /// each of the offer's builds bought first (buying nothing: none for the planner's
    /// `horizon` days), and the best run wins ([`Author::rollout`]); a tie goes to the
    /// model's order. Returns the pick and the scores, for the note.
    fn fork_pick(&self, p: &Player, brain: &Brain, offer: &super::planner::under::Offer) -> (usize, String) {
        let mut best: Option<(usize, Score)> = None;
        let mut scores = Vec::new();
        for (i, prop) in offer.builds.iter().enumerate() {
            let mut b = brain.clone();
            b.settle(p.view_now(), offer, i, Some(brain.horizon));
            let score = self.rollout(p, b);
            scores.push(format!("{}={}/{}", prop.chain.first().map_or("wait", |x| x.id()), score.0, score.4.floor_int()));
            if best.as_ref().is_none_or(|(_, b)| score > *b) {
                best = Some((i, score));
            }
        }
        (best.map_or(0, |x| x.0), scores.join(" "))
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
                let res = INPUT_BRIDGES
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

    /// Its look gaps (the oracle sets its own and its rollouts').
    pub fn set_gaps(&mut self, min_gap: u64, max_gap: u64) {
        self.min_gap = min_gap.max(1);
        self.max_gap = max_gap.max(self.min_gap);
    }

    /// Days a run may buy nothing before it retires.
    pub fn set_stale_days(&mut self, days: u64) {
        self.stale_days = days.max(1);
        self.own_stale = self.stale_days;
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
                x.unlocked && !x.completed && is_capstone(v, x.id) && x.costs.get("credits").is_some_and(|c| x.progress.get("credits").copied().unwrap_or(Fx::ZERO) < *c)
            })
    }

    /// Pauses buildings that eat a material the target is short of (regolith,
    /// ice, titanium, circuits), so the stock can build up; runs everything
    /// else at full. At sparse looks (`sparse`) it also pauses a building whose
    /// every product sits at its cap, with no pad taking it and no building
    /// eating it, while another building is short of an input it eats: three
    /// Smelters at a full titanium store ate the regolith 1.3's Refinery needed
    /// for a whole look (154). Never a power maker.
    fn pause_for(&self, p: &mut Player, target: Option<&str>, sparse: bool) {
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
            .flat_map(|x| x.costs.iter().filter(|(r, c)| x.progress.get(*r).copied().unwrap_or(Fx::ZERO) < **c).map(|(r, _)| r.as_str()))
            .collect();
        let feeds_capstone = |b: &hh_core::view::BuildingView| {
            !unpaid.is_empty()
                && !b.produces.is_empty()
                && b.upkeep.keys().any(|r| unpaid.contains(&r.as_str()) && (!building_out || BUILD_OUT_TAKES.contains(&r.as_str())))
                && b.produces.keys().all(|r| !unpaid.contains(&r.as_str()))
        };
        let sets: Vec<Action> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0)
            .filter_map(|b| {
                // The planner's idle makers (189): every product unwanted now.
                let idle = self.advice().is_some_and(|a| a.pause.iter().any(|id| id == b.id));
                let pause = (self.pause && b.upkeep.keys().any(|res| short.contains(res))) || wasted(b) || feeds_capstone(b) || idle;
                let want = if pause { 0 } else { b.owned };
                (b.active != want).then(|| Action::SetActive { building: b.id.to_string(), active: want })
            })
            .collect();
        for a in sets {
            let _ = p.apply(&a);
        }
    }

    /// Builds toward the target; buys something else only from credits
    /// beyond the target's price. Returns the target.
    fn build(&mut self, p: &mut Player) -> Option<String> {
        let mut target = None;
        if self.dir.hoard || (self.dir.only && !self.dir.building_out(p.view())) {
            return None;
        }
        // Dream's fuel (180): a committed plan-runner holding boredom with Dream buys a
        // Refinery first when nothing makes He-3 (a Nationalist at rank 5 had Dream and no
        // He-3, the builder's target a panel, then depots, until boredom ended the run).
        if self.dir.commit.is_some() && self.dir.sustain && self.dir.planned && command_unlocked(p.view(), "dream") {
            let v = p.view();
            if !v.buildings.iter().any(|b| b.owned > 0 && b.produces.contains_key("he3")) && amount(v, "he3") < Fx::from_int(DREAM_FUEL_LOW) {
                Builder::try_buy(p, DREAM_FUEL);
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
            target = found.as_ref().map(|x| x.0.clone());
            let Some((t, goal)) = found else { break };
            // Committed or planned: nothing bought into the projects' bank, but
            // labs and a plan's build order (131, 147).
            let may_buy = |v: &View, id: &str| {
                v.building(id).is_some_and(|b| {
                    (b.id == "research_lab" && b.owned < BANK_LABS.max(self.dir.labs))
                        || self.dir.builds_first(b.id, b.owned)
                        || self.dir.keeps_bank(v, &b.cost)
                })
            };
            // At sparse looks the lab's circuits chain (Matt, 2026-11-29; 171): any step toward
            // a Research Lab the bank lets through (its Fabricator, or what that needs first,
            // `reachable_target`) is let through too; at
            // casual's looks a planned bank held the Fabricator back until run 1's end.
            let lab_chain = sparse && t != goal && goal == "research_lab" && may_buy(v, &goal);
            if !may_buy(v, &t) && !lab_chain {
                break;
            }
            if Builder::try_buy(p, &t) {
                // The planner's next pick stands on what was just bought.
                self.consult(p);
                continue;
            }
            // At sparse looks land is a step of the chain (171): bought once credits cover
            // the land alone, then the step tried again.
            if sparse && Builder::buy_land_for(p, &t) && Builder::try_buy(p, &t) {
                continue;
            }
            // The planner's pick is the only one: nothing else from spare credits. Nor
            // does a fixed script buy off its list.
            if self.brain.is_some() || self.dir.only {
                break;
            }
            // Credits to spare beyond the target: the best affordable other.
            let v = p.view();
            let keep = price(v, &t, "credits");
            let spare = amount(v, "credits") - keep;
            let other = self.b.ranked(v).into_iter().map(|(id, _)| id).find(|id| {
                *id != t
                    && v.buildings.iter().any(|b| {
                        b.id == *id && b.affordable && credits_price(b) <= spare && self.dir.keeps_bank(v, &b.cost)
                    })
                    && self.b.resolve(v, id) == id.as_str()
            });
            match other {
                Some(id) if Builder::try_buy(p, &id) => {}
                _ => break,
            }
        }
        target
    }

    /// The best-scored building whose missing inputs can be made or bought.
    /// A target short of an input nothing makes and no command buys (circuits)
    /// works toward that input's maker, or the building that unlocks it.
    /// A step costing more of a resource than its cap holds can never be
    /// bought, and waiting on it deadlocks: [`Builder::resolve`] already
    /// plans storage for an over-cap building, so this is the storage itself
    /// over its cap (a Storage Depot's cost grows 1.5x a buy, the cap it adds
    /// linearly). Then the building itself is the target if it fits its caps
    /// (an Arbitrage Engine resolved to a Solar Panel that needs a ninth
    /// depot), else it is skipped. Returns the step and the building it works
    /// toward (the same when the step is the building itself).
    fn reachable_target(&self, v: &View) -> Option<(String, String)> {
        // The planner's pick (189), with the directives' own firsts (a tactic's target, the
        // committed Nationalist's Recreation Dome) ahead of it; no builder weights.
        if let Some(a) = self.advice() {
            let mut ranked: Vec<(String, i64)> = a.target.iter().map(|t| (t.clone(), 1)).collect();
            self.dir.rank_target(v, &mut ranked);
            return ranked.into_iter().find(|(id, s)| *s > 0 && v.building(id).is_some_and(|b| b.unlocked && !over_cap(v, b))).map(|(id, _)| (id.clone(), id));
        }
        // A fixed script (189): its build order's next entry, never the builder's own pick.
        let mut ranked = if self.dir.only { Vec::new() } else { self.b.ranked(v) };
        self.dir.rank_target(v, &mut ranked);
        for (id, _) in ranked {
            let Some(b) = [self.b.resolve(v, &id), id.as_str()]
                .into_iter()
                .filter_map(|t| v.building(t))
                .find(|b| !over_cap(v, b))
            else {
                continue;
            };
            let t = b.id.to_string();
            // The whole chain at a look (Matt, 2026-11-28; 154): an input bought
            // by command costing more than an idle maker of it works toward the
            // maker first (a Smelter, not 20 bought titanium a Fabricator).
            if let Some(step) = self.maker_first(v, b).filter(|_| self.b.sparse()) {
                return Some((step, t));
            }
            let mut ok = true;
            for (res, &need) in &b.cost {
                if amount(v, res) >= need || res == "credits" {
                    continue;
                }
                let bridged = BRIDGES.iter().any(|(r, c)| r == res && command_unlocked(v, c));
                let made = made(v, res);
                if bridged || made {
                    continue;
                }
                ok = false;
                if let Some(step) = Self::toward_maker(v, res) {
                    let step = self.b.resolve(v, step);
                    if v.buildings.iter().any(|m| m.id == step && !over_cap(v, m)) {
                        return Some((step.to_string(), t.clone()));
                    }
                }
            }
            if ok {
                return Some((t.clone(), t));
            }
        }
        None
    }

    /// For a target short of an input no running building makes: its
    /// cheapest unlocked maker, resolved, when that costs fewer credits than
    /// the shortfall bought by command (154). None when bridging is cheaper,
    /// the maker is over a cap, or it is the target itself.
    fn maker_first(&self, v: &View, b: &hh_core::view::BuildingView) -> Option<String> {
        for (res, &need) in &b.cost {
            let have = amount(v, res);
            // Owned, not running, counts too: a maker paused at its cap is no
            // reason to buy another.
            let owned = v.buildings.iter().any(|x| x.owned > 0 && x.produces.contains_key(res));
            if res == "credits" || have >= need || owned {
                continue;
            }
            let bridge = BRIDGES
                .iter()
                .find(|(r, c)| r == res && command_unlocked(v, c))
                .map(|(_, c)| command_cost(v, c, "credits").mul_int(ceil_int(need - have)));
            let Some(bridge) = bridge else { continue };
            let maker = v
                .buildings
                .iter()
                .filter(|m| m.unlocked && m.id != b.id && m.produces.contains_key(res) && !over_cap(v, m))
                .min_by_key(|m| credits_price(m));
            let Some(m) = maker else { continue };
            // The maker's own price, its short inputs bought by command too
            // (one no command buys and nothing makes rules it out).
            let mut price = credits_price(m);
            let mut ok = true;
            for (r, &n) in m.cost.iter().filter(|(r, _)| *r != "credits") {
                let short = n - amount(v, r);
                if short <= Fx::ZERO || made(v, r) {
                    continue;
                }
                match BRIDGES.iter().find(|(x, c)| x == r && command_unlocked(v, c)) {
                    Some((_, c)) => price += command_cost(v, c, "credits").mul_int(ceil_int(short)),
                    None => ok = false,
                }
            }
            if !ok || price >= bridge {
                continue;
            }
            let step = self.b.resolve(v, m.id);
            if step != b.id && v.buildings.iter().any(|x| x.id == step && !over_cap(v, x)) {
                return Some(step.to_string());
            }
        }
        None
    }

    /// The first step toward a building that makes `res`: the maker if
    /// unlocked, else the building its unlock asks for.
    fn toward_maker<'v>(v: &'v View, res: &str) -> Option<&'v str> {
        for m in v.buildings.iter().filter(|m| m.produces.contains_key(res)) {
            if m.unlocked {
                return Some(m.id);
            }
            if let Requirement::Building { building, .. } = &m.requires {
                if v.buildings.iter().any(|x| x.id == *building && x.unlocked) {
                    return Some(building);
                }
            }
        }
        None
    }

    /// Whether research `id` is worth science: directed or in [`RESEARCH`]
    /// (an open project no longer holds research back; it takes a share).
    fn worth(&self, id: &str) -> bool {
        self.dir.wants_research(id) || RESEARCH.contains(&id)
    }

    /// The research it wants next: the directed one first, then [`RESEARCH`]
    /// order.
    fn next_research<'v>(&self, v: &'v View) -> Option<&'v hh_core::view::ResearchView> {
        // The planner's pick (189), in place of the order.
        if let Some(a) = self.advice() {
            return a.research.as_deref().and_then(|id| v.research.iter().find(|r| r.id == id && r.visible && !r.done));
        }
        self.dir
            .research_order()
            .filter(|id| !self.dir.only || self.dir.first_research.iter().any(|r| r == id))
            .filter_map(|id| v.research.iter().find(|r| r.id == id))
            .find(|r| r.visible && !r.done && self.worth(r.id))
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
        let short = super::ceil_int(r.cost - amount(v, "science"));
        (short > 0 && command_unlocked(v, "buy_science")).then_some(short as u32)
    }

    /// Science is spoken for while research worth it is visible and unbought.
    fn science_wanted(&self, v: &View) -> bool {
        if self.brain.is_some() {
            return self.next_research(v).is_some();
        }
        RESEARCH
            .iter()
            .any(|id| v.research.iter().any(|r| r.id == *id && r.visible && !r.done && self.worth(id)))
    }

    fn projects(&self, p: &mut Player, target: Option<&str>) {
        let v = p.view();
        if self.dir.hoard || self.dir.only {
            let stops: Vec<Action> = v
                .projects
                .iter()
                .flat_map(|o| o.rates.iter().filter(|(_, r)| **r > Fx::ZERO).map(move |(res, _)| (o.id, res)))
                .map(|(id, res)| Action::SetProjectRate { project: id.to_string(), resource: res.clone(), rate: Fx::ZERO })
                .collect();
            for a in stops {
                let _ = p.apply(&a);
            }
            return;
        }
        // The pushed one alone; else the cheapest movable open `run` project
        // (its reward is live for the rest of this run) beside the first open
        // other one in order, so a slow `run` project never blocks a
        // `timeline` one.
        let open: Vec<&hh_core::view::ProjectView> = self
            .dir
            .project_order()
            .filter_map(|id| v.projects.iter().find(|p| p.id == id))
            .filter(|p| p.unlocked && !p.completed)
            // Under the planner (189) only the goal's projects: the plan phase's and the
            // act's capstone. Another's credits and science are the goal's.
            .filter(|p| self.brain.is_none() || self.dir.side(p.id) || is_capstone(v, p.id) || self.dir.pushes(p.id))
            .fold(Vec::new(), |mut o: Vec<&hh_core::view::ProjectView>, p| {
                // The pushed one is also in PROJECTS: once each.
                if !o.iter().any(|x| x.id == p.id) {
                    o.push(p);
                }
                o
            });
        // Every cost must be able to move: on hand, or made by a building.
        let can_move = |p: &hh_core::view::ProjectView| {
            p.costs.keys().all(|res| {
                amount(v, res) > Fx::ZERO || v.buildings.iter().any(|b| b.active > 0 && b.produces.contains_key(res))
            })
        };
        let total = |p: &hh_core::view::ProjectView| p.costs.values().fold(Fx::ZERO, |s, x| s + *x);
        // Committed: Blueprint Archive and Lunar Cartography side by side, at
        // the cap, while either is open (131: about 70 days from the bank).
        let parallel: Vec<&hh_core::view::ProjectView> =
            open.iter().filter(|p| self.dir.side(p.id)).copied().collect();
        // An act's capstone (177: the Telescope, the quest's own goal) once open
        // comes before the order's other non-`run` projects.
        let capstone = open.iter().find(|p| is_capstone(v, p.id)).copied();
        let chosen: Vec<&hh_core::view::ProjectView> = match open.iter().find(|p| self.dir.pushes(p.id)) {
            _ if !parallel.is_empty() => parallel.clone(),
            Some(p) => vec![*p],
            None => {
                let cheap_run = open.iter().filter(|p| p.scope == "run" && can_move(p)).min_by_key(|p| total(p));
                let other = capstone.or_else(|| open.iter().find(|p| p.scope != "run").copied());
                cheap_run.into_iter().copied().chain(other).collect()
            }
        };
        if chosen.is_empty() {
            return;
        }
        let keep = target.map_or(Fx::ZERO, |t| price(v, t, "credits"));
        let fund_waits = self.next_research(v).is_some_and(|r| self.dir.fund_research().contains(&r.id));
        let advice = self.advice();
        let plan_research_waits = self.next_research(v).is_some_and(|r| advice.is_some() || self.dir.wants_research(r.id));
        // The planner's pending purchase (189) is a build-out too: a project takes nothing
        // its price asks for.
        let growing = advice.is_some_and(|a| a.growing);
        let held = |res: &str| advice.is_some_and(|a| a.growing && a.hold.contains_key(res));
        let out_takes = |res: &str| if advice.is_some() { !held(res) } else { BUILD_OUT_TAKES.contains(&res) };
        let building_out = self.building_out(v) || growing;
        let mut want = Vec::new();
        for proj in &chosen {
            let side = parallel.iter().any(|x| x.id == proj.id);
            let capstone = is_capstone(v, proj.id);
            let pushed = self.dir.pushes(proj.id) || side || capstone;
            // Side by side, every resource moves on its own, so spending the credits on
            // hand to zero doesn't stop the others for a look (147 found the rates
            // flapping on and off every look; fixed for every player, 148).
            let movable = side || capstone || can_move(proj);
            for res in proj.costs.keys() {
                let max = proj.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let rate = if !movable {
                    Fx::ZERO
                } else if capstone {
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
                    let share = (!self.dir.capstone_share.is_empty()).then(|| i64::from(self.dir.capstone_share.get(res).copied().unwrap_or(0)));
                    match res.as_str() {
                        "science" if super::science_short(v).is_some() => Fx::ZERO,
                        // An arc plan's (any `share` phase's) wanted research waiting, Fund's
                        // and the tool's included, keeps the science (186: at a full science
                        // share run 3 never bought Propellant Synthesis, so never an Ice
                        // Extractor, and its Fabricators starved of ice).
                        "science" if share.is_some() && plan_research_waits => Fx::ZERO,
                        // An arc plan's share (183): its percent of the surplus, in place of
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
                    match res.as_str() {
                        // None while the Blueprints wait on science: the base's buildings come first.
                        "science" if super::science_short(v).is_some() => Fx::ZERO,
                        // Committed: none while Fund's research waits (the
                        // run-2 Blueprint Archive took it for 1,300 days: 130).
                        // In run 1 the side-by-side projects come first
                        // (rank 5 waits for run 2 anyway, 131).
                        "science" if fund_waits && !(side && v.run == 1) => Fx::ZERO,
                        // At sparse looks a plan's research waiting keeps the science
                        // (170: a project's share of it over a casual gap left run 1 at
                        // the Blueprints wherever 1.4 opened the projects first).
                        "science" if (self.b.sparse() || advice.is_some()) && plan_research_waits => Fx::ZERO,
                        // All of it, unless research is waiting: then a share.
                        "science" if !self.science_wanted(v) => max,
                        "science" => max.mul_ratio(self.science_share, 100),
                        // Side by side: all on hand, at most the cap (they
                        // come before the next building, 131).
                        r if held(r) => Fx::ZERO,
                        "credits" if side => {
                            let keep = Fx::from_int(i64::from(self.dir.reserve.unwrap_or(0)));
                            (amount(v, "credits") - keep).max(Fx::ZERO).min(max)
                        }
                        // Pushed: everything past the target's price.
                        "credits" if pushed => (amount(v, "credits") - keep).max(Fx::ZERO).min(max),
                        // A tenth of the credits past twice the target's price and 200.
                        "credits" => {
                            let spare = amount(v, "credits") - keep.mul_int(2) - Fx::from_int(200);
                            spare.mul_ratio(1, 10).max(Fx::ZERO).min(max)
                        }
                        _ if side => max,
                        _ => self.project_rate.min(max),
                    }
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
                    want.push(Action::SetProjectRate { project: other.id.to_string(), resource: res.clone(), rate: Fx::ZERO });
                }
            }
        }
        for a in want {
            let _ = p.apply(&a);
        }
    }

    /// Extra pads carry a good at its cap (not He-3, not the target's).
    fn pads(&self, p: &mut Player, target: Option<&str>) {
        let v = p.view();
        let mut sets = Vec::new();
        if self.dir.diversify {
            // Goods with a maker running, dearest first (the view has no
            // prices: [`DEAREST`], the baseline's order).
            let first: Option<String> = v.pads.first().and_then(|p| p.good.clone());
            let others: Vec<String> = DEAREST
                .iter()
                .filter(|g| v.markets.iter().any(|m| m.good == **g))
                .filter(|g| v.buildings.iter().any(|b| b.active > 0 && b.produces.contains_key(**g)))
                .map(|g| g.to_string())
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
    fn programs(&self, p: &mut Player, target: Option<&str>, gap: u64) {
        if self.cond && p.view().if_open {
            self.load_at_reset(p);
        }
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
        // Condition programs once the game allows them: one fixed text each.
        // (Its templates guard with `if`, a global project's unlock.)
        let cond = self.cond && v.if_open;
        // The ship cycle falls short while the target waits on an input only
        // a purchase brings: then the main program is a hand plan that buys it.
        let ship = cond && !bridge_due(v, target);
        want[main] = if ship {
            ship_cycle(v, filler, self.ship_loads, self.fill)
        } else if gap <= self.hand_gap {
            // Twice what reaches the latest next look; a constant, so the text
            // changes only when what is due does.
            let fill = (2 * self.max_gap.max(gap) * u64::from(left.max(1))).min(1000) as u32;
            hand_plan(v, &pads, target, filler, fill, self.wait_demand, self.loads)
        } else {
            standing_cycle(v, &pads, target, filler, self.loads, gap)
        };
        // Science for the next Blueprints on sale, ahead of the rest, from the
        // credits past the target's price (as the bridges buy).
        // A plan's `science` (148): for the next wanted research, from every credit.
        let short = if self.dir.buy_science { self.science_for_research(v) } else { super::science_short(v) };
        if let Some(short) = short {
            let each = command_cost(v, "buy_science", "credits");
            let keep = if self.dir.buy_science { Fx::ZERO } else { target.map_or(Fx::ZERO, |t| price(v, t, "credits")) };
            let spare = amount(v, "credits") - keep;
            let n = if each > Fx::ZERO { (spare / each).floor_int().min(i64::from(short)) } else { 0 };
            if n > 0 {
                want[main].insert(0, e("buy_science", n as u32));
            }
        }
        // Dream, while the run still builds.
        let bored = v.boredom.amount.mul_int(100) >= v.boredom.cap.mul_int(self.dream_at);
        let building = v.day.saturating_sub(self.built_day) < self.stale_days;
        if let Some(tool) = self.dir.tool_command() {
            // Holding boredom down: Dream (or the committed axis's Theorize)
            // from a third of the cap ([`sustain_dreamers`] processors).
            let third = v.boredom.amount.mul_int(3) >= v.boredom.cap;
            // Theorize spends science: not while Fund's research (or the
            // Blueprints before it) waits on it.
            let science_free = tool != "theorize"
                || self.next_research(v).is_none_or(|r| r.affordable || !self.dir.fund_research().contains(&r.id));
            // Fund's processors come first: late in a long run the tool's
            // count grows with boredom and took them all (131).
            let fund_seat = self
                .dir
                .funded_axis()
                .filter(|(a, _)| command_unlocked(v, &format!("fund_{a}")) && FUND < want.len())
                .map_or(0, |(_, n)| n);
            // Nor, under the planner (189), while the goal asks for science.
            let science_free = science_free && !(tool == "theorize" && self.advice().is_some_and(|a| a.science_spoken));
            // A tool whose step relieves less than a day's growth holds nothing on one
            // processor (191: Theorize's 0.4): it takes the spare processors, never the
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
        } else if cond && building && command_unlocked(v, "dream") && left > 1 && dream < want.len() {
            // The Dream watch: dreams past `dream_at`% of the cap, else computes.
            want[dream] = dream_watch(self.dream_at, filler, self.dream_fill);
            procs[dream] = 1;
            left -= 1;
        } else if !cond && bored && building && command_unlocked(v, "dream") && left > 1 && dream < want.len() {
            want[dream] = vec![e("dream", 1)];
            procs[dream] = 1;
            left -= 1;
        }
        // Fund an ideology axis; not while a capstone is open (177: Fund's 5 credits
        // a day ran before the projects' drain and left the Telescope no credits).
        let capstone_open = v.projects.iter().any(|p| p.unlocked && !p.completed && is_capstone(v, p.id));
        if capstone_open {
        } else if let Some((axis, fund_procs)) = self.dir.funded_axis() {
            let cmd = format!("fund_{axis}");
            // The planner's pending purchase (189) comes before Fund's steps, as before a
            // project's funding: Fund's credits a step would keep its price out of reach.
            // Fund seats only the processors the credits past that price pay for until
            // the next look (seated whenever the price was on hand, its steps took it
            // back under and a rank run flapped to 96%).
            let hold = self.advice().filter(|a| a.growing).and_then(|a| a.hold.get("credits").copied());
            let a_step = command_cost(v, &cmd, "credits").mul_int(gap.max(1) as i64);
            let paid_for = match hold {
                Some(c) if a_step > Fx::ZERO => ((amount(v, "credits") - c) / a_step).floor_int().clamp(0, i64::from(u32::MAX)) as u32,
                _ => u32::MAX,
            };
            if command_unlocked(v, &cmd) && left > 1 && FUND < want.len() && paid_for > 0 {
                // Under the planner, no more seats than the credits a day pay for (191).
                let worth = self.brain.as_ref().map_or(u32::MAX, Brain::fund_seats);
                let n = fund_procs.min(left - 1).min(paid_for).min(worth);
                want[FUND] = vec![e(&cmd, 1)];
                procs[FUND] = n;
                left -= n;
            }
        } else if self.fund && left > 2 && FUND < want.len() {
            if let Some(axis) = own_axis(v) {
                let cmd = format!("fund_{axis}");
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
        // looks. Its `if`s cost a step each (one when false), so the filler
        // computes less than it did while they were free (rev 19).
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
            let left_steps = p.entries.last().map_or(0, |l| u64::from(l.count().saturating_sub(p.step)));
            hand && i == main
                && due == 0
                && in_filler(i)
                && p.entries.last() == want[i].last()
                && left_steps >= gap * u64::from(procs[main].max(1))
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
        for i in (0..procs.len()).filter(|&i| procs[i] < cur[i]) {
            let _ = p.apply(&Action::SetProcessors { program: i as u32, processors: procs[i] });
        }
        for i in (0..procs.len()).filter(|&i| procs[i] > cur[i]) {
            let _ = p.apply(&Action::SetProcessors { program: i as u32, processors: procs[i] });
        }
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
    /// and the view's rates), boredom reaching `dream_at`, the pad's cooldown
    /// ending, and the day a stale run would retire; at least `min_gap`, at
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
        if command_unlocked(v, "dream") {
            let at = v.boredom.cap.mul_ratio(self.dream_at, 100);
            if let Some(t) = super::ticks_to(v.boredom.amount, at, v.boredom.rate) {
                sooner(&mut soon, t);
            }
        }
        if let Some(pad) = v.pads.iter().find(|p| p.active && p.cooldown > 0) {
            sooner(&mut soon, u64::from(pad.cooldown));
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
        self.follow_plan(p.view());
        // The planner under the author (189) replaces the plan's build order, labs and
        // research; the phase's other fields stand.
        if self.brain.is_some() {
            self.dir.labs = 0;
            self.dir.build.clear();
            self.dir.first_research.clear();
            self.dir.skip = false;
            self.dir.chain = false;
            self.consult(p);
            // Side-by-side projects it puts out of this run's reach give way to the rest.
            if let Some(a) = self.brain.as_ref().map(Brain::advice) {
                self.dir.side_by_side.retain(|id| !a.drop.contains(id));
            }
        }
        self.b.reserve = self.dir.energy_reserve(self.reserve, p.view());
        // The last gap stands in for the next (it is chosen after building).
        self.b.horizon = if self.gap > self.hand_gap { self.gap } else { 0 };
        self.track(p.view());
        if run != self.run || built != self.built {
            self.run = run;
            self.built = built;
            self.built_day = day;
        }
        let v = p.view();
        // A plan phase's `retire` (180: run 2 retires at rank 5, Act 1's three-run arc).
        // Under the planner (189) a run earning above its own average is not stale.
        let earning = self.brain.as_ref().is_some_and(|b| b.above_average(v));
        if v.can_retire && (self.dir.retire_now || (self.dir.retires_stale(v) && !earning && day.saturating_sub(self.built_day) >= self.stale_days)) {
            let _ = p.apply(&Action::Retire);
            let v = p.view();
            self.run = v.run;
            self.built = v.run_stats.buildings_built;
            self.built_day = v.day;
            self.track(p.view());
            // Under the planner (189) the look ends here too: its advice was the ended
            // run's, and a watch (`axes --reference`) forks the new run before anything
            // is spent in it. The new run's first look comes a day on.
            if self.brain.is_some() {
                self.gap = 1;
                return;
            }
            if self.stop_at_retire {
                return;
            }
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
        // How long until it looks again decides how it writes programs.
        let gap = self.plan_gap(p.view(), target.as_deref());
        // Pausing pays only while it looks often enough to undo it.
        let paused = if gap <= self.hand_gap && self.dir.pause.unwrap_or(self.pause) { target.as_deref() } else { None };
        self.pause_for(p, paused, gap > self.hand_gap);
        self.projects(p, target.as_deref());
        super::pick_cargo(p);
        super::hand_launch(p);
        self.pads(p, target.as_deref());
        self.programs(p, target.as_deref(), gap);
        self.gap = gap;
        // Last, so its project funding (the Dyson Sphere) outlives the
        // author's own stop of every project but its pick.
        if self.brain.as_ref().is_none_or(Brain::later_acts) {
            super::arc::act(p);
        }
        let v = p.view();
        self.last_note = format!(
            "target {}, credits {}, processors {}, gap {gap}",
            target.as_deref().unwrap_or("-"),
            amount(v, "credits").floor_int(),
            v.processors
        );
        if let Some(a) = self.advice() {
            self.last_note = format!("{}; {}", self.last_note, a.note);
            if !self.policy_note.is_empty() {
                self.last_note = format!("{}; strategy {{{}}}", self.last_note, std::mem::take(&mut self.policy_note));
            }
        }
    }
}
