//! `hh-sim strategy` (197; docs/strategies.md): the offline search for the expert's
//! strategies (221: the expert, run only when Matt asks), and the reads of what it found.
//!
//! A **start** is where a search or a read begins: `new` (a fresh game, run by run: each
//! run searched from the states the runs before it leave) or a checkpoint id
//! (`web/public/checkpoints/<id>.json`, its saved RNG streams reseeded per seed so one
//! saved game gives many futures). The search plays the expert
//! (`agents::expert_with`) to the end of the run on every search seed under each
//! candidate strategy and keeps the best by Matt's objective (197, 199, 200;
//! docs/strategies.md, *The objective*): the run alone first ([`Outcome::key`]), then
//! its career score ([`career`]).
//!
//! Sim tooling: nothing here is a rule, and the player it searches for runs no rollouts.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::content::{content, CommandEffect, Condition, Scope};
use hh_core::rng::Stream;
use hh_core::{Fx, GameState, Session, RULES_REVISION};

use crate::agents::strategy::{self, Found, Strategy, Tried};
use crate::agents::{self, Agent, Player};
use crate::{load_config, read, usage, Fail, BASELINE, THREADS};

/// The longest a run is played (days): past any run boredom allows.
const RUN_CAP: u64 = 20_000;

/// One run's result, as the objective reads it.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
    pub run: u32,
    pub days: u64,
    pub forced: bool,
    /// Main quests done and kept projects completed, in the career.
    pub done: i64,
    /// The run day the last of them was done in this run (none this run: unset).
    pub finished: Option<u64>,
    /// Paid into the goal, thousandths: the quest's project (each cost's paid share,
    /// summed) or rank (score over the rank's), plus every other kept project's.
    pub progress: i64,
    /// The quest's project: its least-paid cost's share, thousandths (a rank: the
    /// run's best score over the rank's).
    pub least: i64,
    /// Side quests done in the career.
    pub kept: i64,
    /// Credits earned from the start to the run's end.
    pub credits: i64,
    /// The quest's project (else the kept project most paid): whole units paid by cost.
    pub paid: BTreeMap<String, i64>,
    /// The research the run had bought and the buildings it owned at its last look
    /// (what `strategy read` and `show` list: 200).
    pub research: Vec<String>,
    pub built: Vec<String>,
    /// The run's goal project (the quest's at the run's start): the run day each cost was
    /// first seen paid in full, at the player's looks (a cost full when the run began: its
    /// first look's day).
    pub filled: BTreeMap<String, u64>,
}

impl Outcome {
    /// Higher is better, compared in order (Matt's objective, 197 and 199): the goals
    /// done; the fewest days to the last of them; then, for what is still open, the
    /// goal's least-paid cost (the one a project completes on), the shares paid summed,
    /// the side quests kept, and the credits earned.
    fn key(&self) -> RunScore {
        RunScore { done: self.done, days: self.finished.map_or(0, |d| 1_000_000 - d as i64), least: self.least, progress: self.progress, kept: self.kept, credits: self.credits }
    }

    pub fn paid_sum(&self) -> i64 {
        self.paid.values().sum()
    }
}

/// When the process's first search started (its progress lines' clock).
static SEARCH_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// A search's log line, kept for its output and also printed at once to stderr with the
/// seconds since the process's first search started (`regenerate` runs several: one clock;
/// 203: progress as each stage and run finishes).
fn say(log: &mut String, line: String) {
    let s = SEARCH_START.get_or_init(std::time::Instant::now).elapsed().as_secs();
    eprintln!("[{s:>5} s] {line}");
    log.push_str(&line);
    log.push('\n');
}

/// A run's score ([`Outcome::key`]), summed over the search seeds; compared field by field
/// in this order (higher is better).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct RunScore {
    done: i64,
    /// 1,000,000 less the day the last goal finished (0: none did).
    days: i64,
    least: i64,
    progress: i64,
    kept: i64,
    credits: i64,
}

impl std::ops::Add for RunScore {
    type Output = RunScore;
    fn add(self, b: RunScore) -> RunScore {
        RunScore { done: self.done + b.done, days: self.days + b.days, least: self.least + b.least, progress: self.progress + b.progress, kept: self.kept + b.kept, credits: self.credits + b.credits }
    }
}

/// A career score ([`career`]), summed over the search seeds; compared field by field in
/// this order (higher is better): the shares paid summed before the least-paid cost, the
/// reverse of [`RunScore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct CareerScore {
    done: i64,
    /// 1,000,000 less the career day, from the searched run's start, the last goal finished.
    days: i64,
    progress: i64,
    least: i64,
    kept: i64,
    /// The searched run's own credits.
    credits: i64,
}

impl std::ops::Add for CareerScore {
    type Output = CareerScore;
    fn add(self, b: CareerScore) -> CareerScore {
        CareerScore { done: self.done + b.done, days: self.days + b.days, progress: self.progress + b.progress, least: self.least + b.least, kept: self.kept + b.kept, credits: self.credits + b.credits }
    }
}

/// Scores each of `cands` not yet in `cache` on each of `states` search states
/// (`score(candidate, state index)`), in parallel, summed over the states into `cache`;
/// returns the rollouts played (both stages' evaluation, 197 and 200).
fn score_new<S: Copy + Default + std::ops::Add<Output = S> + Send>(
    cands: &[Strategy],
    cache: &mut BTreeMap<Strategy, S>,
    states: usize,
    threads: usize,
    score: &(impl Fn(&Strategy, usize) -> Result<S, String> + Sync),
) -> Result<u64, String> {
    let mut fresh: Vec<&Strategy> = cands.iter().filter(|c| !cache.contains_key(*c)).collect();
    fresh.sort();
    fresh.dedup();
    let jobs: Vec<(usize, usize)> = (0..fresh.len()).flat_map(|i| (0..states).map(move |j| (i, j))).collect();
    let res = crate::pool::par_map(jobs.len(), threads, |k| score(fresh[jobs[k].0], jobs[k].1));
    for (k, r) in res.into_iter().enumerate() {
        let key = r?;
        let e = cache.entry(fresh[jobs[k].0].clone()).or_default();
        *e = *e + key;
    }
    Ok(jobs.len() as u64)
}

/// What follows a searched run in its career score (200): the runs after it up to
/// `last` on the strategies `later` (a run with none plays the nearest earlier run's,
/// the candidate's), and one run more past `last` while its goal is still open.
#[derive(Debug, Clone, Default)]
pub struct Tail {
    pub later: BTreeMap<u32, Strategy>,
    pub last: u32,
}

/// The career score of `cand` for the run under way in `state` (200): the run played on
/// it, then the runs [`Tail`] names, compared in order: the main quests and kept projects
/// done by the last run's end; the fewest days, counted from the searched run's start, to
/// the last of them; for a goal still open then, the shares of its costs paid by then,
/// summed (a cost paid in full takes no more, so the run after a run that filled one pays
/// the others), then its least-paid cost; side quests; the searched run's own credits. A run is judged by what the runs after it do
/// with what it leaves: research that only pays later, and an engine grown before paying
/// a goal the run can't finish, score by when the goal then finishes.
fn career(state: &GameState, cand: &Strategy, tail: &Tail, commit: Option<usize>) -> Result<CareerScore, String> {
    let run = state.career.run_number;
    let mut runs: BTreeMap<u32, Strategy> = tail.later.range(run + 1..).map(|(k, v)| (*k, v.clone())).collect();
    runs.insert(run, cand.clone());
    let mut g = state.clone();
    let (mut before, mut last_day, mut first_credits) = (0i64, None, None);
    loop {
        let (o, next) = play(&g, &runs, commit, None)?;
        if let Some(f) = o.finished {
            last_day = Some(before + f as i64);
        }
        before += o.days as i64;
        let credits = *first_credits.get_or_insert(o.credits);
        let stuck = next.career.run_number == g.career.run_number;
        // Open: the run did no goal (one done moves the quest on, so the least-paid read
        // then is the next goal's).
        let open = o.finished.is_none() && o.least < 1000;
        if stuck || o.run > tail.last || (o.run == tail.last && !open) {
            return Ok(CareerScore { done: o.done, days: last_day.map_or(0, |d| 1_000_000 - d), progress: o.progress, least: o.least, kept: o.kept, credits });
        }
        g = next;
    }
}

fn career_text(key: CareerScore, n: i64) -> String {
    let n = n.max(1);
    let when = if key.days > 1_000_000 * (n - 1) { format!("the last on day {} of the career from this run (mean); ", (1_000_000 * n - key.days) / n) } else { String::new() };
    format!("career: {} main quests and kept projects done (sum over {n} seeds); {when}the last run's open goal {}.{}% paid, its costs summed, {}.{}% least paid; this run {} credits earned (mean)", key.done, key.progress / n / 10, key.progress / n % 10, key.least / n / 10, key.least / n % 10, key.credits / n)
}

/// The career stage's shortlist by default: the run-alone stage's six best line
/// combinations (`--shortlist N` for another, at most the ten it keeps).
const SHORTLIST: usize = 6;

