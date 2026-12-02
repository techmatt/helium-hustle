//! `hh-sim search`: plans found by rollout (Matt, 2026-11-28; 147). Offline and
//! deterministic: each candidate plan plays run 1 on the plan-runner (the author with
//! the plan, `agents/plan.rs`) on a few seeds, and a lexicographic score ranks it:
//!
//! 1. the run-1 project ruling (docs/rulings/sim.md): Blueprint Archive and Lunar
//!    Cartography done in run 1, counted over seeds;
//! 2. timing: the run-1 days of 1.3 Full Load, 1.4 Supply Line and the later of the
//!    two projects, summed (an unmet one counts as the run's length plus `MISS`);
//! 3. credits earned in run 1.
//!
//! Tiers (148): `skilled` searches every field; `medium` only coarse plans ([`coarse`]:
//! at most [`COARSE_PHASES`] phases, labs, research, bank, fund and hold, no build order,
//! science, reserve or switches), so the medium player stays a coarser planner than the
//! skilled one; `casual` (149) keeps coarse plans too, played at casual's knobs
//! ([`CASUAL_KNOBS`]), then takes the smallest plan scoring as well; `axis_<axis>_<skill>`
//! plays the plan on that axis (its `axis` set) in
//! `hh-sim axes`'s case (skilled: a new game, Act 1's three-run arc, 180: to the end of
//! run [`ARC_RUNS`], the Telescope done or not; medium: a new game, up to
//! [`MEDIUM_RUNS`] runs, 170) and scores, after the run-1 projects (skilled only), rank 5 reached (skilled: in
//! run 2, with run 1 under 80% of its score, the parity bars), then (skilled, 180) the
//! Telescope completed by the end of run 3, then (medium, 171) rank 5
//! within one run from the medium start, the parity bar's case, then the career days to
//! it, both cases' summed, skilled adding the Telescope's career day (no credits term;
//! skilled's run-3 economy a tiebreak). `--agent` reads run 1 whatever the tier.
//!
//! **Method: steepest-ascent local search from several starting plans.** A plan is
//! a handful of discrete fields per phase (lab count, a research list, bank and fund
//! lists, switches, a landmark), so there is no gradient or continuous space for a
//! CMA-style method; each candidate costs a few runs, so a neighborhood of single-field
//! changes (every phase, every field) is cheap to play in full on the threads, and the
//! best improving move is kept until none improves or the budget is spent. Several
//! starting points (the current tier plan, the hand-tuned rule, Matt's career) guard
//! against one basin. Every evaluation is cached by the plan's JSON, and results come
//! back in candidate order, so the search is the same on any thread count.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::{Config, Fx, Session};

use crate::agents::author::Author;
use crate::agents::plan::{read_plans, Phase, Plan, PlanFile, PLANS_PATH};
use crate::agents::{Knobs, Player};
use crate::axes::Read;
use crate::career::{self, Watch};
use crate::{usage, Fail, BASELINE, THREADS};

pub mod arc;
mod cli;
mod moves;

pub use cli::run;
pub use moves::*;

/// The run-1 projects of the ruling (rulings/sim.md, *Projects in skilled run 1*).
pub const RULING: [&str; 2] = ["blueprint_archive", "lunar_cartography"];
/// Quests 1.3 Full Load and 1.4 Supply Line.
const QUESTS: [&str; 2] = ["qfull_load", "qtrade"];
/// Days a missed landmark adds past the run's end (search strategy, not a rule).
const MISS: u64 = 500;
/// Days an axis case scores when it breaks a skilled parity bar (rank 5 in run 1, or run 1
/// at 80% of its score): more than any two runs played (search strategy).
const EARLY: u64 = 100_000;

/// The economy's weights (178): each resource's output (180: run 3's, the arc's economy
/// run) in thousandths of its weight, summed; a tiebreak after the arc's days.
/// Search strategy: the weights are 178's sanity floor for the Telescope (a fixed scale,
/// no longer its costs since 180).
pub const ECONOMY: [(&str, i64); 5] = [("credits", 8000), ("titanium", 2000), ("circuits", 2000), ("science", 3000), ("he3", 2000)];

/// A window's economy score ([`ECONOMY`]).
pub fn economy(made: &BTreeMap<String, Fx>) -> i64 {
    ECONOMY.iter().map(|(g, w)| made.get(*g).copied().unwrap_or(Fx::ZERO).mul_int(1000).floor_int() / w).sum()
}

