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
//! `hh-sim axes`'s case (skilled: a new game, two runs; medium: the medium start, one
//! run) and scores, after the run-1 projects (skilled only), rank 5 reached (skilled: in
//! run 2, with run 1 under 80% of its score, the parity bars), then the career days to
//! it (no credits term). `--agent` reads run 1 whatever the tier.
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
use crate::agents::plan::{Phase, Plan, PlanFile, PLANS, PLANS_PATH};
use crate::agents::{Knobs, Player};
use crate::career::{self, Watch};
use crate::{usage, Fail, BASELINE, THREADS};

/// The run-1 projects of the ruling (rulings/sim.md, *Projects in skilled run 1*).
pub const RULING: [&str; 2] = ["blueprint_archive", "lunar_cartography"];
/// Quests 1.3 Full Load and 1.4 Supply Line.
const QUESTS: [&str; 2] = ["qfull_load", "qtrade"];
/// Days a missed landmark adds past the run's end (search strategy, not a rule).
const MISS: u64 = 500;
/// Days an axis case scores when it breaks a skilled parity bar (rank 5 in run 1, or run 1
/// at 80% of its score): more than any two runs played (search strategy).
const EARLY: u64 = 100_000;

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
    /// Axis searches: rank 5 reached, and the career days to it (else all days
    /// played plus `MISS`), in place of run 1's timing.
    pub reached: bool,
    pub axis_days: Option<u64>,
}

impl Run1 {
    fn ruling(&self) -> i64 {
        RULING.iter().filter(|p| self.projects.contains_key(**p)).count() as i64
    }

    fn timing(&self) -> u64 {
        if let Some(d) = self.axis_days {
            return d;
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
    /// Negated summed days (sooner is bigger).
    pub timing: i64,
    pub credits: i64,
}

impl std::fmt::Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ruling {}, rank5 {}, days {}, credits {}", self.ruling, self.reached, -self.timing, self.credits)
    }
}

pub fn score(runs: &[Run1]) -> Score {
    Score {
        ruling: runs.iter().map(Run1::ruling).sum(),
        reached: runs.iter().map(|r| i64::from(r.reached)).sum(),
        timing: -(runs.iter().map(Run1::timing).sum::<u64>() as i64),
        credits: runs.iter().map(|r| r.credits).sum(),
    }
}

struct Watch1 {
    run1: Run1,
    done: bool,
}