/// The career stage of a run's search (200): a shortlist of the run-scored search's best
/// (the best strategy of each of its `shortlist` best line combinations, each with and without
/// `learn`, with goal growth never, from the start or from 30%, and with pay-ins from
/// its own day or from 60%), scored by [`career`];
/// then the timing choices and `learn` from the best of them, one at a time, under the
/// career score, until a pass changes nothing (at most two passes).
fn career_stage(states: &[GameState], ranked: &[Strategy], tail: &Tail, commit: Option<usize>, threads: usize, shortlist: usize, log: &mut String) -> Result<(Strategy, u64), String> {
    let mut cache: BTreeMap<Strategy, CareerScore> = BTreeMap::new();
    let mut evals = 0u64;
    let score = |c: &Strategy, j: usize| career(&states[j], c, tail, commit);
    let mut eval = |cands: &[Strategy], cache: &mut BTreeMap<Strategy, CareerScore>| -> Result<(), String> {
        evals += score_new(cands, cache, states.len(), threads, &score)?;
        Ok(())
    };
    let n = states.len() as i64;
    let mut short = Vec::new();
    for s in ranked.iter().take(shortlist) {
        for learn in [false, true] {
            for goal_from in [s.goal_from, 100, 0, 30] {
                for pay_from in [s.pay_from, 60] {
                    short.push(Strategy { learn, goal_from, pay_from, ..s.clone() });
                }
            }
        }
    }
    eval(&short, &mut cache)?;
    let first = ranked.first().cloned().unwrap_or_default();
    let at = short.iter().max_by(|a, b| cache[*a].cmp(&cache[*b]).then_with(|| b.cmp(a))).cloned().unwrap_or(first.clone());
    let (at, more) = career_timing(states, at, &mut cache, tail, commit, threads)?;
    evals += more;
    let run = states.first().map_or(1, |g| g.career.run_number);
    say(log, format!("run {run}: the run's own best, career-scored [{}]", career_text(cache[&first], n)));
    say(log, format!("run {run}: stage 2 (the career) done: {} [{}]", at.label(), career_text(cache[&at], n)));
    Ok((at, evals))
}

/// The career stage's timing pass (200): from `at`, the timing choices and `learn` one at
/// a time, the others held, under the career score ([`career`]), until a pass changes
/// nothing (at most two passes). The line choices stay `at`'s. Returns the best and the
/// rollouts played; `cache` keeps every candidate's score.
fn career_timing(states: &[GameState], at: Strategy, cache: &mut BTreeMap<Strategy, CareerScore>, tail: &Tail, commit: Option<usize>, threads: usize) -> Result<(Strategy, u64), String> {
    let (_, mut timing) = dims();
    timing.push(vec![Box::new(|s| s.learn = false), Box::new(|s| s.learn = true)]);
    career_ascent(states, at, timing, cache, tail, commit, threads)
}

/// The warm start's pass (207): from `at` (a stored strategy), the line choices (what the
/// spare steps run, the export line, the boredom tool, hurrying, resting) and then the
/// timing choices and `learn`, one at a time under the career score, at most two passes. A
/// rules change that moves a run's best line is found from the line it had, without the
/// full search's every combination.
fn warm_pass(states: &[GameState], at: Strategy, cache: &mut BTreeMap<Strategy, CareerScore>, tail: &Tail, commit: Option<usize>, threads: usize) -> Result<(Strategy, u64), String> {
    let (lines, timing) = dims();
    // The line dimensions without the coarse pay-in days (the timing pass has every one).
    let mut all: Vec<Vec<Set>> = lines.into_iter().take(5).collect();
    all.extend(timing);
    all.push(vec![Box::new(|s| s.learn = false), Box::new(|s| s.learn = true)]);
    career_ascent(states, at, all, cache, tail, commit, threads)
}

fn career_ascent(states: &[GameState], mut at: Strategy, timing: Vec<Vec<Set>>, cache: &mut BTreeMap<Strategy, CareerScore>, tail: &Tail, commit: Option<usize>, threads: usize) -> Result<(Strategy, u64), String> {
    let score = |c: &Strategy, j: usize| career(&states[j], c, tail, commit);
    let mut evals = score_new(std::slice::from_ref(&at), cache, states.len(), threads, &score)?;
    for _pass in 0..2 {
        let before = at.clone();
        for dim in &timing {
            let cands: Vec<Strategy> = dim
                .iter()
                .map(|set| {
                    let mut s = at.clone();
                    set(&mut s);
                    s
                })
                .collect();
            evals += score_new(&cands, cache, states.len(), threads, &score)?;
            for c in cands {
                if cache[&c] > cache[&at] {
                    at = c;
                }
            }
        }
        if at == before {
            break;
        }
    }
    Ok((at, evals))
}

/// Gives a saved game a new future: every RNG stream restarted from `seed`.
pub fn reseed(g: &mut GameState, seed: u64) {
    for (purpose, st) in g.rng.iter_mut() {
        *st = Stream::new(seed, purpose);
    }
}

/// Plays the run under way in `state` to its end with the skilled player on `runs`.
/// Returns the outcome and the state the next run starts from. `trace`: the player's
/// note at each look that bought or researched something.
pub fn play(state: &GameState, runs: &BTreeMap<u32, Strategy>, commit: Option<usize>, trace: Option<&mut String>) -> Result<(Outcome, GameState), String> {
    let mut a = agents::expert_with(commit, runs.clone())?;
    play_agent(state, &mut a, trace)
}

fn play_agent(state: &GameState, a: &mut dyn Agent, mut trace: Option<&mut String>) -> Result<(Outcome, GameState), String> {
    let mut s = Session::resume(state.clone())?;
    let run = s.state.career.run_number;
    let end = s.state.tick.saturating_add(RUN_CAP);
    let mut last = (s.state.run.stats.credits_earned, s.state.run.day);
    // Credits the run had earned before this start (a mid-run checkpoint's).
    let before = s.state.run.stats.credits_earned;
    let mut seen = (0u32, 0u32);
    // The run's best ideology score on any axis a Fund command names (a retirement
    // sheds it, so it is read as the run plays).
    let axes: Vec<&str> = content().commands.iter().filter_map(|x| if let Some(CommandEffect::Fund { axis }) = &x.effect { Some(axis.as_str()) } else { None }).collect();
    let score_now = |g: &GameState| axes.iter().map(|a| hh_core::modules::ideology::score(g, a)).max().unwrap_or(Fx::ZERO);
    let mut best_score = score_now(&s.state);
    let goals = |g: &GameState| {
        let c = content();
        c.events.iter().filter(|e| e.is_chain() && g.career.completed_quests.contains(&e.id)).count() + c.projects.iter().filter(|x| x.scope != Scope::Run && hh_core::modules::projects::completed(g, &x.id)).count()
    };
    let mut done_now = goals(&s.state);
    let mut finished = None;
    // The run's goal project: the quest's at the start (a goal done in the run moves the
    // quest on).
    let goal_at_start: Option<String> = hh_core::modules::events::active_quest(&s.state).and_then(|e| if let Condition::ProjectCompleted { project } = &e.condition { Some(project.clone()) } else { None });
    let (mut research, mut built) = (Vec::new(), Vec::new());
    // The run day each of the goal project's costs was first seen paid in full, at the
    // player's looks (207: which cost fills last).
    let goal_costs = goal_at_start.as_deref().and_then(|id| content().project(id));
    let mut filled: BTreeMap<String, u64> = BTreeMap::new();
    let fill = |g: &GameState, filled: &mut BTreeMap<String, u64>| {
        if let Some(p) = goal_costs {
            let paid = hh_core::modules::projects::progress(g, p);
            for (res, cost) in &p.costs {
                if !filled.contains_key(res) && paid.and_then(|m| m.get(res)).is_some_and(|x| x >= cost) {
                    filled.insert(res.clone(), g.run.day);
                }
            }
        }
    };
    while s.state.career.run_number == run && s.state.tick < end {
        fill(&s.state, &mut filled);
        let gap = {
            let mut p = Player::new(&mut s);
            a.act(&mut p);
            a.next_look(&mut p).max(1)
        };
        if s.state.career.run_number == run {
            research = s.state.run.research.iter().cloned().collect();
            built = s.state.run.buildings.iter().filter(|x| x.1.owned > 0).map(|x| x.0.clone()).collect();
        }
        if let Some(t) = trace.as_deref_mut() {
            let now = (s.state.run.stats.buildings_built, s.state.run.stats.research_completed);
            if now != seen && s.state.career.run_number == run {
                seen = now;
                let _ = writeln!(t, "day {}: {}", s.state.run.day, a.note());
            }
        }
        for _ in 0..gap {
            if s.state.career.run_number != run || s.state.tick >= end {
                break;
            }
            s.advance(1);
            if s.state.career.run_number == run {
                last = (s.state.run.stats.credits_earned, s.state.run.day);
                best_score = best_score.max(score_now(&s.state));
            }
            // A goal done this tick (a retirement that follows it the same look counts).
            if goals(&s.state) > done_now {
                done_now = goals(&s.state);
                finished = Some(last.1);
                // The goal project done: the costs not yet seen full filled today.
                if let Some(p) = goal_costs.filter(|p| hh_core::modules::projects::completed(&s.state, &p.id)) {
                    for res in p.costs.keys() {
                        filled.entry(res.clone()).or_insert(last.1);
                    }
                }
            }
        }
    }
    let ended = s.state.career.last_run.as_ref().filter(|r| r.run == run && s.state.career.run_number != run);
    let (credits, days, forced) = ended.map_or((last.0, last.1, true), |r| (r.stats.credits_earned, r.days, r.forced));
    let credits = credits - before;
    let c = content();
    let done = goals(&s.state);
    if done > done_now {
        finished = Some(days);
    }
    let kept = c.events.iter().filter(|e| e.is_side() && s.state.career.completed_quests.contains(&e.id)).count();
    let v = Player::new(&mut s).view().clone();
    let quest = v.quest.as_ref().and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id));
    let share = |p: &hh_core::view::ProjectView| -> (i64, i64, BTreeMap<String, i64>) {
        let parts: Vec<i64> = p.costs.iter().map(|(res, cost)| if *cost > Fx::ZERO { (p.progress.get(res).copied().unwrap_or(Fx::ZERO).mul_int(1000) / *cost).floor_int().clamp(0, 1000) } else { 1000 }).collect();
        let paid = p.costs.keys().map(|res| (res.clone(), p.progress.get(res).copied().unwrap_or(Fx::ZERO).floor_int())).collect();
        (parts.iter().sum(), parts.iter().copied().min().unwrap_or(0), paid)
    };
    let (mut progress, mut least, mut paid) = (0i64, 0i64, BTreeMap::new());
    let mut goal_project = None;
    match quest.map(|e| &e.condition) {
        Some(Condition::ProjectCompleted { project }) => goal_project = Some(project.clone()),
        Some(Condition::IdeologyRankAny { rank } | Condition::IdeologyRank { rank, .. }) => {
            let all = hh_core::modules::ideology::score_for_rank(&s.rules, *rank);
            if all > Fx::ZERO {
                least = (best_score.max(Fx::ZERO).mul_int(1000) / all).floor_int().clamp(0, 1000);
                progress += least;
            }
        }
        _ => {}
    }
    goal_project = goal_project.or(goal_at_start);
    let mut most = 0i64;
    for p in v.projects.iter().filter(|p| p.scope != "run") {
        // One completed: nothing more to pay, but the run's goal reads as paid in full.
        if p.completed {
            if goal_project.as_deref() == Some(p.id) {
                paid = p.costs.iter().map(|(res, c)| (res.clone(), c.floor_int())).collect();
                progress += 1000 * p.costs.len() as i64;
                least = 1000;
            }
            continue;
        }
        let (sum, low, map) = share(p);
        progress += sum;
        if goal_project.as_deref() == Some(p.id) {
            least = low;
            paid = map;
        } else if goal_project.is_none() && sum > most {
            most = sum;
            paid = map;
        }
    }
    let out = Outcome { run, days, forced, done: done as i64, finished, progress, least, kept: kept as i64, credits: credits.floor_int(), paid, research, built, filled };
    Ok((out, s.state))
}