/// What run 1 did under a plan on one seed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run1 {
    pub seed: u64,
    pub days: u64,
    pub forced: bool,
    /// Run-1 day of each quest and project done (career log ids).
    pub quests: BTreeMap<String, u64>,
    pub projects: BTreeMap<String, u64>,
    pub research: Vec<(String, u64)>,
    pub credits: i64,
    /// Credits run 1 spent buying goods the player can make on the Moon ([`BOUGHT`]:
    /// Buy Regolith, Ice, Titanium and Propellant; Buy Science is not counted).
    pub waste: i64,
    /// Axis searches: rank 5 reached, and the career days to it (else all days
    /// played plus `MISS`), in place of run 1's timing.
    pub reached: bool,
    pub axis_days: Option<u64>,
    /// Medium axis searches (171): the medium-start case's rank 5 within one run, and
    /// its day (else the run's days plus `MISS`), added to the timing.
    pub start_reached: Option<bool>,
    pub start_days: Option<u64>,
    /// Skilled axis searches: what run 3 made ([`economy`]; 178 read run 2 after rank 5).
    pub economy: i64,
    /// Skilled axis searches (180, the three-run arc): the act's capstone completed by the
    /// end of run [`ARC_RUNS`], and the career days to it (else [`ARC_MISS`] plus twice
    /// its unpaid thousandths, summed over its costs), added to the timing.
    pub capstone: bool,
    pub capstone_days: Option<u64>,
}

impl Run1 {
    fn ruling(&self) -> i64 {
        RULING.iter().filter(|p| self.projects.contains_key(**p)).count() as i64
    }

    fn timing(&self) -> u64 {
        if let Some(d) = self.axis_days {
            return d + self.start_days.unwrap_or(0) + self.capstone_days.unwrap_or(0);
        }
        let day = |m: Option<&u64>| m.copied().unwrap_or(self.days + MISS);
        let q: u64 = QUESTS.iter().map(|q| day(self.quests.get(*q))).sum();
        let p = RULING.iter().map(|p| day(self.projects.get(*p))).max().unwrap_or(0);
        q + p
    }
}

/// A plan's score over seeds: compared lexicographically (bigger is better).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score {
    pub ruling: i64,
    /// Axis searches: cases reaching rank 5 (0 for the run-1 tiers).
    pub reached: i64,
    /// Skilled axis searches (180): cases completing the act's capstone by the end of
    /// run [`ARC_RUNS`], ranked after rank 5 by run 2 (0 for every other tier).
    pub capstone: i64,
    /// Medium axis searches (171): medium-start cases reaching rank 5 within one run,
    /// ranked after the new-game cases (None for every other tier).
    pub start_reached: Option<i64>,
    /// Negated summed days (sooner is bigger).
    pub timing: i64,
    /// Skilled axis searches: what run 3 made, summed ([`economy`]; 180, was 178's run 2
    /// after rank 5); the last tiebreak before waste and credits.
    pub economy: i64,
    /// Negated credits spent buying goods the player could make ([`Run1::waste`];
    /// Matt, 2026-11-28; 164: below the landmark days, above the credits tiebreak).
    pub waste: i64,
    pub credits: i64,
}

impl std::fmt::Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let start = self.start_reached.map_or(String::new(), |n| format!(", start rank5 {n}"));
        let econ = if self.economy != 0 { format!(", economy {}", self.economy) } else { String::new() };
        let cap = if self.capstone != 0 { format!(", telescope {}", self.capstone) } else { String::new() };
        write!(f, "ruling {}, rank5 {}{cap}{start}, days {}{econ}, bought {}, credits {}", self.ruling, self.reached, -self.timing, -self.waste, self.credits)
    }
}

pub fn score(runs: &[Run1]) -> Score {
    let starts: Vec<bool> = runs.iter().filter_map(|r| r.start_reached).collect();
    Score {
        ruling: runs.iter().map(Run1::ruling).sum(),
        reached: runs.iter().map(|r| i64::from(r.reached)).sum(),
        capstone: runs.iter().map(|r| i64::from(r.capstone)).sum(),
        start_reached: (!starts.is_empty()).then(|| starts.iter().map(|&x| i64::from(x)).sum()),
        timing: -(runs.iter().map(Run1::timing).sum::<u64>() as i64),
        economy: runs.iter().map(|r| r.economy).sum(),
        waste: -runs.iter().map(|r| r.waste).sum::<i64>(),
        credits: runs.iter().map(|r| r.credits).sum(),
    }
}

struct Watch1 {
    run1: Run1,
    done: bool,
    /// Credits on [`BOUGHT`] so far this run.
    wasted: Fx,
}

/// The goods whose buying counts as waste (Matt, 2026-11-28; 164: credits spent
/// buying resources the player could make), each with its Buy command. Every one has
/// a lunar maker in run 1; science is bought on purpose (a plan's `science`).
const BOUGHT: [(&str, &str); 4] = [("regolith", "buy_regolith"), ("ice", "buy_ice"), ("titanium", "buy_titanium"), ("propellant", "buy_propellant")];

/// Credits the day's programs spent on [`BOUGHT`]: the units their Buy commands made
/// (`program:<n>` flows; no other command makes these goods) at the command's price.
fn bought_today(s: &Session) -> Fx {
    let c = hh_core::content::content();
    let mut total = Fx::ZERO;
    for (good, cmd) in BOUGHT {
        let Some(by) = s.state.run.today.flows.get(good) else { continue };
        let units: Fx = by.iter().filter(|(src, _)| src.starts_with("program:")).map(|(_, f)| f.produced).sum();
        let made = c.command(cmd).and_then(|x| x.produces.get(good)).copied().unwrap_or(Fx::ONE);
        let price = c.command(cmd).and_then(|x| x.costs.get("credits")).copied().unwrap_or(Fx::ZERO);
        if units > Fx::ZERO && made > Fx::ZERO {
            total += units * price / made;
        }
    }
    total
}