impl Watch for Watch1 {
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        let earned = s.state.run.stats.credits_earned;
        let day = s.state.run.day;
        s.advance(1);
        if s.state.career.run_number != 1 {
            self.end(s, earned, day);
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
    let mut s = Session::new(config, seed, None)?;
    let mut agent = Author::new(knobs).with_plan(plan.clone());
    let mut w = Watch1 { run1: Run1 { seed, ..Run1::default() }, done: false };
    career::drive(&mut s, &mut agent, max_ticks, &mut w)?;
    if !w.done {
        // Run 1 still under way at the cap: read it as it stands.
        let (earned, day) = (s.state.run.stats.credits_earned, s.state.run.day);
        w.read(&s, earned, day);
    }
    Ok(w.run1)
}

/// Plays run 1 of `seed` with any player spec (`--agent`: the oracle on a plan, the
/// proxy), read as the search reads a plan.
pub fn run1_spec(config: &Config, seed: u64, spec: &str, max_ticks: u64) -> Result<Run1, String> {
    let ms = crate::milestones::Milestones::from_json(&crate::read_text(crate::MILESTONES)?)?;
    let mut s = Session::new(config, seed, None)?;
    let mut agent = crate::agents::build(spec, seed, &ms)?;
    let mut w = Watch1 { run1: Run1 { seed, ..Run1::default() }, done: false };
    career::drive(&mut s, agent.as_mut(), max_ticks, &mut w)?;
    if !w.done {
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
}

/// What a tier's search plays and keeps (148).
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// Run 1 from a new game, every field (the skilled tier).
    Run1,
    /// Run 1, coarse plans only (the medium tier).
    Coarse,
    /// Run 1, coarse plans only, played at the casual player's looks (149:
    /// [`CASUAL_MIN_GAP`]).
    Casual,
    /// `hh-sim axes`'s case on an axis at a skill; coarse at medium.
    Axis { axis: &'static str, skill: &'static str },
}

impl Mode {
    fn coarse(&self) -> bool {
        matches!(self, Mode::Coarse | Mode::Casual | Mode::Axis { skill: "medium", .. })
    }
}

/// The casual player's knobs (player strategy, docs/rulings/sim.md), as in the ladder's
/// `casual=author:<these>,plan=casual` (experiments/ladder.json, experiments/balance.json):
/// its looks at least 120 ticks apart (Matt, 2026-11-28; 149: casual's plan is searched
/// at casual's own looks), no energy reserve held (`reserve=0`: at sparse looks the
/// builder's reserve kept the Smelter waiting on a Solar Panel short of titanium, and
/// run 1 earned nothing) and longer standing cycles (`loads=40`). 149's sweep:
/// experiments/results/149_casual_plan_search/.
pub const CASUAL_KNOBS: &str = "min_gap=120,reserve=0,loads=40";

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

/// Plays an axis case under `plan` on the plan-runner, read as a [`Run1`].
fn axis_case(config: &Config, seed: u64, knobs: &Knobs, plan: &Plan, axis: &'static str, skill: &'static str, max_ticks: u64) -> Result<Run1, String> {
    let mut agent = Author::new(knobs).with_plan(plan.clone());
    let runs = if skill == "skilled" { 2 } else { 1 };
    let c = crate::axes::play_agent(config, axis, skill, seed, runs, max_ticks, &mut agent)?;
    let mut r = Run1 { seed, ..Run1::default() };
    if let Some(first) = c.runs.first() {
        r.days = first.days;
        r.forced = first.forced;
        r.credits = 0;
        if skill == "skilled" {
            r.projects = first.done.iter().cloned().collect();
        }
    }
    let before: u64 = c.runs.iter().map(|x| x.days).sum();
    // Skilled, rank 5 in run 1 or a run 1 at 80% of its score breaks a parity bar
    // (rulings/sim.md): scored as not reached, so the search never trades toward it.
    let bar = hh_core::modules::ideology::score_for_rank(&hh_core::Rules::new(config)?, 5);
    let early = skill == "skilled"
        && (c.reached.as_ref().is_some_and(|x| x.0 == 1) || c.runs.first().is_some_and(|x| x.best.mul_int(100) >= bar.mul_int(80)));
    r.reached = c.reached.is_some() && !early;
    r.axis_days = Some(match c.reached.as_ref().filter(|_| !early) {
        Some((_, day, _)) => c.runs[..c.runs.len().saturating_sub(1)].iter().map(|x| x.days).sum::<u64>() + day,
        // A broken bar ends the race early (fewer days played): it scores past any
        // honest miss, never under one.
        None if early => EARLY,
        None => before + MISS,
    });
    Ok(r)
}

/// Phases a coarse (medium) plan may have.
pub const COARSE_PHASES: usize = 3;

/// Whether `p` is coarse: few phases, and only labs, research (at most three),
/// bank, fund and hold set (148: the medium player's plan).
pub fn coarse(p: &Plan) -> bool {
    p.phases.len() <= COARSE_PHASES
        && p.phases.iter().all(|ph| {
            ph.build.is_empty()
                && ph.research.len() <= 3
                && ph.science.is_none()
                && ph.reserve.is_none()
                && ph.diversify.is_none()
                && ph.market.is_none()
                && ph.main_last.is_none()
                && ph.pause.is_none()
                && ph.sustain.is_none()
                && ph.stale_days.is_none()
        })
}

/// `p` cut down to a coarse plan: its first phases, the coarse fields.
pub fn coarsen(p: &Plan) -> Plan {
    let mut q = p.clone();
    q.phases.truncate(COARSE_PHASES);
    for ph in &mut q.phases {
        *ph = Phase {
            from: ph.from.clone(),
            labs: ph.labs,
            research: ph.research.iter().take(3).cloned().collect(),
            bank: ph.bank.clone(),
            fund: ph.fund.clone(),
            hold: ph.hold,
            ..Phase::default()
        };
    }
    q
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
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out: std::sync::Mutex<Vec<Option<Result<Run1, String>>>> = std::sync::Mutex::new(vec![None; todo.len()]);
        std::thread::scope(|sc| {
            for _ in 0..self.o.threads.max(1).min(todo.len().max(1)) {
                sc.spawn(|| loop {
                    let j = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some(&(i, seed)) = todo.get(j) else { break };
                    let r = match &self.o.mode {
                        Mode::Axis { axis, skill } => axis_case(self.config, seed, &self.o.knobs, &plans[i], axis, skill, self.o.max_ticks),
                        _ => run1(self.config, seed, &self.o.knobs, &plans[i], self.o.max_ticks),
                    };
                    out.lock().unwrap()[j] = Some(r);
                });
            }
        });
        let out = out.into_inner().unwrap();
        let mut by: BTreeMap<usize, Vec<Run1>> = BTreeMap::new();
        for ((i, _), r) in todo.iter().zip(out) {
            by.entry(*i).or_default().push(r.ok_or("a run was lost")??);
        }
        for (i, runs) in by {
            self.evals += 1;
            self.cache.insert(keys[i].clone(), (score(&runs), runs));
        }
        Ok(keys.iter().map(|k| self.cache[k].clone()).collect())
    }
}