type Set = Box<dyn Fn(&mut Strategy) + Send + Sync>;

/// The values the search tries for each of a strategy's choices, read from content: the
/// line choices, then the timing choices.
fn dims() -> (Vec<Vec<Set>>, Vec<Vec<Set>>) {
    let c = content();
    let earners: Vec<String> = c
        .commands
        .iter()
        .filter(|x| x.effect.is_none() && !x.costs.is_empty())
        .filter(|x| x.produces.get("credits").copied().unwrap_or(Fx::ZERO) > x.costs.get("credits").copied().unwrap_or(Fx::ZERO))
        .map(|x| x.id.clone())
        .collect();
    let mut earn: Vec<Set> = vec![Box::new(|s| s.earn = None), Box::new(|s| s.earn = Some(Vec::new()))];
    for e in &earners {
        let e = e.clone();
        earn.push(Box::new(move |s| s.earn = Some(vec![e.clone()])));
    }
    if earners.len() > 2 {
        for skip in &earners {
            let rest: Vec<String> = earners.iter().filter(|e| *e != skip).cloned().collect();
            earn.push(Box::new(move |s| s.earn = Some(rest.clone())));
        }
    }
    let mut export: Vec<Set> = vec![Box::new(|s| s.export = None)];
    for x in &c.commands {
        if let Some(CommandEffect::Promote { good }) = &x.effect {
            let g = good.clone();
            export.push(Box::new(move |s| s.export = Some(g.clone())));
        }
    }
    let first: Vec<Set> = vec![Box::new(|s| s.export_first = false), Box::new(|s| s.export_first = s.export.is_some())];
    // Three pay-in days in the first stage: when the goal is paid decides which lines
    // are worth having (a run 2's best lines at a day-0 pay-in were not its best).
    let pay_coarse: Vec<Set> = [0u32, 30, 60].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.pay_from = x) as Set).collect();
    let tool: Vec<Set> = vec![Box::new(|s| s.tool = true), Box::new(|s| s.tool = false)];
    let shortcuts: Vec<Set> = vec![Box::new(|s| s.shortcuts = true), Box::new(|s| s.shortcuts = false)];
    let rest: Vec<Set> = vec![Box::new(|s| s.rest = false), Box::new(|s| s.rest = true)];
    let pay: Vec<Set> = [0u32, 10, 20, 30, 40, 50, 60, 75].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.pay_from = x) as Set).collect();
    let fit: Vec<Set> = [40u32, 55, 70, 85, 100].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.fit = x) as Set).collect();
    let margin: Vec<Set> = [0u32, 25, 50, 100, 200].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.margin = x) as Set).collect();
    let goal: Vec<Set> = [100u32, 0, 10, 20, 30, 40, 60].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.goal_from = x) as Set).collect();
    let procs: Vec<Set> = [0u32, 1, 2, 3].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.procs = x) as Set).collect();
    (vec![earn, export, tool, shortcuts, rest, pay_coarse], vec![goal, procs, pay, fit, margin, first])
}

fn score_text(key: RunScore, n: i64) -> String {
    let n = n.max(1);
    // The mean day holds only where every seed did a goal this run.
    let when = if key.days > 1_000_000 * (n - 1) { format!("the last on day {} (mean); ", (1_000_000 * n - key.days) / n) } else { String::new() };
    format!("{} main quests and kept projects done (sum over {n} seeds); {when}the open goal's least-paid cost (a rank: its score) {}.{}% paid, its costs summed {}.{}% (mean); {} credits earned (mean)", key.done, key.least / n / 10, key.least / n % 10, key.progress / n / 10, key.progress / n % 10, key.credits / n)
}

/// The best strategy for the run under way in `states` (one per search seed). First every
/// combination of the line choices (what the spare steps run, the export line, the
/// boredom tool, hurrying, resting) at three pay-in days; then, from each of the best [`KEEP`], the timing
/// choices (when goal growth starts, processors ahead, when to pay, growth's patience and margin, whether the
/// export line comes first) by coordinate
/// ascent: each choice's values tried in turn with the others held, the best kept, until a
/// whole pass changes nothing (at most three passes). Lines first: with one pass over all
/// seven choices a run 2 settled on a slow export line it could not leave.
fn search_run(states: &[GameState], commit: Option<usize>, threads: usize, tail: Option<&Tail>, shortlist: usize, log: &mut String) -> Result<(Strategy, Vec<Tried>, u64), String> {
    const KEEP: usize = 4;
    let run = states.first().map_or(1, |g| g.career.run_number);
    let mut cache: BTreeMap<Strategy, RunScore> = BTreeMap::new();
    let mut evals = 0u64;
    let score = |c: &Strategy, j: usize| {
        let runs: BTreeMap<u32, Strategy> = [(run, c.clone())].into_iter().collect();
        play(&states[j], &runs, commit, None).map(|x| x.0.key())
    };
    let mut eval = |cands: &[Strategy], cache: &mut BTreeMap<Strategy, RunScore>| -> Result<(), String> {
        evals += score_new(cands, cache, states.len(), threads, &score)?;
        Ok(())
    };
    let (lines, timing) = dims();
    let mut combos = vec![Strategy::default()];
    for dim in &lines {
        combos = combos
            .iter()
            .flat_map(|s| {
                dim.iter().map(move |set| {
                    let mut s = s.clone();
                    set(&mut s);
                    s
                })
            })
            .collect();
    }
    eval(&combos, &mut cache)?;
    combos.sort_by(|a, b| cache[b].cmp(&cache[a]));
    combos.dedup();
    say(log, format!("run {run}: stage 1 (the run alone): {} line combinations; best: {} [{}]", combos.len(), combos[0].label(), score_text(cache[&combos[0]], states.len() as i64)));
    let mut best = combos[0].clone();
    for start in combos.into_iter().take(KEEP) {
        let mut at = start;
        for _pass in 0..3 {
            let before = at.clone();
            for dim in &timing {
                let cands: Vec<Strategy> = dim
                    .iter()
                    .map(|set| {
                        let mut s = at.clone();
                        set(&mut s);
                        s
                    })
                    .collect();
                eval(&cands, &mut cache)?;
                for c in cands {
                    if cache[&c] > cache[&at] {
                        at = c;
                    }
                }
            }
            if at == before {
                break;
            }
        }
        if cache[&at] > cache[&best] {
            best = at;
        }
    }
    say(log, format!("run {run}: stage 1 (the run alone) done: {} [{}]", best.label(), score_text(cache[&best], states.len() as i64)));
    // What the search tried, as a balance read: the best strategy of each line
    // combination (its timing choices set aside), the ten best combinations.
    let lines_of = |s: &Strategy| Strategy { earn: s.earn.clone(), export: s.export.clone(), tool: s.tool, shortcuts: s.shortcuts, rest: s.rest, ..Strategy::default() };
    let mut all: Vec<(&Strategy, &RunScore)> = cache.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1));
    let mut seen: Vec<Strategy> = vec![lines_of(&best)];
    let mut ranked = vec![best.clone()];
    let mut tried = vec![Tried { strategy: best.label(), score: score_text(cache[&best], states.len() as i64) }];
    for (s, k) in all {
        let lines = lines_of(s);
        if !seen.contains(&lines) && tried.len() < 10 {
            seen.push(lines);
            ranked.push(s.clone());
            tried.push(Tried { strategy: s.label(), score: score_text(*k, states.len() as i64) });
        }
    }
    // The career stage (200): the run judged by the runs after it.
    if let Some(tail) = tail {
        let (career_best, more) = career_stage(states, &ranked, tail, commit, threads, shortlist, log)?;
        evals += more;
        if career_best != best {
            tried.insert(0, Tried { strategy: career_best.label(), score: "chosen by the career score (the search log has it)".to_string() });
        }
        return Ok((career_best, tried, evals));
    }
    Ok((best, tried, evals))
}

/// A start's states, one per seed, and what it is in words.
struct Start {
    key: String,
    what: String,
    states: Vec<(u64, GameState)>,
}

fn start(arg: &str, seeds: &[u64], axis: usize) -> Result<Start, Fail> {
    if arg == "new" {
        let config = load_config(BASELINE)?;
        let mut states = Vec::new();
        for &seed in seeds {
            states.push((seed, Session::new(&config, seed, None).map_err(Fail::Usage)?.state));
        }
        let name = hh_core::content::AXES.get(axis.wrapping_sub(1)).copied().unwrap_or("no axis");
        return Ok(Start { key: strategy::career_key(Some(axis)), what: format!("a new game, run by run, committed to the {name} axis"), states });
    }
    let cp = crate::checkpoints::load(crate::checkpoints::DIR, arg)?;
    let base = GameState::from_json(&cp.state).map_err(|e| Fail::Check(format!("{arg}: made on rules revision {}, and this build ({RULES_REVISION}) can't load it: {e}", cp.rules_revision)))?;
    let states = seeds
        .iter()
        .map(|&seed| {
            let mut g = base.clone();
            reseed(&mut g, seed);
            (seed, g)
        })
        .collect();
    Ok(Start { key: arg.to_string(), what: format!("checkpoint {} ({}), run {} day {}, its future reseeded per seed", cp.id, cp.name, cp.run, cp.day), states })
}