impl Watch for Watch1 {
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        let earned = s.state.run.stats.credits_earned;
        let day = s.state.run.day;
        s.advance(1);
        if s.state.career.run_number != 1 {
            self.end(s, earned, day);
        } else if !self.done {
            self.wasted += bought_today(s);
        }
        Ok(())
    }

    fn retired(&mut self, p: &mut Player) {
        let (earned, day) = p.state().career.last_run.as_ref().map_or((Fx::ZERO, 0), |r| (r.stats.credits_earned, r.days));
        self.end(p.session(), earned, day);
    }

    fn done(&self, _s: &Session) -> bool {
        self.done
    }
}

impl Watch1 {
    fn end(&mut self, s: &Session, earned: Fx, day: u64) {
        if self.done {
            return;
        }
        self.done = true;
        self.read(s, earned, day);
    }

    fn read(&mut self, s: &Session, earned: Fx, day: u64) {
        let g = &s.state;
        self.run1.days = day;
        self.run1.credits = earned.floor_int();
        self.run1.waste = self.wasted.floor_int();
        for e in g.career.log.iter().filter(|e| e.run == 1) {
            match e.kind.as_str() {
                "quest" => {
                    self.run1.quests.entry(e.id.clone()).or_insert(e.day);
                }
                "project" => {
                    self.run1.projects.entry(e.id.clone()).or_insert(e.day);
                }
                "research" => self.run1.research.push((e.id.clone(), e.day)),
                "forced_retirement" => self.run1.forced = true,
                _ => {}
            }
        }
    }
}

/// Plays run 1 of `seed` on the plan-runner (`agent`'s knobs, the author's) under `plan`.
pub fn run1(config: &Config, seed: u64, knobs: &Knobs, plan: &Plan, max_ticks: u64) -> Result<Run1, String> {
    let mut agent = Author::new(knobs).with_plan(plan.clone());
    drive_run1(config, seed, &mut agent, max_ticks)
}

/// Plays run 1 of `seed` with any player spec (`--agent`: the oracle on a plan, the
/// proxy), read as the search reads a plan.
pub fn run1_spec(config: &Config, seed: u64, spec: &str, max_ticks: u64) -> Result<Run1, String> {
    let ms = crate::milestones::Milestones::from_json(&crate::read_text(crate::MILESTONES)?)?;
    let mut agent = crate::agents::build(spec, seed, &ms)?;
    drive_run1(config, seed, agent.as_mut(), max_ticks)
}

/// Plays run 1 of a new game of `seed` with `agent`, read by [`Watch1`].
fn drive_run1(config: &Config, seed: u64, agent: &mut dyn crate::agents::Agent, max_ticks: u64) -> Result<Run1, String> {
    let mut s = Session::new(config, seed, None)?;
    let mut w = Watch1 { run1: Run1 { seed, ..Run1::default() }, done: false, wasted: Fx::ZERO };
    career::drive(&mut s, agent, max_ticks, &mut w)?;
    if !w.done {
        // Run 1 still under way at the cap: read it as it stands.
        let (earned, day) = (s.state.run.stats.credits_earned, s.state.run.day);
        w.read(&s, earned, day);
    }
    Ok(w.run1)
}

/// The search's settings.
#[derive(Debug, Clone)]
pub struct Opts {
    pub seeds: Vec<u64>,
    pub budget: usize,
    pub threads: usize,
    pub max_ticks: u64,
    pub knobs: Knobs,
    pub mode: Mode,
    /// `--require R` (164, a read, never a tier's search): each seed whose run 1 doesn't
    /// buy research `R` costs [`REQUIRE`] ruling cases, so the search finds the best plan
    /// that researches it.
    pub require: Option<String>,
}

/// Ruling cases a seed missing `--require`'s research, or casual's past-Blueprints bar
/// ([`past_blueprints`]), costs: more than all seeds' cases.
const REQUIRE: i64 = 100;

/// What a tier's search plays and keeps (148).
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// Run 1 from a new game, every field (the skilled tier).
    Run1,
    /// Run 1, coarse plans only (the medium tier).
    Coarse,
    /// Run 1, coarse plans only, played at the casual player's looks (149:
    /// [`CASUAL_KNOBS`]).
    Casual,
    /// `hh-sim axes`'s case on an axis at a skill; coarse at medium.
    Axis { axis: &'static str, skill: &'static str },
}

impl Mode {
    fn coarse(&self) -> bool {
        matches!(self, Mode::Coarse | Mode::Casual | Mode::Axis { skill: "medium", .. })
    }

    /// Whether the tier's search may play `p`: coarse where the tier is, casual's
    /// plan keeps its research phase after the Blueprints (164), and only the skilled axis
    /// searches, which play the three-run arc, use its landmarks (180).
    fn keeps(&self, p: &Plan) -> bool {
        let arc = matches!(self, Mode::Axis { skill: "skilled", .. });
        (!self.coarse() || coarse(p)) && (*self != Mode::Casual || has_research_phase(p)) && (arc || !uses_arc(p)) && (!arc || retires_at_rank5(p))
    }