/// Research a plan may list (the visible run-1 research worth buying; search strategy).
const RESEARCH: &[&str] = &[
    "basic_blueprints",
    "advanced_blueprints",
    "regolith_processing",
    "propellant_synthesis",
    "liquid_cooling",
    "geopolitical_intelligence",
    "market_awareness",
    "trade_promotion",
    "shipping_efficiency",
    "programming",
];
/// Buildings a plan's build order may name (search strategy).
const BUILD: &[&str] = &[
    "fabricator",
    "data_center",
    "ice_extractor",
    "electrolysis",
    "launch_pad",
    "solar_panel",
    "excavator",
    "smelter",
    "refinery",
    "storage_depot",
];
/// Landmarks a phase may start at.
const LANDMARKS: &[&str] = &[
    "start",
    "research:basic_blueprints",
    "research:advanced_blueprints",
    "quest:qfirst_shipment",
    "building:refinery:1",
    "building:storage_depot:1",
    "building:launch_pad:1",
    "building:research_lab:1",
    "quest:qfull_load",
    "quest:qtrade",
    "project:blueprint_archive",
    "project:lunar_cartography",
];

/// Every plan one field away from `p`.
pub fn neighbors(p: &Plan) -> Vec<Plan> {
    let mut out: Vec<Plan> = Vec::new();
    // Shadowed phases dropped (`Plan::normalized`): a landmark moved onto a later
    // phase's plays as that phase's removal.
    let mut push = |q: Plan| {
        let q = q.normalized();
        if q != *p && !out.contains(&q) {
            out.push(q);
        }
    };
    let funds: [&[&str]; 4] = [&RULING, &["lunar_cartography", "blueprint_archive"], &["blueprint_archive", "lunar_cartography", "foundation_grant"], &[]];
    for i in 0..p.phases.len() {
        let with = |f: &dyn Fn(&mut Phase)| {
            let mut q = p.clone();
            f(&mut q.phases[i]);
            q
        };
        let ph = &p.phases[i];
        for d in [-1i64, 1] {
            let n = ph.labs as i64 + d;
            if (0..=5).contains(&n) {
                push(with(&|x| x.labs = n as u32));
            }
        }
        for r in RESEARCH {
            if !ph.research.iter().any(|x| x == r) {
                push(with(&|x| x.research.insert(0, r.to_string())));
                push(with(&|x| x.research.push(r.to_string())));
            }
        }
        for k in 0..ph.research.len() {
            push(with(&|x| {
                x.research.remove(k);
            }));
            if k + 1 < ph.research.len() {
                push(with(&|x| x.research.swap(k, k + 1)));
            }
        }
        for b in BUILD {
            match ph.build.iter().position(|(id, _)| id == b) {
                Some(k) => {
                    push(with(&|x| x.build[k].1 += 1));
                    push(with(&|x| {
                        if x.build[k].1 > 1 {
                            x.build[k].1 -= 1;
                        } else {
                            x.build.remove(k);
                        }
                    }));
                    if k > 0 {
                        push(with(&|x| x.build.swap(k - 1, k)));
                    }
                }
                None => {
                    push(with(&|x| x.build.push((b.to_string(), 1))));
                    push(with(&|x| x.build.insert(0, (b.to_string(), 1))));
                }
            }
        }
        for r in [None, Some(100), Some(300)] {
            push(with(&|x| x.reserve = r));
        }
        // Whole lists cleared: a plateau's way out (one entry at a time each costs
        // timing before the last one pays).
        push(with(&|x| x.build.clear()));
        push(with(&|x| x.research.clear()));
        push(with(&|x| x.bank = if x.bank.is_empty() { RULING.iter().map(|s| s.to_string()).collect() } else { Vec::new() }));
        for f in funds {
            push(with(&|x| x.fund = f.iter().map(|s| s.to_string()).collect()));
        }
        push(with(&|x| x.hold = !x.hold));
        for sd in [None, Some(150), Some(500)] {
            push(with(&|x| x.stale_days = sd));
        }
        let cycle = |b: Option<bool>| match b {
            None => Some(true),
            Some(true) => Some(false),
            Some(false) => None,
        };
        push(with(&|x| x.diversify = cycle(x.diversify)));
        push(with(&|x| x.market = cycle(x.market)));
        push(with(&|x| x.main_last = cycle(x.main_last)));
        push(with(&|x| x.sustain = cycle(x.sustain)));
        push(with(&|x| x.pause = cycle(x.pause)));
        // `science` false plays as unset: a toggle, not a cycle.
        push(with(&|x| x.science = if x.science.is_some() { None } else { Some(true) }));
        if i > 0 {
            for l in LANDMARKS {
                push(with(&|x| x.from = l.to_string()));
            }
            push({
                let mut q = p.clone();
                q.phases.remove(i);
                q
            });
        }
    }
    // A new phase after the last, copying it, at a later landmark.
    if let Some(last) = p.phases.last() {
        for l in LANDMARKS.iter().filter(|l| p.phases.iter().all(|x| x.from != **l)) {
            let mut q = p.clone();
            q.phases.push(Phase { from: l.to_string(), ..last.clone() });
            push(q);
        }
    }
    out
}