struct Args {
    start: String,
    seeds: u64,
    first: u64,
    runs: u32,
    threads: usize,
    write: bool,
    file: String,
    key: Option<String>,
    reference: bool,
    plain: bool,
    /// `--run-only`: no career stage (each run scored alone, as before 200).
    run_only: bool,
    trace: bool,
    dump: Option<String>,
    axis: usize,
    /// `--content DIR` was given (a content variant).
    variant: bool,
    /// `--try RUN=JSON`: a strategy for that run in place of the stored one (a what-if).
    tries: Vec<(u32, Strategy)>,
    /// `--other F`: where a search writes the career its `learn` branch did not keep.
    other: Option<String>,
    /// `--shortlist N`: the career stage's line combinations (206; the run-alone stage's
    /// best of each, at most ten).
    shortlist: usize,
    /// `--warm` (207): each run starts from the strategy stored under the key and steps its
    /// line choices, then timing and `learn`, one at a time under the career score (no
    /// run-alone stage, no `learn` branch).
    warm: bool,
    /// `--extend` (207): a new career whose last run leaves its goal undone on most search
    /// seeds is searched for a run more.
    extend: bool,
}

fn in_range(flag: &str, v: u64, lo: u64, hi: u64) -> Result<u64, Fail> {
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else if hi == u64::MAX {
        Err(Fail::Usage(format!("{flag} must be at least {lo} (given {v})")))
    } else {
        Err(Fail::Usage(format!("{flag} must be {lo} to {hi} (given {v})")))
    }
}

fn args(rest: &[String], seeds: u64, first: u64) -> Result<Args, Fail> {
    let mut a = Args { start: String::new(), seeds, first, runs: 3, threads: THREADS, write: false, file: strategy::PATH.to_string(), key: None, reference: false, plain: false, run_only: false, trace: false, dump: None, axis: agents::SKILLED_AXIS, variant: false, tries: Vec::new(), other: None, shortlist: SHORTLIST, warm: false, extend: false };
    let mut it = rest.iter();
    while let Some(x) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{x} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{s:?} is not a number")));
        match x.as_str() {
            // Out of range is a usage error (204: 0 seeds read as 1, axis 9 as the
            // Rationalist, run 0 as run 1, silently).
            "--seeds" => a.seeds = in_range("--seeds", num(val()?)?, 1, u64::MAX)?,
            "--first-seed" => a.first = num(val()?)?,
            "--runs" => a.runs = in_range("--runs", num(val()?)?, 1, 9)? as u32,
            "--threads" => a.threads = num(val()?)?.max(1) as usize,
            "--axis" => a.axis = in_range("--axis", num(val()?)?, 1, hh_core::content::AXES.len() as u64)? as usize,
            "--file" => a.file = val()?,
            "--key" => a.key = Some(val()?),
            "--dump" => a.dump = Some(val()?),
            "--other" => a.other = Some(val()?),
            "--shortlist" => a.shortlist = in_range("--shortlist", num(val()?)?, 1, 10)? as usize,
            "--try" => {
                let v = val()?;
                let (run, json) = v.split_once('=').ok_or_else(|| Fail::Usage("--try RUN=JSON".into()))?;
                let run = run.parse::<u32>().map_err(|_| Fail::Usage(format!("--try: {run:?} is not a run number")))?;
                let s: Strategy = serde_json::from_str(json).map_err(|e| Fail::Usage(format!("--try: {e}")))?;
                a.tries.push((run, s));
            }
            "--content" => {
                val()?;
                a.variant = true;
            }
            "--write" => a.write = true,
            "--reference" => a.reference = true,
            "--plain" => a.plain = true,
            "--run-only" => a.run_only = true,
            "--warm" => a.warm = true,
            "--extend" => a.extend = true,
            "--trace" => a.trace = true,
            f if f.starts_with("--") => return usage(format!("strategy: unknown option {f:?}")),
            f if a.start.is_empty() => a.start = f.to_string(),
            f => return usage(format!("strategy: one start at a time (also given {f:?})")),
        }
    }
    if a.start.is_empty() {
        return usage("strategy: give a start: new, or a checkpoint id");
    }
    Ok(a)
}

/// The strategies file at `path`: the game's own falls back to the built-in copy when
/// absent, another file starts empty; one that does not parse is an error (a `--write`
/// over it would lose its other starts).
fn read_file(path: &str) -> Result<strategy::File, Fail> {
    match std::fs::read_to_string(path) {
        Ok(t) => strategy::File::parse(&t).map_err(|e| Fail::Usage(format!("{path}: {e}"))),
        Err(_) if path == strategy::PATH => Ok(strategy::File::built_in()),
        Err(_) => Ok(strategy::File::default()),
    }
}

fn config_hash(g: &GameState) -> String {
    hh_core::Rules::for_state(g).map(|r| r.config_hash.to_string()).unwrap_or_default()
}