    /// The tier's moves from `p`: its neighbors the tier [`keeps`](Mode::keeps). The skilled
    /// axis searches (180) change only the arc's phases (from an [`ARC_LANDMARKS`] landmark,
    /// added, changed or dropped), run 1's phases as searched before: a neighborhood a
    /// fifth the size, and run 1's rank-5 race and projects left alone.
    fn moves(&self, p: &Plan) -> Vec<Plan> {
        let arc = matches!(self, Mode::Axis { skill: "skilled", .. });
        let run1 = |q: &Plan| -> Vec<Phase> { q.phases.iter().filter(|ph| !ARC_LANDMARKS.contains(&ph.from.as_str())).cloned().collect() };
        let base = run1(p);
        neighbors(p).into_iter().filter(|q| self.keeps(q) && (!arc || run1(q) == base)).collect()
    }
}

/// The casual player's knobs (player strategy, docs/rulings/sim.md), as in the ladder's
/// `casual=author:<these>,plan=casual` (experiments/ladder.json, experiments/balance.json):
/// its looks at least 110 ticks apart (Matt, 2026-11-28; 149: casual's plan is searched
/// at casual's own looks; Matt, 2026-11-29; 170: a looser gap than 149's 120, casual checking
/// in more often) and nothing else: 149's `reserve=0,loads=40` went once the
/// author resolved a whole purchase chain at a look (154,
/// experiments/results/154_sparse_look_play/).
pub const CASUAL_KNOBS: &str = "min_gap=110";

/// `k=v,...` integer knobs (`--knobs`).
fn parse_knobs(s: &str) -> Result<Knobs, String> {
    let mut m = BTreeMap::new();
    for kv in s.split(',').filter(|x| !x.is_empty()) {
        let (k, v) = kv.split_once('=').ok_or_else(|| format!("--knobs: expected key=value, got {kv:?}"))?;
        if !crate::agents::author::KNOBS.contains(&k) {
            return Err(format!("--knobs: unknown author knob {k:?}"));
        }
        m.insert(k.to_string(), v.parse::<i64>().map_err(|_| format!("--knobs: {k}={v} is not an integer"))?);
    }
    Ok(Knobs(m))
}

/// Runs a medium axis case plays from a new game before it counts as a miss (170; search
/// strategy).
pub const MEDIUM_RUNS: u32 = 3;

/// Act 1's three-run arc (Matt, 2026-11-30; 180): run 1 a standard retirement, run 2 rank 5
/// (1.5) and retiring, run 3 the Deep Space Telescope (1.6). A skilled axis case plays to
/// this run's end, the Telescope done or not.
pub const ARC_RUNS: u32 = 3;

/// Days a Telescope missed by run 3's end scores before its unpaid share: past any three
/// runs played (search strategy, 180).
const ARC_MISS: u64 = 20_000;

/// Runs an axis case plays at `skill`: skilled the arc's [`ARC_RUNS`] (run 1's projects,
/// run 2's rank 5, the Telescope by run 3), medium [`MEDIUM_RUNS`]. The search's
/// `max_ticks` scales with it.
pub fn axis_runs(skill: &str) -> u32 {
    if skill == "skilled" {
        ARC_RUNS
    } else {
        MEDIUM_RUNS
    }
}

