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
}

impl Run1 {
    fn ruling(&self) -> i64 {
        RULING.iter().filter(|p| self.projects.contains_key(**p)).count() as i64
    }

    fn timing(&self) -> u64 {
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
    /// Negated summed days (sooner is bigger).
    pub timing: i64,
    pub credits: i64,
}

impl std::fmt::Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ruling {}, days {}, credits {}", self.ruling, -self.timing, self.credits)
    }
}

pub fn score(runs: &[Run1]) -> Score {
    Score {
        ruling: runs.iter().map(Run1::ruling).sum(),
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
                    let r = run1(self.config, seed, &self.o.knobs, &plans[i], self.o.max_ticks);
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
    "quest:qfull_load",
    "quest:qtrade",
    "project:blueprint_archive",
    "project:lunar_cartography",
];

/// Every plan one field away from `p`.
pub fn neighbors(p: &Plan) -> Vec<Plan> {
    let mut out: Vec<Plan> = Vec::new();
    let mut push = |q: Plan| {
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
            let ns = neighbors(&cur.1);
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
    let (score, plan, runs) = best.ok_or("no start plan")?;
    Ok(Found { plan, score, runs, evals: ev.evals, log })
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
/// [--max-ticks N] [--start a,b] [--write] [--eval NAME]`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    // Defaults: dev seeds 100-103 (the final read takes fresh ones), and a budget whose
    // run is ~12 minutes on 4 threads (147: 3,920 plans in 715 s), inside the ~30
    // minutes Matt asked of the default.
    let (mut tier, mut n, mut first, mut budget, mut threads, mut max_ticks) = ("skilled".to_string(), 4u64, 100u64, 4000usize, THREADS, 4000u64);
    let mut starts: Option<Vec<String>> = None;
    let (mut write, mut eval, mut agent) = (false, None::<String>, None::<String>);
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
            "--write" => write = true,
            _ => return usage(format!("search: unexpected argument {a:?}")),
        }
    }
    let config = crate::load_config(BASELINE)?;
    let file = PlanFile::parse(PLANS).map_err(Fail::Usage)?;
    let o = Opts { seeds: (first..first + n).collect(), budget, threads, max_ticks, knobs: Knobs::default() };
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
    let names = starts.unwrap_or_else(|| vec![tier.clone(), "hand".into(), "matt146".into()]);
    let starts: Vec<(String, Plan)> = names.iter().map(|n| named(n).map(|p| (n.clone(), p))).collect::<Result<_, _>>()?;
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
        if let serde_json::Value::Object(m) = &mut f.search {
            m.insert(tier.clone(), serde_json::json!({ "seeds": o.seeds, "budget": budget, "evals": found.evals, "max_ticks": max_ticks, "starts": names, "score": found.score.to_string() }));
        } else {
            f.search = serde_json::json!({ tier.clone(): { "seeds": o.seeds, "budget": budget, "evals": found.evals, "max_ticks": max_ticks, "starts": names, "score": found.score.to_string() } });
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
}