/// Whether two paths name one file (the same text, or the same file on disk).
fn same_file(a: &str, b: &str) -> bool {
    a == b || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

/// `hh-sim strategy search`: a refusal by the held-out guard is a failed check (the
/// output says why).
fn search(rest: &[String]) -> Result<String, Fail> {
    match search_guarded(rest)? {
        (t, None) => Ok(t),
        (t, Some(_)) => Err(Fail::Check(t)),
    }
}

/// The search, and the held-out guard's refusal when `--write` was given and it refused.
fn search_guarded(rest: &[String]) -> Result<(String, Option<String>), Fail> {
    let a = args(rest, 4, 1)?;
    // One parser serves both: an option of the other's is refused, not ignored (204).
    if a.reference || a.plain || a.trace || a.dump.is_some() {
        return usage("strategy search: --reference, --plain, --trace and --dump are read's options");
    }
    if a.write && a.variant && same_file(&a.file, strategy::PATH) {
        return usage(format!("strategy search --content: a content variant's strategies are not the game's; give --file F (not {})", strategy::PATH));
    }
    if a.other.as_deref().is_some_and(|o| same_file(o, strategy::PATH) || same_file(o, &a.file)) {
        return usage("strategy search --other: not the game's strategies file nor --file");
    }
    let seeds: Vec<u64> = (a.first..a.first + a.seeds).collect();
    let st = start(&a.start, &seeds, a.axis)?;
    let clock = std::time::Instant::now();
    SEARCH_START.get_or_init(|| clock);
    let mut t = String::new();
    say(&mut t, format!("search from {} on seeds {}..{}", st.what, a.first, a.first + a.seeds - 1));
    let states: Vec<GameState> = st.states.iter().map(|x| x.1.clone()).collect();
    let mut found = Found { rules_revision: RULES_REVISION, config: format!("{} content {}", config_hash(&states[0]), hh_core::content_hash()), start: st.what.clone(), seeds: seeds.clone(), axis: a.axis, ..Found::default() };
    let mut n_runs = if a.start == "new" { a.runs } else { 1 };
    // The career score's later runs (200): a career's runs after the one searched play
    // the strategies stored for them (the last search's), a checkpoint's next run the
    // candidate's own; the tail ends at the last run searched, or one past it while the
    // goal is open.
    let key = a.key.clone().unwrap_or(st.key.clone());
    let stored = read_file(&a.file)?.starts.get(&key).map(|f| f.runs.clone()).unwrap_or_default();
    let first_run = states[0].career.run_number;
    let last_run = first_run + n_runs - 1;
    // The `learn` branch (203): a new career's run 1 kept without `learn` is also played
    // with it, the later runs searched again on what that leaves, and the career with the
    // better career score on the search's seeds kept.
    // A warm search starts from the stored career and keeps its run 1 `learn` choice
    // unless the timing pass changes it: no branch.
    if a.warm && stored.is_empty() {
        return usage(format!("strategy search --warm: nothing stored under [{key}] in {} to start from", a.file));
    }
    if a.warm && (a.run_only || a.other.is_some()) {
        return usage("strategy search --warm: --run-only and --other are the full search's (a warm search runs the career stage alone, with no learn branch)");
    }
    let branch = !a.warm && a.start == "new" && n_runs > 1 && !a.run_only && !a.tries.iter().any(|x| x.0 == first_run);
    let after = search_runs(states.clone(), if branch { first_run } else { last_run }, last_run, &a, &seeds, &stored, &mut found, &mut t)?;
    // A warm career that stops short (a run that does not end on every seed): the stored
    // strategy no longer plays; refused, so `regenerate` searches cold.
    if a.warm && after.is_empty() {
        return Ok((t, Some(format!("the warm start did not play out to run {last_run} on every search seed"))));
    }
    let mut other: Option<Found> = None;
    if branch && !after.is_empty() {
        let base_evals = found.evals;
        let r1 = found.runs[&first_run].clone();
        let mut main = found.clone();
        say(&mut t, format!("runs {}-{last_run}: searched on run 1 as kept ({})", first_run + 1, if r1.learn { "with learn: it is the learn branch" } else { "without learn" }));
        search_runs(after, last_run, last_run, &a, &seeds, &stored, &mut main, &mut t)?;
        if r1.learn {
            found = main;
        } else {
            say(&mut t, format!("the learn branch: run {first_run} with learn, runs {}-{last_run} searched again on what it leaves", first_run + 1));
            let mut br = found.clone();
            br.runs.insert(first_run, Strategy { learn: true, ..r1 });
            let runs = br.runs.clone();
            let played = crate::pool::par_map(states.len(), a.threads, |i| play(&states[i], &runs, Some(a.axis), None));
            let played: Vec<(Outcome, GameState)> = played.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
            let rows: Vec<(u64, Outcome)> = played.iter().enumerate().map(|(i, x)| (seeds[i], x.0.clone())).collect();
            br.did.insert(first_run, did(&rows));
            let next: Vec<GameState> = played.into_iter().map(|x| x.1).collect();
            br.evals += states.len() as u64;
            if next.iter().any(|g| g.career.run_number == first_run) {
                say(&mut t, format!("run {first_run} with learn did not end on every seed within {RUN_CAP} days: the branch's later runs not searched"));
            } else {
                search_runs(next, last_run, last_run, &a, &seeds, &stored, &mut br, &mut t)?;
            }
            // Each whole career scored from the start, as the career stage scores a run.
            let score = |f: &Found| -> Result<CareerScore, Fail> {
                let tail = Tail { later: f.runs.clone(), last: last_run };
                let r = crate::pool::par_map(states.len(), a.threads, |i| career(&states[i], &f.runs[&first_run], &tail, Some(a.axis)));
                r.into_iter().try_fold(CareerScore::default(), |acc, k| k.map(|k| acc + k)).map_err(Fail::Check)
            };
            let (sm, sb) = (score(&main)?, score(&br)?);
            let n = states.len() as i64;
            say(&mut t, format!("without learn: [{}]", career_text(sm, n)));
            say(&mut t, format!("the learn branch: [{}]", career_text(sb, n)));
            let evals = main.evals + br.evals - base_evals + 2 * states.len() as u64;
            let (mut won, lost, name) = if sb > sm { (br, main, "the learn branch") } else { (main, br, "without learn") };
            won.evals = evals;
            won.tried.entry(first_run).or_default().insert(0, Tried { strategy: format!("kept: {name}"), score: format!("career scores: without learn [{}]; the learn branch [{}]", career_text(sm, n), career_text(sb, n)) });
            say(&mut t, format!("kept {name}"));
            found = won;
            other = Some(lost);
        }
    }
    // `--extend` (207): a career whose last run leaves its goal undone on more than half
    // the search seeds is searched for one run more, from the states the career found
    // leaves (warm: from its last run's strategy). Decided on what was found, so a run
    // searched past a goal already done (another act's play) is never stored for it.
    if a.extend && a.start == "new" && found.runs.keys().next_back() == Some(&last_run) {
        let runs = found.runs.clone();
        let ends = crate::pool::par_map(states.len(), a.threads, |i| {
            let mut g = states[i].clone();
            let mut done = false;
            for _ in 0..n_runs {
                // The run's goal: the quest's project at its start when it has one (done:
                // completed by the run's end), else any goal done in the run.
                let goal = hh_core::modules::events::active_quest(&g).and_then(|e| if let Condition::ProjectCompleted { project } = &e.condition { Some(project.clone()) } else { None });
                let (o, next) = play(&g, &runs, Some(a.axis), None)?;
                done = match &goal {
                    Some(p) => hh_core::modules::projects::completed(&next, p),
                    None => o.finished.is_some(),
                };
                g = next;
            }
            Ok::<_, String>((done, g))
        });
        let ends: Vec<(bool, GameState)> = ends.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
        let done = ends.iter().filter(|x| x.0).count();
        let ended = ends.iter().all(|x| x.1.career.run_number == last_run + 1);
        if ended && done * 2 < seeds.len() {
            say(&mut t, format!("run {last_run}'s goal done on {done} of {} search seeds: the career searched for a run more", seeds.len()));
            let from = found.runs.clone();
            search_runs(ends.into_iter().map(|x| x.1).collect(), last_run + 1, last_run + 1, &a, &seeds, &from, &mut found, &mut t)?;
            n_runs += 1;
        }
    }
    found.seconds = clock.elapsed().as_secs();
    let _ = writeln!(t, "{} run-rollouts in {} s on {} threads", found.evals, found.seconds, a.threads);
    for (run, s) in &found.runs {
        let _ = writeln!(t, "run {run}: {}", s.label());
        // As `--try` takes it, so a career the guard refuses can still be read (206).
        let _ = writeln!(t, "  --try {run}='{}'", serde_json::to_string(s).unwrap_or_default());
    }
    // `--other F`: the career the branch did not keep, for a held-out read of both.
    match (&a.other, other) {
        (Some(path), Some(o)) => {
            write_found(path, &key, o)?;
            let _ = writeln!(t, "wrote the career not kept to {path} [{key}]");
        }
        (Some(path), None) => {
            let _ = writeln!(t, "no learn branch ran (run 1 kept learn itself, or no branch for this search): nothing written to {path}");
        }
        _ => {}
    }
    let mut refused = None;
    if a.write {
        // The held-out guard (206): what the search found is stored only when it reaches
        // the arc's steps on the guard's seeds at least as often as the stored entry, and as
        // soon by the median day of the last.
        let (verdict, text) = guard(&a, &key, &found, n_runs)?;
        t.push_str(&text);
        match verdict {
            Ok(why) => {
                found.held_out = text.lines().map(|l| l.trim_start_matches("held out ")).collect::<Vec<_>>().join("; ");
                write_found(&a.file, &key, found)?;
                say(&mut t, format!("stored ({why}): wrote {} [{key}]", a.file));
            }
            Err(why) => {
                say(&mut t, format!("refused ({why}): {} [{key}] keeps the stored entry", a.file));
                // A stale entry the guard just read on this revision, and kept over a fresh
                // search, is current: it is stamped so, or it would stay stale for good. (A
                // warm search refused leaves it: `regenerate` searches cold next, which does.)
                if let Some(mut old) = read_file(&a.file)?.starts.get(&key).cloned().filter(|o| !a.warm && o.rules_revision != RULES_REVISION) {
                    old.held_out = format!("kept over a search on revision {RULES_REVISION} (searched on {}): {}", old.rules_revision, text.lines().map(|l| l.trim_start_matches("held out ")).collect::<Vec<_>>().join("; "));
                    old.rules_revision = RULES_REVISION;
                    old.config.clone_from(&found.config);
                    write_found(&a.file, &key, old)?;
                    say(&mut t, format!("restamped {} [{key}] to rules revision {RULES_REVISION}", a.file));
                }
                refused = Some(why);
            }
        }
    }
    Ok((t, refused))
}

fn write_found(path: &str, key: &str, found: Found) -> Result<(), Fail> {
    let mut f = read_file(path)?;
    f.starts.insert(key.to_string(), found);
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, f.to_text()).and_then(|()| std::fs::rename(&tmp, path)).map_err(|e| Fail::Check(format!("{path}: {e}")))
}

/// Searches each run from the one under way in `states` to `stop` into `found`, each from
/// the states the kept strategy of the run before leaves on each seed; each run's career
/// stage scores it to `last_run` (the career's last). Returns the states after the last
/// run searched (empty where a run did not end on every seed).
#[allow(clippy::too_many_arguments)]
fn search_runs(mut states: Vec<GameState>, stop: u32, last_run: u32, a: &Args, seeds: &[u64], stored: &BTreeMap<u32, Strategy>, found: &mut Found, t: &mut String) -> Result<Vec<GameState>, Fail> {
    loop {
        let run = states[0].career.run_number;
        let tail = Tail { later: stored.range(run + 1..).map(|(r, s)| (*r, s.clone())).collect(), last: last_run };
        // `--try RUN=JSON` fixes that run's strategy (a what-if).
        let (best, tried, evals) = match a.tries.iter().find(|x| x.0 == run) {
            Some((_, s)) => {
                say(t, format!("run {run}: given, not searched: {}", s.label()));
                (s.clone(), Vec::new(), 0)
            }
            None if a.warm => {
                // The warm start (207): the stored strategy for this run (a run with none
                // stored: the nearest earlier run's, as the player plays it), each choice
                // tried one at a time from it under the career score ([`warm_pass`]).
                let from = stored.range(..=run).next_back().map(|x| x.1.clone()).unwrap_or_default();
                let mut cache = BTreeMap::new();
                let (best, evals) = warm_pass(&states, from.clone(), &mut cache, &tail, Some(a.axis), a.threads).map_err(Fail::Check)?;
                let n = states.len() as i64;
                say(t, format!("run {run}: warm, from the stored {} [{}]", from.label(), career_text(cache[&from], n)));
                say(t, format!("run {run}: warm timing pass done: {} [{}]", best.label(), career_text(cache[&best], n)));
                let mut tried = vec![Tried { strategy: best.label(), score: format!("warm start, career-scored: {}", career_text(cache[&best], n)) }];
                if best != from {
                    tried.push(Tried { strategy: from.label(), score: format!("the stored strategy it started from: {}", career_text(cache[&from], n)) });
                }
                (best, tried, evals)
            }
            None => search_run(&states, Some(a.axis), a.threads, (!a.run_only).then_some(&tail), a.shortlist, t).map_err(Fail::Check)?,
        };
        found.evals += evals;
        found.tried.insert(run, tried);
        found.runs.insert(run, best);
        // The run played on its best strategy on each seed: what it researched and built
        // (for `show`), and the state the next run starts from.
        let runs = found.runs.clone();
        let played = crate::pool::par_map(states.len(), a.threads, |i| play(&states[i], &runs, Some(a.axis), None));
        let played: Vec<(Outcome, GameState)> = played.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
        let rows: Vec<(u64, Outcome)> = played.iter().enumerate().map(|(i, x)| (seeds[i], x.0.clone())).collect();
        found.did.insert(run, did(&rows));
        say(t, format!("run {run} done: kept {}", found.runs[&run].label()));
        // The next run starts where this one's best strategy leaves each seed.
        states = played.into_iter().map(|x| x.1).collect();
        if states.iter().any(|g| g.career.run_number == run) {
            say(t, format!("run {run} did not end on every seed within {RUN_CAP} days: later runs not searched"));
            return Ok(Vec::new());
        }
        if run >= stop {
            return Ok(states);
        }
    }
}

/// A read's rows for one run: seed and outcome.
type Rows = Vec<(u64, Outcome)>;