/// Plays an axis case under `plan` on the plan-runner, read as a [`Run1`].
fn axis_case(config: &Config, seed: u64, knobs: &Knobs, plan: &Plan, axis: &'static str, skill: &'static str, max_ticks: u64) -> Result<Run1, String> {
    let mut agent = Author::new(knobs).with_plan(plan.clone());
    // Medium from a new game (Matt, 2026-11-29; 170: so the live autoplayer plays the plan
    // from the start), up to `MEDIUM_RUNS` runs. Skilled (180): two runs for rank 5, then on
    // to the end of run `ARC_RUNS`, the Telescope done or not.
    let skilled = skill == "skilled";
    let runs = if skilled { 2 } else { axis_runs(skill) };
    let read = Read { max_runs: runs, max_ticks, fresh: true, window: skilled.then_some(u64::MAX), follow: skilled, last_run: skilled.then_some(ARC_RUNS), ..Read::default() };
    let c = crate::axes::play_agent(config, axis, skill, seed, &mut agent, read)?;
    let mut r = Run1 { seed, ..Run1::default() };
    if let Some(first) = c.runs.first() {
        r.days = first.days;
        r.forced = first.forced;
        r.credits = 0;
        if skill == "skilled" {
            r.projects = first.done.iter().cloned().collect();
        }
    }
    // Skilled (180): what run 3 made, the arc's economy run (run 2 retires at rank 5).
    r.economy = c.last_made.as_ref().map_or(0, |(made, _)| economy(made));
    let before: u64 = c.runs.iter().map(|x| x.days).sum();
    // Skilled, rank 5 in run 1 or a run 1 at 80% of its score breaks a parity bar
    // (rulings/sim.md): scored as not reached, so the search never trades toward it.
    let bar = hh_core::modules::ideology::score_for_rank(&hh_core::Rules::new(config)?, 5);
    let early = skill == "skilled"
        && (c.reached.as_ref().is_some_and(|x| x.0 == 1) || c.runs.first().is_some_and(|x| x.best.mul_int(100) >= bar.mul_int(80)));
    r.reached = c.reached.is_some() && !early;
    r.axis_days = Some(match c.reached.as_ref().filter(|_| !early) {
        // The runs before the reaching one (skilled plays runs after it, 180).
        Some((_, day, _)) => c.runs[..c.reached_run.saturating_sub(1)].iter().map(|x| x.days).sum::<u64>() + day,
        // A broken bar ends the race early (fewer days played): it scores past any
        // honest miss, never under one.
        None if early => EARLY,
        None => before + MISS,
    });
    // The arc's run 3 (180): the Telescope by its end, at its career day; a miss scores
    // `ARC_MISS` plus twice its unpaid thousandths, whatever the days played (a shorter run 3
    // must not score better), so a plan funding more of it ranks higher.
    if skilled {
        let hit = c.capstone_at.filter(|x| x.0 <= ARC_RUNS && r.reached).map(|x| x.2);
        r.capstone = hit.is_some();
        r.capstone_days = Some(hit.unwrap_or(ARC_MISS + 2 * c.capstone_left.max(0) as u64));
    }
    // Medium, the parity bar's own case too (171, 170's follow-up): from the medium start,
    // rank 5 within one run, on a new player with the same plan (one run's ticks).
    if skill == "medium" {
        let mut agent = Author::new(knobs).with_plan(plan.clone());
        let one = max_ticks / u64::from(MEDIUM_RUNS);
        let c = crate::axes::play_agent(config, axis, skill, seed, &mut agent, Read { max_runs: 1, max_ticks: one, ..Read::default() })?;
        let hit = c.reached.as_ref().filter(|x| x.0 == 1).map(|x| x.1);
        r.start_reached = Some(hit.is_some());
        r.start_days = Some(hit.unwrap_or_else(|| c.runs.first().map_or(0, |x| x.days) + MISS));
    }
    Ok(r)
}

/// Plays plans on every seed, in parallel, results in plan order; cached by JSON.
struct Evaluator<'a> {
    config: &'a Config,
    o: &'a Opts,
    cache: BTreeMap<String, (Score, Vec<Run1>)>,
    pub evals: usize,
}

impl Evaluator<'_> {
    fn eval(&mut self, plans: &[Plan]) -> Result<Vec<(Score, Vec<Run1>)>, String> {
        let keys: Vec<String> = plans.iter().map(|p| serde_json::to_string(p).unwrap_or_default()).collect();
        let mut todo: Vec<(usize, u64)> = Vec::new();
        for (i, k) in keys.iter().enumerate() {
            if !self.cache.contains_key(k) && !keys[..i].contains(k) {
                todo.extend(self.o.seeds.iter().map(|&s| (i, s)));
            }
        }
        let out = crate::pool::par_map(todo.len(), self.o.threads, |j| {
            let (i, seed) = todo[j];
            match &self.o.mode {
                Mode::Axis { axis, skill } => axis_case(self.config, seed, &self.o.knobs, &plans[i], axis, skill, self.o.max_ticks),
                _ => run1(self.config, seed, &self.o.knobs, &plans[i], self.o.max_ticks),
            }
        });
        let mut by: BTreeMap<usize, Vec<Run1>> = BTreeMap::new();
        for ((i, _), r) in todo.iter().zip(out) {
            by.entry(*i).or_default().push(r?);
        }
        for (i, runs) in by {
            self.evals += 1;
            let mut s = score(&runs);
            if let Some(r) = &self.o.require {
                s.ruling -= REQUIRE * runs.iter().filter(|x| !x.research.iter().any(|y| y.0 == *r)).count() as i64;
            }
            // Casual's bar (149, 164): run 1 researches past the Blueprints on every seed.
            if self.o.mode == Mode::Casual {
                s.ruling -= REQUIRE * runs.iter().filter(|x| !past_blueprints(x)).count() as i64;
            }
            self.cache.insert(keys[i].clone(), (s, runs));
        }
        Ok(keys.iter().map(|k| self.cache[k].clone()).collect())
    }
}

/// How far past the search seeds a `--write`'s fresh-seed check plays by default (170):
/// search seeds 100-103 check on 1100-1103.
pub const FRESH_OFFSET: u64 = 1000;

/// The fresh-seed check's seeds for `seeds`: the same count, [`FRESH_OFFSET`] on.
pub fn fresh_seeds(seeds: &[u64]) -> Vec<u64> {
    seeds.iter().map(|s| s + FRESH_OFFSET).collect()
}

