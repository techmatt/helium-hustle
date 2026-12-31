//! Playing a strategy: one run of the expert to its end, as the objective reads it
//! ([`Outcome`]), and a saved game reseeded for another future.

use super::*;

/// The longest a run is played (days): past any run boredom allows.
pub(super) const RUN_CAP: u64 = 20_000;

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
    pub(super) fn key(&self) -> RunScore {
        RunScore {
            done: self.done,
            days: self.finished.map_or(0, |d| 1_000_000 - d as i64),
            least: self.least,
            progress: self.progress,
            kept: self.kept,
            credits: self.credits,
        }
    }

    pub fn paid_sum(&self) -> i64 {
        self.paid.values().sum()
    }
}

/// A run's score ([`Outcome::key`]), summed over the search seeds; compared field by field
/// in this order (higher is better).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct RunScore {
    pub(super) done: i64,
    /// 1,000,000 less the day the last goal finished (0: none did).
    pub(super) days: i64,
    pub(super) least: i64,
    pub(super) progress: i64,
    pub(super) kept: i64,
    pub(super) credits: i64,
}

impl std::ops::Add for RunScore {
    type Output = RunScore;
    fn add(self, b: RunScore) -> RunScore {
        RunScore {
            done: self.done + b.done,
            days: self.days + b.days,
            least: self.least + b.least,
            progress: self.progress + b.progress,
            kept: self.kept + b.kept,
            credits: self.credits + b.credits,
        }
    }
}

/// Gives a saved game a new future: its seed is `seed` from now on, and every later draw is made
/// from it (`hh_core::rng`). What the save already holds stays: the run's swings, the scouts here.
pub fn reseed(g: &mut GameState, seed: u64) {
    g.seed = seed;
}

/// Plays the run under way in `state` to its end with the expert on `runs`.
/// Returns the outcome and the state the next run starts from. `trace`: the player's
/// note at each look that bought or researched something.
pub fn play(
    state: &GameState,
    runs: &BTreeMap<u32, Strategy>,
    commit: Option<usize>,
    trace: Option<&mut String>,
) -> Result<(Outcome, GameState), String> {
    let mut a = agents::expert_with(commit, runs.clone())?;
    play_agent(state, &mut a, trace)
}

pub(super) fn play_agent(
    state: &GameState,
    a: &mut dyn Agent,
    mut trace: Option<&mut String>,
) -> Result<(Outcome, GameState), String> {
    let mut s = Session::resume(state.clone())?;
    let run = s.state.career.run_number;
    let end = s.state.tick.saturating_add(RUN_CAP);
    let mut last = (s.state.run.stats.credits_earned, s.state.run.day);
    // Credits the run had earned before this start (a mid-run checkpoint's).
    let before = s.state.run.stats.credits_earned;
    let mut seen = (0u32, 0u32);
    // The run's best ideology score on any axis a Fund command names (a retirement
    // sheds it, so it is read as the run plays).
    let axes: Vec<&str> = content()
        .commands
        .iter()
        .filter_map(|x| if let Some(CommandEffect::Fund { axis }) = &x.effect { Some(axis.as_str()) } else { None })
        .collect();
    let score_now =
        |g: &GameState| axes.iter().map(|a| hh_core::modules::ideology::score(g, a)).max().unwrap_or(Fx::ZERO);
    let mut best_score = score_now(&s.state);
    let goals = |g: &GameState| {
        let c = content();
        c.events.iter().filter(|e| e.is_chain() && g.career.completed_quests.contains(&e.id)).count()
            + c.projects.iter().filter(|x| hh_core::modules::projects::completed(g, &x.id)).count()
    };
    let mut done_now = goals(&s.state);
    let mut finished = None;
    // The run's goal project: the quest's at the start (a goal done in the run moves the
    // quest on).
    let goal_at_start: Option<String> = hh_core::modules::events::active_quest(&s.state).and_then(|e| {
        if let Condition::ProjectCompleted { project } = &e.condition {
            Some(project.clone())
        } else {
            None
        }
    });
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
        let parts: Vec<i64> = p
            .costs
            .iter()
            .map(|(res, cost)| {
                if *cost > Fx::ZERO {
                    (p.progress.get(res).copied().unwrap_or(Fx::ZERO).mul_int(1000) / *cost).floor_int().clamp(0, 1000)
                } else {
                    1000
                }
            })
            .collect();
        let paid = p
            .costs
            .keys()
            .map(|res| (res.clone(), p.progress.get(res).copied().unwrap_or(Fx::ZERO).floor_int()))
            .collect();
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
    let out = Outcome {
        run,
        days,
        forced,
        done: done as i64,
        finished,
        progress,
        least,
        kept: kept as i64,
        credits: credits.floor_int(),
        paid,
        research,
        built,
        filled,
    };
    Ok((out, s.state))
}