fn table(name: &str, rows: &[(u64, Outcome)], t: &mut String) {
    let res: Vec<String> = rows.iter().flat_map(|r| r.1.paid.keys().cloned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    // The last column but one is every kept project's paid shares summed, a cost each (204:
    // headed "goal paid", it read 400.0% for one goal paid in full).
    let _ = writeln!(t, "\n{name}\n| seed | run | days | end | earned | {}paid, summed | least paid | shares summed | done |", res.iter().map(|r| format!("{r} | ")).collect::<String>());
    let _ = writeln!(t, "|---|---|---|---|---|{}---|---|---|---|", "---|".repeat(res.len()));
    let cells = |o: &Outcome| res.iter().map(|r| format!("{} | ", o.paid.get(r).copied().unwrap_or(0))).collect::<String>();
    for (seed, o) in rows {
        let _ = writeln!(t, "| {seed} | {} | {} | {} | {} | {}{} | {}.{}% | {}.{}% | {} |", o.run, o.days, if o.forced { "forced" } else { "retired" }, o.credits, cells(o), o.paid_sum(), o.least / 10, o.least % 10, o.progress / 10, o.progress % 10, o.finished.map_or(format!("{}", o.done), |d| format!("{} (day {d})", o.done)));
    }
    let med = |f: &dyn Fn(&Outcome) -> i64| crate::axes::median(rows.iter().map(|r| f(&r.1)).collect()).unwrap_or(0);
    let _ = writeln!(
        t,
        "| median | | {} | | {} | {}{} | {}.{}% | {}.{}% | {} |",
        med(&|o| o.days as i64),
        med(&|o| o.credits),
        res.iter().map(|r| format!("{} | ", med(&|o| o.paid.get(r).copied().unwrap_or(0)))).collect::<String>(),
        med(&|o| o.paid_sum()),
        med(&|o| o.least) / 10,
        med(&|o| o.least) % 10,
        med(&|o| o.progress) / 10,
        med(&|o| o.progress) % 10,
        med(&|o| o.done)
    );
}

/// What a run's seeds researched and built (200): each id with the number of seeds it was
/// on at the run's last look.
fn did(rows: &[(u64, Outcome)]) -> String {
    let count = |f: &dyn Fn(&Outcome) -> &Vec<String>| {
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for r in rows {
            for id in f(&r.1) {
                *n.entry(id.as_str()).or_default() += 1;
            }
        }
        n.iter().map(|(id, k)| format!("{id} {k}")).collect::<Vec<_>>().join(", ")
    };
    format!("researched (seeds of {}): {}\nbuilt: {}", rows.len(), count(&|o| &o.research), count(&|o| &o.built))
}

/// The run's goal project's costs as they filled (207), outcomes only: per cost, the seeds
/// on which it was paid in full in the run and their median run day; and, over the seeds
/// on which every cost was, the cost that filled last (ties: each counted).
fn fills(rows: &[(u64, Outcome)]) -> String {
    let mut days: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    let mut done = Vec::new();
    for (_, o) in rows {
        for (res, d) in &o.filled {
            days.entry(res.as_str()).or_default().push(*d as i64);
        }
        if o.filled.len() == o.paid.len() && !o.filled.is_empty() {
            let end = o.filled.values().max().copied().unwrap_or(0);
            done.push(end as i64);
            for (res, d) in &o.filled {
                if *d == end {
                    *last.entry(res.as_str()).or_default() += 1;
                }
            }
        }
    }
    if days.is_empty() {
        return "goal costs filled: none".to_string();
    }
    let each: Vec<String> = days.iter().map(|(r, d)| format!("{r} on {} seeds (median day {})", d.len(), crate::axes::median(d.clone()).unwrap_or(0))).collect();
    let lasts: Vec<String> = last.iter().map(|(r, n)| format!("{r} {n}")).collect();
    let all = match crate::axes::median(done.clone()) {
        Some(d) => format!("every cost on {} seeds (median day {d})", done.len()),
        None => "every cost on no seed".to_string(),
    };
    format!("goal costs filled: {}; {all}; the last to fill (seeds): {}", each.join(", "), if lasts.is_empty() { "-".to_string() } else { lasts.join(", ") })
}

/// Each seed's career from its start, `n_runs` runs on `runs` (a run that does not end
/// within [`RUN_CAP`] days ends the seed's career there): the outcomes by run, and the
/// first seed's purchases with the planner's note when `trace` (one thread then).
fn play_careers(states: &[(u64, GameState)], runs: &BTreeMap<u32, Strategy>, n_runs: u32, axis: usize, threads: usize, trace: bool) -> Result<(Vec<Rows>, String), Fail> {
    let per_seed = crate::pool::par_map(states.len(), if trace { 1 } else { threads }, |i| {
        let mut g = states[i].1.clone();
        let mut outs = Vec::new();
        let mut notes = String::new();
        for _ in 0..n_runs {
            let (o, next) = play(&g, runs, Some(axis), if trace && i == 0 { Some(&mut notes) } else { None })?;
            let stuck = next.career.run_number == g.career.run_number;
            outs.push(o);
            g = next;
            if stuck {
                break;
            }
        }
        Ok::<_, String>((outs, notes))
    });
    let mut by_run: Vec<Rows> = vec![Vec::new(); n_runs as usize];
    let mut notes = String::new();
    for (i, r) in per_seed.into_iter().enumerate() {
        let (outs, n) = r.map_err(Fail::Check)?;
        notes.push_str(&n);
        for (k, o) in outs.into_iter().enumerate() {
            by_run[k].push((states[i].0, o));
        }
    }
    Ok((by_run, notes))
}

/// The held-out guard's seeds (206): the 16 careers 203 read held out, on which the
/// Humanist's `learn` career, best on its six search seeds, missed run 3's goal on three.
/// Fixed, so every guard decision reads the same futures; a final read of a stored entry
/// takes fresh seeds (docs/seeds.md).
const GUARD_FIRST: u64 = 3559;
const GUARD_SEEDS: u64 = 16;

fn guard_seeds() -> Vec<u64> {
    (GUARD_FIRST..GUARD_FIRST + GUARD_SEEDS).collect()
}

/// The arc a read reached (206), outcomes only: per run of the read, the seeds that did
/// the run's goal (a main quest or kept project done in it), a seed counting for a run
/// only when it counted for every run before; and the median day of the last run on which
/// its goal was done, over the seeds that counted (a new career's: run 1's goals, run 2's
/// rank, run 3's Telescope).
///
/// 207: counted on the career's goals, not on a goal in each run, so a run that only pays
/// into a project the next run finishes (a longer career) breaks no seed's arc: a run's
/// **level** is the goals done in the career by its end on the read's median seed (the
/// guard: the higher of the two reads'), a seed counts for the run when it has done at
/// least that many, and the day is the median career day (from the read's start) the last
/// run's level was reached, over the seeds that reached it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Arc {
    /// Per run of the read, each seed's goals done in the career by the run's end and the
    /// career day of the last of them (a seed whose career stopped short is absent).
    by_run: Vec<BTreeMap<u64, (i64, Option<i64>)>>,
    seeds: usize,
}

impl Arc {
    fn of(rows: &[Rows], seeds: usize) -> Arc {
        let mut before: BTreeMap<u64, i64> = BTreeMap::new();
        let mut last: BTreeMap<u64, Option<i64>> = BTreeMap::new();
        let mut by_run = Vec::new();
        for r in rows {
            let mut m = BTreeMap::new();
            for (seed, o) in r {
                let b = before.entry(*seed).or_insert(0);
                let l = last.entry(*seed).or_insert(None);
                if let Some(f) = o.finished {
                    *l = Some(*b + f as i64);
                }
                *b += o.days as i64;
                m.insert(*seed, (o.done, *l));
            }
            by_run.push(m);
        }
        Arc { by_run, seeds }
    }

    /// Each run's level on this read alone: the median seed's goals done by its end.
    fn levels(&self) -> Vec<i64> {
        self.by_run.iter().map(|m| crate::axes::median(m.values().map(|x| x.0).collect()).unwrap_or(0)).collect()
    }

    /// Per run, the seeds that had done the run's level of goals by its end.
    fn steps(&self, levels: &[i64]) -> Vec<usize> {
        self.by_run.iter().zip(levels).map(|(m, l)| m.values().filter(|x| x.0 >= *l).count()).collect()
    }

    /// The median, over the seeds that reached the last run's level, of the career day of
    /// the last goal done by the end of the first run in which they had reached it (a run
    /// that does more than the level counts its later goals' day too).
    fn day(&self, levels: &[i64]) -> Option<i64> {
        let level = *levels.get(self.by_run.len().checked_sub(1)?)?;
        let last = self.by_run.last()?;
        let days = last.keys().filter_map(|s| self.by_run.iter().find_map(|m| m.get(s).filter(|x| x.0 >= level).map(|x| x.1)).flatten()).collect();
        crate::axes::median(days)
    }

    fn text_at(&self, levels: &[i64]) -> String {
        let steps: Vec<String> = self.steps(levels).iter().enumerate().map(|(k, n)| format!("run {} {n}/{} ({} goals)", k + 1, self.seeds, levels[k])).collect();
        format!("{}; median career day of the last level {}", steps.join(", "), self.day(levels).map_or("-".to_string(), |d| d.to_string()))
    }

    fn text(&self) -> String {
        self.text_at(&self.levels())
    }

    /// The levels both reads are counted at: per run, the higher of the two.
    fn shared(&self, other: &Arc) -> Vec<i64> {
        let (a, b) = (self.levels(), other.levels());
        (0..a.len().max(b.len())).map(|k| a.get(k).copied().unwrap_or(0).max(b.get(k).copied().unwrap_or(0))).collect()
    }

    /// Per run, the seeds that had done at least `level` goals by its end.
    fn count(&self, run: usize, level: i64) -> usize {
        self.by_run.get(run).map_or(0, |m| m.values().filter(|x| x.0 >= level).count())
    }