/// "Well short" on fresh seeds (Matt, 2026-11-29; 170, the threshold an executor's
/// default): a share of landmark cases (run-1 projects, rank 5 reached, casual's or
/// `--require`'s bar met) under [`FRESH_SHARE`] of the search seeds' share, or summed
/// days a seed more than [`FRESH_DAYS`] percent of the search seeds'. 164's score-best
/// skilled plan (8 of 8 projects on the search seeds, 4 of 8 fresh; 2,238 days a seed,
/// then 2,797) is short on both; its committed plan (8, then 7; 2,243 days, then 2,503)
/// passes.
pub fn shortfall(search: &[Run1], fresh: &[Run1], mode: &Mode, require: Option<&str>) -> Option<String> {
    let mut why = Vec::new();
    let share = |runs: &[Run1], f: &dyn Fn(&Run1) -> i64| runs.iter().map(f).sum::<i64>() as f64 / runs.len().max(1) as f64;
    let bar = |x: &Run1| {
        let casual = *mode != Mode::Casual || past_blueprints(x);
        let req = require.is_none_or(|r| x.research.iter().any(|y| y.0 == r));
        i64::from(casual && req)
    };
    type Count<'a> = &'a dyn Fn(&Run1) -> i64;
    let cases: [(&str, Count); 5] = [
        ("run-1 projects", &Run1::ruling),
        ("rank 5 reached", &|x: &Run1| i64::from(x.reached)),
        ("Telescope by run 3", &|x: &Run1| i64::from(x.capstone)),
        ("medium-start rank 5", &|x: &Run1| i64::from(x.start_reached == Some(true))),
        ("bar met", &bar),
    ];
    for (name, f) in cases {
        let (a, b) = (share(search, f), share(fresh, f));
        if a > 0.0 && b < a * FRESH_SHARE {
            why.push(format!("{name} {b:.2} a seed against {a:.2}"));
        }
    }
    let days = |runs: &[Run1]| share(runs, &|x: &Run1| x.timing() as i64);
    let (a, b) = (days(search), days(fresh));
    if b * 100.0 > a * FRESH_DAYS {
        why.push(format!("days {b:.0} a seed against {a:.0}"));
    }
    (!why.is_empty()).then(|| why.join(", "))
}

/// The fresh-seed check's bars (170; tooling, not rules): the share of cases kept, and
/// the days a seed allowed, in percent of the search seeds'.
const FRESH_SHARE: f64 = 0.75;
const FRESH_DAYS: f64 = 120.0;

/// Non-improving moves a kick plays the neighborhoods of (search strategy).
const KICKS: usize = 3;

/// The search's result: the best plan, its score and runs, and the log.
pub struct Found {
    pub plan: Plan,
    pub score: Score,
    pub runs: Vec<Run1>,
    pub evals: usize,
    pub log: String,
}

/// Steepest ascent (with kicks) from each start in turn, then restarts from the best
/// plan perturbed, all sharing one evaluation budget.
pub fn search(config: &Config, o: &Opts, starts: &[(String, Plan)]) -> Result<Found, String> {
    let t0 = std::time::Instant::now();
    let mut ev = Evaluator { config, o, cache: BTreeMap::new(), evals: 0 };
    let mut log = String::new();
    // The skilled axis searches keep only starts that play the arc as Matt set it (180:
    // run 2 retiring at rank 5); another can't be climbed into one and must not be written.
    let arc = matches!(o.mode, Mode::Axis { skill: "skilled", .. });
    let starts: Vec<(String, Plan)> = starts.iter().filter(|s| !arc || o.mode.keeps(&s.1)).cloned().collect();
    if starts.is_empty() {
        return Err("search: no start plays the three-run arc (a `quest:qa_voice` phase that retires, then `run:3`)".into());
    }
    let starts = &starts[..];
    let plans: Vec<Plan> = starts.iter().map(|s| s.1.clone()).collect();
    let first = ev.eval(&plans)?;
    let mut best: Option<(Score, Plan, Vec<Run1>)> = None;
    for ((name, p), (s, runs)) in starts.iter().zip(&first) {
        let _ = writeln!(log, "start {name}: {s}");
        eprintln!("  start {name}: {s}");
        if best.as_ref().is_none_or(|b| *s > b.0) {
            best = Some((*s, p.clone(), runs.clone()));
        }
    }
    let mut order: Vec<usize> = (0..starts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(first[i].0));
    for i in order {
        let (name, start) = &starts[i];
        let cur = climb(&mut ev, o, name, (first[i].0, start.clone(), first[i].1.clone()), &mut log, t0)?;
        if best.as_ref().is_none_or(|b| cur.0 > b.0) {
            best = Some(cur);
        }
    }
    let mut best = best.ok_or("no start plan")?;
    // Restarts (164): iterated local search. While the budget lasts, the best plan is
    // perturbed by `RESTART_MOVES` moves drawn from its neighborhoods (a fixed stream,
    // so the search stays the same on any thread count) and climbed again; a better
    // local best replaces it.
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let (mut k, mut idle) = (0, 0);
    // A restart whose plans were all played already adds no evaluations: a few of
    // those in a row and the neighborhood is spent.
    while ev.evals < o.budget && idle < 5 {
        k += 1;
        let before = ev.evals;
        let mut p = best.1.clone();
        for _ in 0..RESTART_MOVES {
            let ns: Vec<Plan> = o.mode.moves(&p);
            if ns.is_empty() {
                break;
            }
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            p = ns[(x % ns.len() as u64) as usize].clone();
        }
        let (s, runs) = ev.eval(std::slice::from_ref(&p))?.remove(0);
        let got = climb(&mut ev, o, &format!("restart {k}"), (s, p, runs), &mut log, t0)?;
        if got.0 > best.0 {
            let _ = writeln!(log, "restart {k} improves: {}", got.0);
            best = got;
        }
        idle = if ev.evals == before { idle + 1 } else { 0 };
    }
    let _ = writeln!(log, "restarts: {k}");
    let (mut score, mut plan, mut runs) = best;
    // Casual (149): then the simplest plan that plays as well. A smaller coarse
    // neighbor scoring at least the best, and buying no less research (the score
    // doesn't count it; past the Blueprints is casual's bar), replaces it, the smallest
    // first, until none does (Matt: the casual plan coarse "or something simpler where
    // that helps").
    if o.mode == Mode::Casual {
        let bought = |runs: &[Run1]| runs.iter().map(|r| r.research.len()).sum::<usize>();
        // Past the budget too (the restarts spend it all): each step shrinks the plan,
        // so the pass ends.
        loop {
            let mut ns: Vec<Plan> = o.mode.moves(&plan).into_iter().filter(|q| size(q) < size(&plan)).collect();
            ns.sort_by_key(size);
            let scored = ev.eval(&ns)?;
            match ns.into_iter().zip(scored).find(|(_, (s, r))| *s >= score && bought(r) >= bought(&runs)) {
                Some((p, (s, r))) => {
                    let _ = writeln!(log, "simpler (size {}): {s} (evals {})", size(&p), ev.evals);
                    (score, plan, runs) = (s, p, r);
                }
                None => break,
            }
        }
    }
    Ok(Found { plan, score, runs, evals: ev.evals, log })
}