/// The search's result: the best plan, its score and runs, and the log.
pub struct Found {
    pub plan: Plan,
    pub score: Score,
    pub runs: Vec<Run1>,
    pub evals: usize,
    pub log: String,
}

/// Steepest ascent from each start in turn, sharing one evaluation budget.
pub fn search(config: &Config, o: &Opts, starts: &[(String, Plan)]) -> Result<Found, String> {
    let mut ev = Evaluator { config, o, cache: BTreeMap::new(), evals: 0 };
    let mut log = String::new();
    let plans: Vec<Plan> = starts.iter().map(|s| s.1.clone()).collect();
    let first = ev.eval(&plans)?;
    let mut best: Option<(Score, Plan, Vec<Run1>)> = None;
    for ((name, p), (s, runs)) in starts.iter().zip(&first) {
        let _ = writeln!(log, "start {name}: {s}");
        if best.as_ref().is_none_or(|b| *s > b.0) {
            best = Some((*s, p.clone(), runs.clone()));
        }
    }
    let mut order: Vec<usize> = (0..starts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(first[i].0));
    for i in order {
        let (name, start) = &starts[i];
        let mut cur = (first[i].0, start.clone(), first[i].1.clone());
        loop {
            if ev.evals >= o.budget {
                break;
            }
            let ns: Vec<Plan> = neighbors(&cur.1).into_iter().filter(|q| !o.mode.coarse() || coarse(q)).collect();
            let room = o.budget.saturating_sub(ev.evals).max(1);
            let ns: Vec<Plan> = ns.into_iter().take(room.max(1)).collect();
            let scored = ev.eval(&ns)?;
            let top = ns.into_iter().zip(scored).max_by(|a, b| a.1 .0.cmp(&b.1 .0));
            match top {
                Some((p, (s, runs))) if s > cur.0 => {
                    let _ = writeln!(log, "{name}: {s} (evals {})", ev.evals);
                    cur = (s, p, runs);
                }
                _ => break,
            }
        }
        let _ = writeln!(log, "{name}: local best {}", cur.0);
        if best.as_ref().is_none_or(|b| cur.0 > b.0) {
            best = Some(cur);
        }
    }
    let (mut score, mut plan, mut runs) = best.ok_or("no start plan")?;
    // Casual (149): then the simplest plan that plays as well. A smaller coarse
    // neighbor scoring at least the best, and buying no less research (the score
    // doesn't count it; past the Blueprints is casual's bar), replaces it, the smallest
    // first, until none does (Matt: the casual plan coarse "or something simpler where
    // that helps").
    if o.mode == Mode::Casual {
        let bought = |runs: &[Run1]| runs.iter().map(|r| r.research.len()).sum::<usize>();
        while ev.evals < o.budget {
            let mut ns: Vec<Plan> = neighbors(&plan).into_iter().filter(|q| coarse(q) && size(q) < size(&plan)).collect();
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

/// A plan's size, for the casual search's simplest plan: its phases and every
/// entry they set (labs counted per lab).
pub fn size(p: &Plan) -> usize {
    p.phases.iter().map(|ph| 1 + ph.labs as usize + ph.research.len() + ph.bank.len() + ph.fund.len() + usize::from(ph.hold) + ph.build.len()).sum()
}

fn runs_table(runs: &[Run1]) -> String {
    let mut t = String::from("| Seed | Run-1 days | 1.3 | 1.4 | Blueprint Archive | Lunar Cartography | Research | Credits |\n|---|---|---|---|---|---|---|---|\n");
    let d = |m: Option<&u64>| m.map_or("-".to_string(), |d| d.to_string());
    for r in runs {
        let _ = writeln!(
            t,
            "| {} | {}{} | {} | {} | {} | {} | {} | {} |",
            r.seed,
            r.days,
            if r.forced { " (forced)" } else { "" },
            d(r.quests.get("qfull_load")),
            d(r.quests.get("qtrade")),
            d(r.projects.get("blueprint_archive")),
            d(r.projects.get("lunar_cartography")),
            r.research.len(),
            r.credits
        );
    }
    t
}

/// `hh-sim search [--tier T] [--seeds N] [--first-seed S] [--budget N] [--threads T]
/// [--max-ticks N] [--start a,b] [--write] [--eval NAME] [--agent SPEC] [--knobs k=v,...]`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    // Defaults: dev seeds 100-103 (the final read takes fresh ones), and a budget whose
    // run is ~12 minutes on 4 threads (147: 3,920 plans in 715 s), inside the ~30
    // minutes Matt asked of the default.
    let (mut tier, mut n, mut first, mut budget, mut threads, mut max_ticks) = ("skilled".to_string(), 4u64, 100u64, 4000usize, THREADS, 4000u64);
    let mut starts: Option<Vec<String>> = None;
    let (mut write, mut eval, mut agent, mut knob_text) = (false, None::<String>, None::<String>, None::<String>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: {s} is not a number")));
        match a.as_str() {
            "--tier" => tier = val()?,
            "--seeds" => n = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--budget" => budget = num(val()?)? as usize,
            "--threads" => threads = num(val()?)? as usize,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--start" => starts = Some(crate::list(&val()?)),
            "--eval" => eval = Some(val()?),
            "--agent" => agent = Some(val()?),
            "--knobs" => knob_text = Some(val()?),
            "--write" => write = true,
            _ => return usage(format!("search: unexpected argument {a:?}")),
        }
    }
    let config = crate::load_config(BASELINE)?;
    let file = PlanFile::parse(PLANS).map_err(Fail::Usage)?;
    // The tier's mode (148): `skilled`, `medium`, or `axis_<axis>_<skill>`.
    let mode = match tier.as_str() {
        "skilled" => Mode::Run1,
        "medium" => Mode::Coarse,
        "casual" => Mode::Casual,
        t => {
            let axis = hh_core::content::AXES.iter().copied().find(|a| t.starts_with(&format!("axis_{a}_")));
            let skill = ["skilled", "medium"].into_iter().find(|k| t.ends_with(&format!("_{k}")));
            match (axis, skill) {
                (Some(axis), Some(skill)) if t == crate::axes::plan_name(axis, skill) => Mode::Axis { axis, skill },
                _ => return usage(format!("search: unknown tier {t:?} (skilled, medium, casual, axis_<axis>_<skilled|medium>)")),
            }
        }
    };
    // Two runs need room (the skilled axis case), unless set.
    if matches!(mode, Mode::Axis { skill: "skilled", .. }) && !args.iter().any(|a| a == "--max-ticks") {
        max_ticks *= 2;
    }
    // Casual plans are searched at casual's own looks and knobs (149), the others at the
    // author's defaults; `--eval NAME` at the knobs NAME's search recorded; `--knobs`
    // overrides any of them.
    let recorded = eval.as_ref().and_then(|n| file.search.get(n)).and_then(|s| s.get("knobs")).and_then(|k| k.as_str()).map(String::from);
    let knob_text = knob_text.or(recorded).unwrap_or_else(|| if mode == Mode::Casual { CASUAL_KNOBS.to_string() } else { String::new() });
    let knobs = parse_knobs(&knob_text).map_err(Fail::Usage)?;
    let o = Opts { seeds: (first..first + n).collect(), budget, threads, max_ticks, knobs, mode: mode.clone() };
    let named = |name: &str| file.tiers.get(name).or_else(|| file.seeds.get(name)).cloned().ok_or_else(|| Fail::Usage(format!("no plan {name:?} in {PLANS_PATH}")));
    if let Some(spec) = agent {
        // One player spec's run 1 on each seed, on the threads.
        let seeds = o.seeds.clone();
        let runs: Vec<Result<Run1, String>> = std::thread::scope(|sc| {
            let hs: Vec<_> = seeds.iter().map(|&sd| { let (c, sp) = (&config, &spec); sc.spawn(move || run1_spec(c, sd, sp, max_ticks)) }).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("a run panicked".into()))).collect()
        });
        let runs: Vec<Run1> = runs.into_iter().collect::<Result<_, _>>().map_err(Fail::Usage)?;
        return Ok(format!("{spec}: {}

{}", score(&runs), runs_table(&runs)));
    }
    if let Some(name) = eval {
        let plan = named(&name)?;
        let mut ev = Evaluator { config: &config, o: &o, cache: BTreeMap::new(), evals: 0 };
        let (s, runs) = ev.eval(&[plan]).map_err(Fail::Usage)?.remove(0);
        return Ok(format!("plan {name}: {s}\n\n{}", runs_table(&runs)));
    }
    let names = starts.unwrap_or_else(|| match &mode {
        Mode::Run1 => vec![tier.clone(), "hand".into(), "matt146".into(), "opening".into()],
        Mode::Coarse => vec![tier.clone(), "skilled".into(), "hand".into(), "matt146".into()],
        Mode::Casual => vec![tier.clone(), "medium".into(), "hand".into(), "skilled".into()],
        Mode::Axis { skill, .. } => {
            let mut v = vec![tier.clone(), if *skill == "skilled" { "skilled" } else { "medium" }.into(), "hand".into()];
            v.dedup();
            v
        }
    });
    // A start missing from the file (a first search for its tier) is skipped.
    let mut starts: Vec<(String, Plan)> = names.iter().filter(|n| **n != tier || file.tiers.contains_key(n.as_str())).map(|n| named(n).map(|p| (n.clone(), p))).collect::<Result<_, _>>()?;
    // The starts played, as `--write` records them.
    let names: Vec<String> = starts.iter().map(|s| s.0.clone()).collect();
    for (_, p) in &mut starts {
        if o.mode.coarse() {
            *p = coarsen(p);
        }
        if let Mode::Axis { axis, .. } = &mode {
            p.axis = Some(axis.to_string());
        }
    }
    let t0 = std::time::Instant::now();
    let found = search(&config, &o, &starts).map_err(Fail::Usage)?;
    let mut t = format!(
        "search {tier}: seeds {first}..{}, budget {budget}, {} plans played in {:.0} s\n{}\nbest: {}\n\n{}",
        first + n - 1,
        found.evals,
        t0.elapsed().as_secs_f64(),
        found.log,
        found.score,
        runs_table(&found.runs)
    );
    let json = serde_json::to_string_pretty(&found.plan).unwrap_or_default();
    let _ = writeln!(t, "\n{json}");
    if write {
        let mut f = file.clone();
        f.rules_revision = hh_core::RULES_REVISION;
        let mut plan = found.plan.clone();
        plan.note = format!("hh-sim search --tier {tier}: {}", found.score);
        f.tiers.insert(tier.clone(), plan);
        let mut entry = serde_json::json!({ "seeds": o.seeds, "budget": budget, "evals": found.evals, "max_ticks": max_ticks, "starts": names, "score": found.score.to_string() });
        if !knob_text.is_empty() {
            entry["knobs"] = serde_json::json!(knob_text);
        }
        if let serde_json::Value::Object(m) = &mut f.search {
            m.insert(tier.clone(), entry);
        } else {
            f.search = serde_json::json!({ tier.clone(): entry });
        }
        let text = serde_json::to_string_pretty(&f).map_err(|e| Fail::Usage(e.to_string()))? + "\n";
        std::fs::write(PLANS_PATH, text).map_err(|e| Fail::Usage(format!("{PLANS_PATH}: {e}")))?;
        let _ = writeln!(t, "written to {PLANS_PATH} (tier {tier}); rebuild to play it");
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed skilled plan meets the run-1 project ruling on seed 0 without
    /// rollouts (the proxy), and a neighborhood holds only distinct plans.
    #[test]
    fn the_skilled_plan_finishes_both_run1_projects() {
        let config = Config::from_json(include_str!("../../../configs/baseline.json")).unwrap();
        let plan = PlanFile::named("skilled").unwrap();
        let r = run1(&config, 0, &Knobs::default(), &plan, 4000).unwrap();
        for p in RULING {
            assert!(r.projects.contains_key(p), "{p} not done in run 1: {r:?}");
        }
        let ns = neighbors(&plan);
        assert!(ns.len() > 50 && !ns.contains(&plan));
        for (i, a) in ns.iter().enumerate() {
            assert!(!ns[..i].contains(a));
        }
    }

    /// The committed casual plan is coarse and, at casual's knobs, takes run 1 past the
    /// Blueprints on seed 0 (149's bar: real run-1 progress at sparse looks).
    #[test]
    fn the_casual_plan_gets_past_the_blueprints() {
        let config = Config::from_json(include_str!("../../../configs/baseline.json")).unwrap();
        let plan = PlanFile::named("casual").unwrap();
        assert!(coarse(&plan), "{plan:?}");
        let r = run1(&config, 0, &parse_knobs(CASUAL_KNOBS).unwrap(), &plan, 4000).unwrap();
        let past = r.research.iter().filter(|(id, _)| !id.ends_with("_blueprints")).count();
        assert!(past > 0 && r.quests.contains_key("qfull_load"), "{r:?}");
    }
}