    /// The most goals any seed had done by the run's end.
    fn top(&self, run: usize) -> i64 {
        self.by_run.get(run).and_then(|m| m.values().map(|x| x.0).max()).unwrap_or(0)
    }

    /// Whether `self` (a search's find) may replace `stored`, and why: refused when, in any
    /// run, any number of goals (not only the median seed's) is reached on fewer seeds, or
    /// when every count is the same and the shared levels' last comes on a later median day
    /// (a tie stores).
    fn against(&self, stored: &Arc) -> Result<String, String> {
        let levels = self.shared(stored);
        let n = self.by_run.len().max(stored.by_run.len());
        let mut more = false;
        for k in 0..n {
            for level in 1..=self.top(k).max(stored.top(k)) {
                let (m, t) = (self.count(k, level), stored.count(k, level));
                if m < t {
                    return Err(format!("run {}'s {level} goals reached on {m} of {} held-out seeds, the stored entry's on {t}", k + 1, self.seeds));
                }
                more |= m > t;
            }
        }
        if more {
            return Ok("its goals reached on more held-out seeds".to_string());
        }
        match (self.day(&levels), stored.day(&levels)) {
            (Some(d), Some(s)) if d > s => Err(format!("its goals reached as often, but the last level on median career day {d}, the stored entry's on {s}")),
            (Some(d), Some(s)) if d < s => Ok(format!("its goals reached as often, the last level sooner (median career day {d}, the stored {s})")),
            _ => Ok("a tie with the stored entry".to_string()),
        }
    }
}

/// The held-out guard (206): `found` and the entry stored under `key` in `a.file`, each
/// played on the guard's seeds from `a.start`, side by side; `Ok` to store, `Err` to keep
/// the stored entry, each with why. The text is what to print.
fn guard(a: &Args, key: &str, found: &Found, n_runs: u32) -> Result<(Result<String, String>, String), Fail> {
    let seeds = guard_seeds();
    let st = start(&a.start, &seeds, a.axis)?;
    let mut t = String::new();
    if seeds.iter().any(|s| found.seeds.contains(s)) {
        say(&mut t, "warning: the guard's seeds include the search's own".to_string());
    }
    // Both sides play as many runs as the longer of the two careers, so a find with fewer
    // runs is never judged on a shorter arc than the entry it would replace.
    let stored = read_file(&a.file)?.starts.get(key).cloned();
    // Runs counted from the start's own (a checkpoint's run 3 entry is one run, not three).
    let first = st.states.first().map_or(1, |x| x.1.career.run_number);
    let last = |runs: &BTreeMap<u32, Strategy>| runs.keys().next_back().map_or(0, |r| (r + 1).saturating_sub(first));
    let n_runs = n_runs.max(last(&found.runs)).max(stored.as_ref().map_or(0, |o| last(&o.runs)));
    let read = |runs: &BTreeMap<u32, Strategy>| -> Result<Arc, Fail> { Ok(Arc::of(&play_careers(&st.states, runs, n_runs, a.axis, a.threads, false)?.0, seeds.len())) };
    let new = read(&found.runs)?;
    let span = format!("seeds {}..{}", seeds[0], seeds[seeds.len() - 1]);
    let verdict = match stored.as_ref() {
        Some(old) => {
            // Both read at the shared levels, as the verdict counts them.
            let old_arc = read(&old.runs)?;
            let levels = new.shared(&old_arc);
            say(&mut t, format!("held out ({span}), found:  {}", new.text_at(&levels)));
            say(&mut t, format!("held out ({span}), stored: {}", old_arc.text_at(&levels)));
            new.against(&old_arc)
        }
        None => {
            say(&mut t, format!("held out ({span}), found:  {}", new.text()));
            Ok(format!("nothing stored under [{key}]"))
        }
    };
    Ok((verdict, t))
}

fn read_cmd(rest: &[String]) -> Result<String, Fail> {
    let a = args(rest, 8, 101)?;
    if a.write || a.run_only || a.warm || a.extend || a.other.is_some() || a.shortlist != SHORTLIST {
        return usage("strategy read: --write, --run-only, --warm, --extend, --other and --shortlist are search's options");
    }
    if a.dump.is_some() && a.start == "new" {
        return usage("strategy read --dump: a checkpoint start's saves (a new game has none to write)");
    }
    let seeds: Vec<u64> = (a.first..a.first + a.seeds).collect();
    let st = start(&a.start, &seeds, a.axis)?;
    let file = read_file(&a.file)?;
    let key = a.key.clone().unwrap_or(st.key.clone());
    let found = file.starts.get(&key);
    let mut runs = found.map(|f| f.runs.clone()).unwrap_or_default();
    for (run, s) in &a.tries {
        runs.insert(*run, s.clone());
    }
    let mut t = format!("read from {} on seeds {}..{}\n", st.what, a.first, a.first + a.seeds - 1);
    if st.states.iter().any(|x| guard_seeds().contains(&x.0)) {
        let _ = writeln!(t, "warning: some of these seeds are the held-out guard's ({GUARD_FIRST}..{}): the searches stored were chosen on them", GUARD_FIRST + GUARD_SEEDS - 1);
    }
    match found {
        Some(f) => {
            let stale = f.rules_revision != RULES_REVISION;
            let _ = writeln!(t, "strategies [{key}] of {}, searched on rules revision {}{} (seeds {:?})", a.file, f.rules_revision, if stale { format!(" (STALE: this engine plays {RULES_REVISION})") } else { String::new() }, f.seeds);
            if seeds.iter().any(|s| f.seeds.contains(s)) {
                let _ = writeln!(t, "warning: some of these seeds are the search's own: not a held-out read");
            }
            for (run, s) in &f.runs {
                let _ = writeln!(t, "  run {run}: {}", s.label());
            }
        }
        None => {
            let _ = writeln!(t, "no strategies stored for [{key}] in {}: the model's defaults play", a.file);
        }
    }
    if let Some(dir) = &a.dump {
        // The start's reseeded saves as checkpoint files, for another build's
        // `checkpoints vs <id>_<seed> --dir DIR`.
        if a.start != "new" {
            let cp = crate::checkpoints::load(crate::checkpoints::DIR, &a.start)?;
            std::fs::create_dir_all(dir).map_err(|e| Fail::Check(format!("{dir}: {e}")))?;
            for (seed, g) in &st.states {
                let mut c = cp.clone();
                c.id = format!("{}_{seed}", cp.id);
                c.state = g.to_json();
                let text = serde_json::to_string(&c).map_err(|e| Fail::Check(e.to_string()))?;
                std::fs::write(format!("{dir}/{}.json", c.id), text).map_err(|e| Fail::Check(format!("{dir}: {e}")))?;
            }
            let _ = writeln!(t, "wrote {} reseeded checkpoint files to {dir}", st.states.len());
        }
    }
    let n_runs = if a.start == "new" { a.runs } else { 1 };
    let clock = std::time::Instant::now();
    let career = |runs: &BTreeMap<u32, Strategy>, trace: bool| play_careers(&st.states, runs, n_runs, a.axis, a.threads, trace);
    for (run, s) in &a.tries {
        let _ = writeln!(t, "  tried by hand, run {run}: {}", s.label());
    }
    let (rows, notes) = career(&runs, a.trace)?;
    let wall = clock.elapsed();
    for (k, r) in rows.iter().enumerate() {
        table(&format!("the expert, run {} of the read", k + 1), r, &mut t);
        let _ = writeln!(t, "{}\n{}", did(r), fills(r));
    }
    let careers = st.states.len() as u64;
    // The arc as the held-out guard reads it (206).
    let _ = writeln!(t, "\narc: {}", Arc::of(&rows, st.states.len()).text());
    let _ = writeln!(t, "\n{careers} careers of {n_runs} run(s) in {:.2} s wall on {} threads", wall.as_secs_f64(), a.threads);
    if a.plain {
        let (rows, _) = career(&BTreeMap::new(), false)?;
        for (k, r) in rows.iter().enumerate() {
            table(&format!("no strategy (the model's defaults), run {} of the read", k + 1), r, &mut t);
        }
    }
    if a.reference {
        // The reference opening (189) from each seed's same start, to that run's end.
        let res = crate::pool::par_map(st.states.len(), a.threads, |i| {
            let mut agent = agents::build(crate::axes::REFERENCE_SPEC, st.states[i].0)?;
            play_agent(&st.states[i].1, agent.as_mut(), None).map(|x| x.0)
        });
        let rows: Vec<(u64, Outcome)> = res.into_iter().enumerate().map(|(i, r)| r.map(|o| (st.states[i].0, o))).collect::<Result<_, _>>().map_err(Fail::Check)?;
        table("the reference opening, from the same start, that run", &rows, &mut t);
    }
    if a.trace {
        let _ = writeln!(t, "\nthe first seed's looks that bought or researched:\n{notes}");
    }
    Ok(t)
}

fn show(rest: &[String]) -> Result<String, Fail> {
    if let Some(x) = rest.get(1) {
        return usage(format!("strategy show takes one file at most: {x}"));
    }
    let file = rest.first().map_or(strategy::PATH, String::as_str);
    // A file named that isn't there is an error (204: it printed its name and nothing).
    if file != strategy::PATH && !std::path::Path::new(file).exists() {
        return usage(format!("strategy show: no file {file}"));
    }
    let f = read_file(file)?;
    let mut t = format!("{file}\n");
    for (key, found) in &f.starts {
        let stale = if found.rules_revision != RULES_REVISION { format!(" STALE (this engine plays {RULES_REVISION}): hh-sim strategy regenerate") } else { String::new() };
        let _ = writeln!(t, "\n[{key}] {}; rules revision {}{stale}; {} run-rollouts, {} s, seeds {:?}", found.start, found.rules_revision, found.evals, found.seconds, found.seeds);
        for (run, s) in &found.runs {
            let _ = writeln!(t, "  run {run}: {}", s.label());
            for x in found.tried.get(run).into_iter().flatten().take(5) {
                let _ = writeln!(t, "    tried: {} -> {}", x.strategy, x.score);
            }
            if let Some(d) = found.did.get(run) {
                let _ = writeln!(t, "    on the search's seeds, {}", d.replace('\n', "\n    "));
            }
        }
        if !found.held_out.is_empty() {
            let _ = writeln!(t, "  held out when stored: {}", found.held_out);
        }
    }
    Ok(t)
}