/// Moves a restart applies to the best plan before climbing again (search strategy).
const RESTART_MOVES: usize = 3;

/// Steepest ascent from `cur` until no move or kick improves it or the budget is spent.
fn climb(ev: &mut Evaluator<'_>, o: &Opts, name: &str, mut cur: (Score, Plan, Vec<Run1>), log: &mut String, t0: std::time::Instant) -> Result<(Score, Plan, Vec<Run1>), String> {
    loop {
        if ev.evals >= o.budget {
            break;
        }
        let ns: Vec<Plan> = o.mode.moves(&cur.1);
        let room = o.budget.saturating_sub(ev.evals).max(1);
        let ns: Vec<Plan> = ns.into_iter().take(room).collect();
        let scored = ev.eval(&ns)?;
        let mut all: Vec<(Plan, (Score, Vec<Run1>))> = ns.into_iter().zip(scored).collect();
        // A stable sort: on a tie the first in candidate order wins (any thread count).
        all.sort_by_key(|t| std::cmp::Reverse(t.1 .0));
        if let Some((p, (s, runs))) = all.first().filter(|t| t.1 .0 > cur.0).cloned() {
            let _ = writeln!(log, "{name}: {s} (evals {})", ev.evals);
            eprintln!("  {name}: {s} (plans {}, {:.0} s)", ev.evals, t0.elapsed().as_secs_f64());
            cur = (s, p, runs);
            continue;
        }
        // A kick (164): no one move improves, so the best few non-improving moves'
        // own neighborhoods are played (two steps), and the best two-step plan is
        // taken if it beats the local best.
        let mut kick: Option<(Plan, (Score, Vec<Run1>))> = None;
        for (p, _) in all.iter().take(KICKS) {
            let room = o.budget.saturating_sub(ev.evals);
            if room == 0 {
                break;
            }
            let ns2: Vec<Plan> = o.mode.moves(p).into_iter().filter(|q| *q != cur.1).take(room).collect();
            let sc2 = ev.eval(&ns2)?;
            for t in ns2.into_iter().zip(sc2) {
                if t.1 .0 > cur.0 && kick.as_ref().is_none_or(|k| t.1 .0 > k.1 .0) {
                    kick = Some(t);
                }
            }
        }
        match kick {
            Some((p, (s, runs))) => {
                let _ = writeln!(log, "{name}: kick to {s} (evals {})", ev.evals);
                eprintln!("  {name}: kick to {s} (plans {}, {:.0} s)", ev.evals, t0.elapsed().as_secs_f64());
                cur = (s, p, runs);
            }
            None => break,
        }
    }
    let _ = writeln!(log, "{name}: local best {}", cur.0);
    eprintln!("  {name}: local best {} (plans {}, {:.0} s)", cur.0, ev.evals, t0.elapsed().as_secs_f64());
    Ok(cur)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// The committed skilled plan meets the run-1 project ruling on a search seed without
    /// rollouts (the proxy), and a neighborhood holds only distinct plans.
    #[test]
    fn the_skilled_plan_finishes_both_run1_projects() {
        let config = Config::from_json(include_str!("../../../../configs/baseline.json")).unwrap();
        let plan = PlanFile::named("skilled").unwrap();
        // Seed 100, a search seed: on rules 56 seed 0 misses one project with this plan
        // and with rules 54's alike (164, experiments/results/164_plan_search_widening/).
        let r = run1(&config, 100, &Knobs::default(), &plan, 4000).unwrap();
        for p in RULING {
            assert!(r.projects.contains_key(p), "{p} not done in run 1: {r:?}");
        }
        let ns = neighbors(&plan);
        assert!(ns.len() > 50 && !ns.contains(&plan));
        for (i, a) in ns.iter().enumerate() {
            assert!(!ns[..i].contains(a));
        }
    }

    /// `--write`'s fresh-seed check (170) refuses 164's score-best skilled plan (8 of 8
    /// projects on the search seeds, 4 of 8 fresh) and passes its committed one (8, then 7),
    /// and reads casual's bar on fresh seeds.
    #[test]
    fn the_fresh_check_refuses_a_plan_well_short() {
        let run = |projects: usize, days: u64, research: &[&str]| Run1 {
            days,
            projects: RULING.iter().take(projects).map(|p| (p.to_string(), days)).collect(),
            quests: QUESTS.iter().map(|q| (q.to_string(), days)).collect(),
            research: research.iter().map(|r| (r.to_string(), 1)).collect(),
            ..Run1::default()
        };
        let search: Vec<Run1> = (0..4).map(|_| run(2, 750, &[])).collect();
        let half: Vec<Run1> = [2, 0, 2, 0].iter().map(|&n| run(n, 750, &[])).collect();
        let most: Vec<Run1> = [2, 2, 2, 1].iter().map(|&n| run(n, 800, &[])).collect();
        assert!(shortfall(&search, &half, &Mode::Run1, None).is_some_and(|w| w.contains("run-1 projects")));
        assert_eq!(shortfall(&search, &most, &Mode::Run1, None), None);
        // Days a seed 25% past the search seeds' are well short (`most`'s 12% isn't).
        let slow: Vec<Run1> = (0..4).map(|_| run(2, 940, &[])).collect();
        assert!(shortfall(&search, &slow, &Mode::Run1, None).is_some_and(|w| w.contains("days")));
        // Casual: the search met its bar on every seed, fresh on one of four.
        let past = |r: &[&str]| -> Vec<Run1> { (0..4).map(|_| run(0, 1200, r)).collect() };
        let mut fresh = past(&["basic_blueprints"]);
        fresh[0] = run(0, 1200, &["regolith_processing"]);
        assert!(shortfall(&past(&["regolith_processing"]), &fresh, &Mode::Casual, None).is_some_and(|w| w.contains("bar met")));
        assert_eq!(shortfall(&past(&["regolith_processing"]), &past(&["regolith_processing"]), &Mode::Casual, None), None);
        // Medium axis (171): the medium-start case counts too, and ranks after a new game's.
        let axis = |start: bool| Run1 { reached: true, axis_days: Some(2500), start_reached: Some(start), start_days: Some(1100), ..Run1::default() };
        let mode = Mode::Axis { axis: "humanist", skill: "medium" };
        let met: Vec<Run1> = (0..4).map(|_| axis(true)).collect();
        let one: Vec<Run1> = [true, false, false, false].map(axis).to_vec();
        assert!(shortfall(&met, &one, &mode, None).is_some_and(|w| w.contains("medium-start")));
        assert!(score(&met) > score(&one) && score(&one).start_reached == Some(1));
        let fresh_miss = Run1 { reached: false, ..axis(true) };
        assert!(score(&[axis(false)]) > score(&[fresh_miss]), "a new game's rank 5 ranks first");
    }

    /// A start without a research phase gets one, and the casual search keeps only plans
    /// with one.
    #[test]
    fn casual_keeps_a_research_phase() {
        let p = Plan { phases: vec![Phase { from: "start".into(), ..Phase::default() }], ..Plan::default() };
        assert!(!Mode::Casual.keeps(&p) && Mode::Coarse.keeps(&p));
        let q = with_research_phase(&p);
        assert!(Mode::Casual.keeps(&q) && coarse(&q), "{q:?}");
    }

    /// The committed casual plan is coarse, keeps its research phase after the Blueprints
    /// (Matt's 164 ruling) and, at casual's looks alone (no other knob), researches past
    /// the Blueprints in run 1 (149's bar, restored by 170's looser looks) and reaches 1.3
    /// Full Load and 1.4 Supply Line (154's bar: real run-1 progress at sparse looks) on
    /// seed 0, a seed outside the search's.
    #[test]
    fn the_casual_plan_gets_past_the_blueprints() {
        let config = Config::from_json(include_str!("../../../../configs/baseline.json")).unwrap();
        let plan = PlanFile::named("casual").unwrap();
        assert!(coarse(&plan) && has_research_phase(&plan), "{plan:?}");
        let r = run1(&config, 0, &parse_knobs(CASUAL_KNOBS).unwrap(), &plan, 4000).unwrap();
        assert!(past_blueprints(&r), "run 1 researched only the Blueprints: {:?}", r.research);
        assert!(r.quests.contains_key("qfull_load") && r.quests.contains_key("qtrade"), "{r:?}");
    }
}