/// `hh-sim strategy regenerate [KEY ...] [--threads T]`: every start stored in the game's
/// file (or those named) searched again, the career first, each on the seeds and for the
/// runs it was searched on before, and written where the held-out guard lets it (206): a
/// refusal keeps the stored entry and the next start goes on. The one command after a rules
/// change (the checkpoint starts search from the saved checkpoints as they stand:
/// `checkpoints make` first when those are stale too). Of the search's options only
/// `--threads` (205: another would silently win over the stored seeds, runs or axis).
fn regenerate(rest: &[String]) -> Result<String, Fail> {
    let f = read_file(strategy::PATH)?;
    let (mut only, mut threads, mut cold) = (Vec::new(), None, false);
    let mut it = rest.iter();
    while let Some(x) = it.next() {
        match x.as_str() {
            "--threads" => threads = Some(it.next().ok_or_else(|| Fail::Usage("--threads needs a value".into()))?.clone()),
            "--cold" => cold = true,
            o if o.starts_with("--") => return usage(format!("strategy regenerate: {o} is not taken (only --threads and --cold: a start is searched on its stored seeds, runs and axis)")),
            k if f.starts.contains_key(k) => only.push(k.to_string()),
            k => return usage(format!("strategy regenerate: no start [{k}] stored in {}", strategy::PATH)),
        }
    }
    let mut keys: Vec<&String> = f.starts.keys().filter(|k| only.is_empty() || only.contains(k)).collect();
    keys.sort_by_key(|k| (!strategy::is_career(k), *k != strategy::CAREER));
    let mut t = String::new();
    let mut refused = Vec::new();
    let threads_n = threads.as_deref().and_then(|n| n.parse::<usize>().ok()).unwrap_or(THREADS).max(1);
    for key in keys {
        let found = &f.starts[key];
        let start = if strategy::is_career(key) { "new" } else { key.as_str() };
        let first = found.seeds.first().copied().unwrap_or(1);
        // A career is searched for the arc's three runs, and one more where the career
        // found leaves its last run's goal undone on most search seeds (207: `--extend`).
        let runs = if strategy::is_career(key) { 3 } else { 1 };
        // The stored career played on these rules on its search seeds (207): one that no
        // longer ends a run on every seed is searched cold.
        let mut plays = true;
        if strategy::is_career(key) {
            let st = self::start(start, &found.seeds, found.axis)?.states;
            let n = found.runs.keys().next_back().copied().unwrap_or(1).max(runs);
            let (rows, _) = play_careers(&st, &found.runs, n, found.axis, threads_n, false)?;
            // Every run on every seed, the last ending within the cap too.
            plays = rows.iter().all(|r| r.len() == found.seeds.len()) && rows.last().is_some_and(|r| r.iter().all(|x| x.1.days < RUN_CAP));
        }
        let mut args: Vec<String> = [start, "--seeds", &found.seeds.len().max(1).to_string(), "--first-seed", &first.to_string(), "--runs", &runs.to_string(), "--axis", &found.axis.to_string(), "--key", key, "--write"].iter().map(|s| s.to_string()).collect();
        if strategy::is_career(key) {
            args.push("--extend".to_string());
        }
        if let Some(n) = &threads {
            args.extend(["--threads".to_string(), n.clone()]);
        }
        // Warm first (207), from the stored entry; cold when the stored career no longer
        // plays, when `--cold` is given, or when the guard refuses the warm result.
        let mut tries: Vec<bool> = if cold || !plays { vec![false] } else { vec![true, false] };
        if !plays {
            let _ = writeln!(t, "[{key}]: the stored career does not end every run on its search seeds: searched cold");
        }
        while let Some(warm) = tries.first().copied() {
            tries.remove(0);
            let mut a = args.clone();
            if warm {
                a.push("--warm".to_string());
            }
            match search_guarded(&a) {
                Ok((out, None)) => {
                    t.push_str(&out);
                    break;
                }
                Ok((out, Some(why))) => {
                    t.push_str(&out);
                    if tries.is_empty() {
                        refused.push(format!("[{key}]: {why}"));
                    } else {
                        let _ = writeln!(t, "[{key}]: the warm start refused ({why}): the full search");
                    }
                }
                // What was searched and written before the failure is still said.
                Err(Fail::Usage(e) | Fail::Check(e)) => return Err(Fail::Check(format!("{t}[{key}]: {e}"))),
            }
        }
    }
    if t.is_empty() {
        t.push_str("no start stored: search one first (hh-sim strategy search new --write)\n");
    }
    if !refused.is_empty() {
        let _ = writeln!(t, "\nthe held-out guard kept the stored entry for:\n  {}", refused.join("\n  "));
    }
    Ok(t)
}

/// Starts whose stored strategies were searched on another rules revision
/// (`scripts/warning_checks.py`, kind `checkpoints`, checks the same in Python).
fn stale(rest: &[String]) -> Result<String, Fail> {
    if let Some(x) = rest.first() {
        return usage(format!("strategy stale takes no options: {x}"));
    }
    let f = read_file(strategy::PATH)?;
    let mut t = String::new();
    for (key, found) in f.starts.iter().filter(|x| x.1.rules_revision != RULES_REVISION) {
        let _ = writeln!(t, "{key}: searched on rules revision {}, this engine plays {RULES_REVISION}", found.rules_revision);
    }
    Ok(t)
}

/// `--content DIR`: content files of that folder replace the built-in ones for this
/// process (a variant for a read; never the game's).
fn content_variant(rest: &[String]) -> Result<(), Fail> {
    let Some(i) = rest.iter().position(|x| x == "--content") else { return Ok(()) };
    let Some(dir) = rest.get(i + 1) else { return usage("--content needs a folder") };
    let mut files = Vec::new();
    for name in hh_core::content::file_names() {
        let path = format!("{dir}/{name}");
        if std::path::Path::new(&path).exists() {
            files.push((name.to_string(), read(&path)?));
        }
    }
    if files.is_empty() {
        return usage(format!("--content {dir}: no content file there"));
    }
    hh_core::content::set_variant(files).map_err(Fail::Usage)
}

/// `hh-sim strategy search|read|show|stale|regenerate ...`.
pub fn run(rest: &[String]) -> Result<String, Fail> {
    content_variant(rest)?;
    match rest.split_first() {
        Some((c, rest)) if c == "search" => search(rest),
        Some((c, rest)) if c == "read" => read_cmd(rest),
        Some((c, rest)) if c == "show" => show(rest),
        Some((c, rest)) if c == "stale" => stale(rest),
        Some((c, rest)) if c == "regenerate" => regenerate(rest),
        _ => usage("strategy: search, read, show, stale or regenerate"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guard_refuses_fewer_steps_or_a_later_day_and_stores_a_tie() {
        // Runs of 100 days; `done` the career's goals by the run's end.
        let o = |run, done, finished: Option<u64>| Outcome { run, days: 100, done, finished, ..Outcome::default() };
        // Seed 3 misses run 2's goal: behind on run 2 and run 3, its run 3 goal its second.
        let rows: Vec<Rows> = vec![vec![(1, o(1, 1, Some(5))), (2, o(1, 1, Some(6))), (3, o(1, 1, Some(7)))], vec![(1, o(2, 2, Some(9))), (2, o(2, 2, Some(8))), (3, o(2, 1, None))], vec![(1, o(3, 3, Some(30))), (2, o(3, 3, Some(20))), (3, o(3, 2, Some(50)))]];
        let a = Arc::of(&rows, 3);
        assert_eq!((a.levels(), a.steps(&a.levels()), a.day(&a.levels())), (vec![1, 2, 3], vec![3, 2, 2], Some(225)));
        // A run that only pays (no goal on any seed) breaks no arc: the next run's goal counts.
        let paying: Vec<Rows> = vec![vec![(1, o(1, 1, Some(5)))], vec![(1, o(2, 1, None))], vec![(1, o(3, 2, Some(40)))]];
        let p = Arc::of(&paying, 1);
        assert_eq!((p.steps(&p.levels()), p.day(&p.levels())), (vec![1, 1, 1], Some(240)));
        // One seed, three runs: (goals done by each run's end, the run day of its last).
        let arc = |r: [(i64, Option<u64>); 3]| Arc::of(&r.iter().enumerate().map(|(k, x)| vec![(1, o(k as u32 + 1, x.0, x.1))]).collect::<Vec<Rows>>(), 1);
        let stored = arc([(1, Some(5)), (2, Some(9)), (3, Some(40))]);
        assert!(arc([(1, Some(5)), (2, Some(9)), (2, None)]).against(&stored).is_err(), "a level on fewer seeds");
        assert!(arc([(1, Some(5)), (2, Some(9)), (3, Some(41))]).against(&stored).is_err(), "as often, later");
        assert!(arc([(1, Some(5)), (2, Some(9)), (3, Some(40))]).against(&stored).is_ok(), "a tie stores");
        assert!(arc([(1, Some(5)), (3, Some(90)), (3, None)]).against(&stored).is_ok(), "sooner on a level, any day");
    }

    #[test]
    fn a_reseed_changes_every_stream_and_the_dims_come_from_content() {
        let config = hh_core::Config::from_json(include_str!("../../../configs/baseline.json")).expect("baseline");
        let g = Session::new(&config, 7, None).expect("session").state;
        let mut h = g.clone();
        reseed(&mut h, 8);
        assert!(g.rng.iter().all(|(k, s)| serde_json::to_string(s).ok() != serde_json::to_string(&h.rng[k]).ok()));
        let (lines, timing) = dims();
        assert!(lines.len() == 6 && timing.len() == 6 && lines.iter().chain(&timing).all(|x| x.len() >= 2));
    }
}
