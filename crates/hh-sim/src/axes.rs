//! `hh-sim axes`: the committed ideology players (130; on plans, 148), one per axis
//! at each skill, each playing a career until this run's rank on its axis first
//! reaches 5 (quest 1.6 Friends in High Places' bar) or `--runs` runs end.
//!
//! - **skilled**: the generalist committed to the axis (`agents::skilled`:
//!   `generalist:commit=k`; 221), from a new game; `--knobs` are the generalist's.
//! - **medium**: the medium player committed to the axis (`agents::medium`: the skilled
//!   spec less `agents::MEDIUM_KNOBS`), from a new game with Blueprint Archive, Lunar
//!   Cartography and Foundation Grant already completed (`--fresh`: from a new game).
//!
//! Each case prints the run and day rank 5 was first reached, the projects
//! completed by then, and each run's length and best score on the axis as a
//! share of the rank-5 score, with the days 1.5 Supply Line was done (`trade@`), Fund
//! opened (`fund@`) and each project completed that run (`ba@1012`, from the
//! career log), then the global projects done at its end (`[ba lc]`). Cases run
//! in parallel (`--threads`). `--window DAYS` (178) plays each case on from rank 5 to the
//! retirement ending that run (or DAYS) and tables what it made; `--follow` then plays on
//! until the act's capstone completes; `--last-run N` (180, with both) plays to run N's end,
//! the capstone done or not, and tables what it was paid and what run N made.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::content::AXES;
use hh_core::modules::ideology;
use hh_core::scenario::Start;
use hh_core::{Config, Fx, Scenario, Session};

use crate::agents::{self, Player};
use crate::career;
use crate::{load_config, median, usage, Fail, BASELINE, THREADS};

mod tables;
use tables::*;

/// The rank the players race to.
const RANK: i64 = career::LANDMARK_RANK;

/// Quest 1.5 Supply Line, whose completion starts 1.6 Friends in High Places.
const TRADE: &str = "qtrade";

/// A project's initials, for the runs column (`blueprint_archive`: `ba`).
fn short(id: &str) -> String {
    id.split('_').filter_map(|w| w.chars().next()).collect()
}

/// The reference opening (189; Matt, 2026-11-30: the yardstick is a hand-written reference
/// opening): the author on a fixed script (`configs/sim/reference_opening.json`), no
/// projects, Fund, market or construction program.
pub const REFERENCE_SPEC: &str = "author:plan=configs/sim/reference_opening.json,cond=0,fund=0,market=0,construct=0";

/// A run's credits: earned, of them launch pay, and its days.
pub(crate) type Credits = (Fx, Fx, u64);

/// The reference opening played on a fork of `s` from where it stands to the end of the
/// run under way.
fn reference_run(s: &Session, seed: u64) -> Result<Credits, String> {
    let mut agent = agents::build(REFERENCE_SPEC, seed)?;
    let mut f = s.fork();
    let run = f.state.career.run_number;
    let end = f.state.tick.saturating_add(20_000);
    let mut last = (Fx::ZERO, Fx::ZERO, 0);
    while f.state.career.run_number == run && f.state.tick < end {
        let gap = {
            let mut p = Player::new(&mut f);
            agent.act(&mut p);
            agent.next_look(&mut p).max(1)
        };
        for _ in 0..gap {
            if f.state.career.run_number != run || f.state.tick >= end {
                break;
            }
            f.advance(1);
            if f.state.career.run_number == run {
                last = (f.state.run.stats.credits_earned, f.state.run.stats.trade_credits, f.state.run.day);
            }
        }
    }
    Ok(match f.state.career.last_run.as_ref().filter(|r| r.run == run && f.state.career.run_number != run) {
        Some(r) => (r.stats.credits_earned, r.stats.trade_credits, r.days),
        None => last,
    })
}

/// Projects the medium player starts with completed (Matt's ruling, 130).
pub(crate) const MEDIUM_START: &[&str] = &["blueprint_archive", "lunar_cartography", "foundation_grant"];

/// One run of a case: its length and the best this-run score on the axis.
pub(crate) struct Run {
    pub(crate) days: u64,
    pub(crate) best: Fx,
    pub(crate) forced: bool,
    /// Cut short by `--max-ticks` with the run under way (134: such a run was dropped).
    pub(crate) cut: bool,
    /// The day its Fund command was first open at a look.
    fund_day: Option<u64>,
    /// The day quest 1.5 Supply Line was first seen done at a look (Friends in High Places' start).
    trade_day: Option<u64>,
    /// Global projects completed in the career at its end.
    projects: Vec<String>,
    /// Projects completed during the run, each with its day, in order.
    pub(crate) done: Vec<(String, u64)>,
}

/// One case's career.
pub(crate) struct Case {
    axis: &'static str,
    skill: &'static str,
    seed: u64,
    pub(crate) runs: Vec<Run>,
    /// Run and day rank 5 was first reached, and the projects done by then.
    pub(crate) reached: Option<(u32, u64, Vec<String>)>,
    /// How many runs `runs` held once rank 5 was reached (the reaching run last).
    pub(crate) reached_run: usize,
    /// What the run made after rank 5 (`--window`, 178), when measured.
    pub(crate) window: Option<Window>,
    /// When the act's capstone completed (`--follow`, 178): run, run day, career tick.
    pub(crate) capstone_at: Option<(u32, u64, u64)>,
    /// What the capstone had been paid of each cost at the case's end (its costs once
    /// completed; 180: the walls a run-3 read reports).
    pub(crate) capstone_paid: BTreeMap<String, Fx>,
    /// `--last-run N` (180): what run N produced, by resource, and its days, once it ended.
    pub(crate) last_made: Option<(BTreeMap<String, Fx>, u64)>,
    /// `--last-run N` (183): run N's credits earned, and of them launch pay.
    pub(crate) last_credits: Option<(Fx, Fx)>,
    /// `--last-run N` (186): the most of each building owned at once in run N.
    pub(crate) last_peak: BTreeMap<String, u32>,
    /// Each finished run's credits, by run number (189).
    pub(crate) run_credits: BTreeMap<u32, Credits>,
    /// `--reference` (189): the reference opening's credits from the same start, by run.
    pub(crate) reference: BTreeMap<u32, Credits>,
    wall_s: f64,
}

/// The capstone's paid amounts now, each at most its cost ([`Case::capstone_paid`]).
fn capstone_paid(g: &hh_core::state::GameState) -> BTreeMap<String, Fx> {
    let Some(p) = hh_core::content::content().project(capstone_id()) else { return BTreeMap::new() };
    let done = hh_core::modules::projects::completed(g, &p.id);
    let progress = hh_core::modules::projects::progress(g, p);
    p.costs
        .iter()
        .map(|(r, c)| {
            (r.clone(), if done { *c } else { progress.and_then(|m| m.get(r)).copied().unwrap_or(Fx::ZERO).min(*c) })
        })
        .collect()
}

/// What a case's run made from rank 5 (1.5 done, 1.6 open) to the retirement that ends
/// that run (178: the skilled economy the Telescope is sized from), or to its cap.
#[derive(Debug, Clone, Default)]
pub(crate) struct Window {
    /// Run day the window began (rank 5 reached).
    pub(crate) start_day: u64,
    pub(crate) days: u64,
    /// Produced in the window, by resource (the run's `produced`, before caps).
    pub(crate) made: BTreeMap<String, Fx>,
    /// Days into the window the act's capstone completed, if it did within it.
    pub(crate) capstone: Option<u64>,
    /// How it ended: `retired`, `forced`, `cap` (the window's day cap) or `cut` (`--max-ticks`).
    pub(crate) end: &'static str,
}

/// The act capstone a window watches (177's `CAPSTONES`, the Telescope).
fn capstone_id() -> &'static str {
    agents::author::CAPSTONES[0].0
}

/// The run-1 projects of the ruling (docs/rulings/sim.md, *Projects in skilled run 1*).
const RULING: [&str; 2] = ["blueprint_archive", "lunar_cartography"];

/// The agent spec of a skill on an axis (`k` its `commit` knob value): the skilled or
/// the medium player committed to the axis (`--knobs`: more of its knobs).
fn spec(skill: &str, k: usize, knobs: Option<&str>) -> String {
    let base = match skill {
        "skilled" => crate::agents::skilled(Some(k)),
        _ => crate::agents::medium(Some(k)),
    };
    format!("{base}{}", knobs.map_or(String::new(), |x| format!(",{x}")))
}

pub(crate) fn medium_start() -> Scenario {
    Scenario {
        name: "medium start".into(),
        description: "Blueprint Archive, Lunar Cartography and Foundation Grant completed".into(),
        start: Start { projects: MEDIUM_START.iter().map(|s| s.to_string()).collect(), ..Default::default() },
    }
}

/// A case's watch over [`career::drive`]: each run's length, best score and
/// days, until rank 5 is reached or `max_runs` runs end.
struct Race {
    axis: &'static str,
    fund: String,
    max_runs: u32,
    case: Case,
    best: Fx,
    last_day: u64,
    fund_day: Option<u64>,
    trade_day: Option<u64>,
    /// Supply Line was seen done in an earlier run: the day is its run's only (165: every
    /// later run printed trade@<its first day>).
    trade_seen: bool,
    /// The career log's length when the run began: its `project` entries
    /// since are the run's completions (run numbers restart at a timeline's end).
    from: usize,
    /// Measure the window after rank 5 (178), for at most this many days.
    window_cap: Option<u64>,
    /// After the window, play on until the capstone completes (`--follow`, 178).
    follow: bool,
    /// A window closed at its cap with the rank-5 run still under way (`--follow`).
    rest_of_reached: bool,
    /// The window under way: the run's `produced` at its start and at the last day.
    win: Option<(Window, Made, Made)>,
    /// Stop once this run ends (`--last-run`: the last run whose window is read).
    last_run: Option<u32>,
    /// [`Read::reference`].
    reference: bool,
}

/// A run's `produced`, by resource.
type Made = BTreeMap<String, Fx>;

fn produced(s: &Session) -> Made {
    s.state.run.stats.produced.clone()
}

impl Race {
    /// Ends the run in `case.runs`: the career's global projects done now
    /// (they outlive the run's end) and the run's completions.
    fn end_run(&mut self, s: &Session, forced: bool) {
        let v = s.rules.view(&s.state);
        let projects =
            v.projects.iter().filter(|x| x.completed && x.scope != "run").map(|x| x.id.to_string()).collect();
        let log = &s.state.career.log;
        let done = log[self.from..].iter().filter(|e| e.kind == "project").map(|e| (e.id.clone(), e.day)).collect();
        self.from = log.len();
        let (fund_day, trade_day) = (self.fund_day.take(), self.trade_day.take());
        self.case.runs.push(Run {
            days: self.last_day,
            best: self.best,
            forced,
            cut: false,
            fund_day,
            trade_day,
            projects,
            done,
        });
        self.best = Fx::ZERO;
    }

    /// Notes the run that just ended (189): its credits, from the career's last-run record.
    fn note_run(&mut self, s: &Session) {
        if let Some(r) = &s.state.career.last_run {
            self.case.run_credits.insert(r.run, (r.stats.credits_earned, r.stats.trade_credits, r.days));
        }
    }

    /// `--reference` (189): at the start of run 1 and of `--last-run`'s run, the reference
    /// opening plays that run on a fork.
    fn reference(&mut self, s: &Session) -> Result<(), String> {
        let run = s.state.career.run_number;
        if self.reference && (run == 1 || Some(run) == self.last_run) && !self.case.reference.contains_key(&run) {
            let r = reference_run(s, self.case.seed)?;
            self.case.reference.insert(run, r);
        }
        Ok(())
    }

    /// Ends the rank-5 run's remainder without a run row (it was pushed at rank 5).
    fn skip_run(&mut self, s: &Session) {
        self.rest_of_reached = false;
        self.best = Fx::ZERO;
        self.from = s.state.career.log.len();
        self.fund_day = None;
        self.trade_day = None;
    }

    /// Ends the window under way: what the run made from its start to the last day seen.
    fn close_window(&mut self, end: &'static str) {
        if let Some((mut w, start, last)) = self.win.take() {
            w.days = self.last_day.saturating_sub(w.start_day);
            w.made = last.iter().map(|(k, x)| (k.clone(), *x - start.get(k).copied().unwrap_or(Fx::ZERO))).collect();
            w.end = end;
            self.case.window = Some(w);
        }
    }
}

impl career::Watch for Race {
    fn before(&mut self, p: &mut Player) {
        // The rank-5 run's remainder (a window, `--follow`) is not a run of its own.
        if self.win.is_some() || self.rest_of_reached {
            return;
        }
        if self.fund_day.is_none() && agents::command_unlocked(p.view(), &self.fund) {
            self.fund_day = Some(p.view().day);
        }
        if !self.trade_seen && p.state().career.completed_quests.contains(TRADE) {
            self.trade_day = Some(p.view().day);
            self.trade_seen = true;
        }
    }

    /// A retirement the agent chose.
    fn retired(&mut self, p: &mut Player) {
        self.note_run(p.session());
        if let Err(e) = self.reference(p.session()) {
            eprintln!("axes: reference opening: {e}");
        }
        if self.win.is_some() {
            self.close_window("retired");
            self.from = p.session().state.career.log.len();
            return;
        }
        if self.rest_of_reached {
            self.skip_run(p.session());
            return;
        }
        self.end_run(p.session(), false);
    }

    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        let run = s.state.career.run_number;
        s.advance(1);
        let g = &s.state;
        if Some(g.career.run_number) == self.last_run {
            for (id, h) in &g.run.buildings {
                let peak = self.case.last_peak.entry(id.clone()).or_insert(0);
                *peak = (*peak).max(h.owned);
            }
        }
        if self.follow && self.case.capstone_at.is_none() && hh_core::modules::projects::completed(g, capstone_id()) {
            // The Telescope ends Act 1's run the tick it completes (288): then it was the run
            // just closed, on its last day.
            let ended = (g.career.run_number != run).then(|| crate::milestones::last_retirement(g)).flatten();
            self.case.capstone_at = Some(match ended {
                Some(e) => (run, e.day, g.tick),
                None => (g.career.run_number, g.run.day, g.tick),
            });
        }
        if g.career.run_number != run {
            self.note_run(s);
            self.reference(s)?;
            let g = &s.state;
            // The run ended (chosen, forced, or Act 1's end): `retirements` rose either way.
            let last = crate::milestones::last_retirement(g);
            let kind = last.map(|e| e.kind.as_str());
            let forced = kind.is_some_and(|k| k != "retired");
            if let Some((w, _, _)) = &mut self.win {
                if w.capstone.is_none() && hh_core::modules::projects::completed(g, capstone_id()) {
                    w.capstone = last.map(|e| e.day.saturating_sub(w.start_day));
                }
            }
            if self.win.is_some() {
                self.close_window(match kind {
                    Some("act1_end") => "act1_end",
                    _ if forced => "forced",
                    _ => "retired",
                });
                self.from = s.state.career.log.len();
                return Ok(());
            }
            if self.rest_of_reached {
                self.skip_run(s);
                return Ok(());
            }
            self.end_run(s, forced);
            return Ok(());
        }
        self.last_day = g.run.day;
        if let Some((w, _, last)) = &mut self.win {
            *last = produced(s);
            if w.capstone.is_none() && hh_core::modules::projects::completed(&s.state, capstone_id()) {
                w.capstone = Some(self.last_day.saturating_sub(w.start_day));
            }
            if self.window_cap.is_some_and(|cap| self.last_day.saturating_sub(w.start_day) >= cap) {
                self.close_window("cap");
                // The run plays on (`--follow`): its end is not another run's.
                self.rest_of_reached = true;
            }
            return Ok(());
        }
        self.best = self.best.max(ideology::score(g, self.axis));
        if self.case.reached.is_none() && ideology::rank(&s.rules, g, self.axis) >= RANK {
            let v = s.rules.view(g);
            let done: Vec<String> =
                v.projects.iter().filter(|p| p.completed && p.scope != "run").map(|p| p.id.to_string()).collect();
            self.case.reached = Some((g.career.run_number, g.run.day, done));
            self.end_run(s, false);
            self.case.reached_run = self.case.runs.len();
            if self.window_cap.is_some() {
                let now = produced(s);
                let w = Window { start_day: self.last_day, ..Window::default() };
                self.win = Some((w, now.clone(), now));
            }
        }
        Ok(())
    }

    fn done(&self, s: &Session) -> bool {
        // `--last-run` (180): that run plays to its end, the capstone done or not, so its
        // whole output is read; a case short of rank 5 by `max_runs` stops there.
        if let Some(n) = self.last_run {
            return s.state.career.run_number > n
                || (self.case.reached.is_none() && self.case.runs.len() as u32 >= self.max_runs);
        }
        let followed = !self.follow || self.case.capstone_at.is_some();
        let reached =
            self.case.reached.is_some() && (self.window_cap.is_none() || (self.case.window.is_some() && followed));
        reached || (self.case.reached.is_none() && self.case.runs.len() as u32 >= self.max_runs)
    }
}

/// How a case is played and read: [`play_agent`]'s options.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Read {
    /// A case short of rank 5 stops after this many runs.
    pub max_runs: u32,
    pub max_ticks: u64,
    /// `--fresh`: a medium case from a new game, else from the medium start.
    pub fresh: bool,
    /// `--window DAYS` (178): after rank 5, play on to the run's retirement (or DAYS)
    /// and report what it made.
    pub window: Option<u64>,
    /// `--follow` (178): with `--window`, play on until the capstone completes.
    pub follow: bool,
    /// `--last-run N` (180): stop once run N ends, the run whose window is read (since 288
    /// Act 1 is run 1).
    pub last_run: Option<u32>,
    /// `--reference` (189): each case also plays the reference opening from the start of
    /// run 1 and of `--last-run`'s run.
    pub reference: bool,
}

/// Who plays a case (`hh-sim axes`'s `--knobs`) and how it is read.
#[derive(Debug, Clone, Default)]
struct Way {
    /// `--knobs` (189): more knobs for the player (the generalist's, `generalist::KNOBS`).
    knobs: Option<String>,
    read: Read,
}

fn play(
    config: &Config,
    axis: &'static str,
    k: usize,
    skill: &'static str,
    seed: u64,
    way: &Way,
) -> Result<Case, String> {
    let mut agent = agents::build(&spec(skill, k, way.knobs.as_deref()), seed)?;
    play_agent(config, axis, skill, seed, agent.as_mut(), way.read)
}

/// One case played by `agent` (a roster spec), as `read` says.
pub(crate) fn play_agent(
    config: &Config,
    axis: &'static str,
    skill: &'static str,
    seed: u64,
    agent: &mut dyn agents::Agent,
    read: Read,
) -> Result<Case, String> {
    let Read { max_runs, max_ticks, fresh, window, follow, last_run, reference } = read;
    // No clock in wasm (std's `Instant` panics there).
    #[cfg(not(target_arch = "wasm32"))]
    let start = std::time::Instant::now();
    let scenario = (skill == "medium" && !fresh).then(medium_start);
    let mut s = Session::new(config, seed, scenario.as_ref())?;
    let case = Case {
        axis,
        skill,
        seed,
        runs: Vec::new(),
        reached: None,
        reached_run: 0,
        window: None,
        capstone_at: None,
        capstone_paid: BTreeMap::new(),
        last_made: None,
        last_credits: None,
        last_peak: BTreeMap::new(),
        run_credits: BTreeMap::new(),
        reference: BTreeMap::new(),
        wall_s: 0.0,
    };
    let from = s.state.career.log.len();
    let mut race = Race {
        axis,
        fund: format!("fund_{axis}"),
        max_runs,
        case,
        best: Fx::ZERO,
        last_day: 0,
        fund_day: None,
        trade_day: None,
        trade_seen: false,
        from,
        window_cap: window,
        follow: window.is_some() && follow,
        rest_of_reached: false,
        win: None,
        last_run,
        reference,
    };
    race.reference(&s)?;
    career::drive(&mut s, agent, max_ticks, &mut race)?;
    if race.win.is_some() {
        race.close_window("cut");
    } else if !career::Watch::done(&race, &s) && race.last_day > 0 && !race.rest_of_reached {
        race.end_run(&s, false);
        if let Some(r) = race.case.runs.last_mut() {
            r.cut = true;
        }
    }
    race.case.capstone_paid = capstone_paid(&s.state);
    let last = s.state.career.last_run.as_ref().filter(|r| Some(r.run) == last_run);
    race.case.last_made = last.map(|r| (r.stats.produced.clone(), r.days));
    race.case.last_credits = last.map(|r| (r.stats.credits_earned, r.stats.trade_credits));
    #[cfg(not(target_arch = "wasm32"))]
    {
        race.case.wall_s = start.elapsed().as_secs_f64();
    }
    Ok(race.case)
}

/// `hh-sim axes [--seeds N] [--first-seed S] [--skills a,b] [--axes a,b]
/// [--runs N] [--max-ticks N] [--config F] [--set module.key=value]...
/// [--threads T] [--fresh] [--window DAYS [--follow]] [--last-run N]
/// [--reference] [--knobs k=v,...]`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seeds, mut first, mut threads) = (1u64, 1u64, THREADS);
    let mut skills: Vec<String> = vec!["skilled".into(), "medium".into()];
    let mut axes: Vec<String> = AXES.iter().map(|a| a.to_string()).collect();
    let mut config = BASELINE.to_string();
    let mut set: Vec<String> = Vec::new();
    let mut way = Way { read: Read { max_runs: 3, max_ticks: 40_000, ..Read::default() }, ..Way::default() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: {s} is not a number")));
        match a.as_str() {
            "--seeds" => seeds = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--runs" => way.read.max_runs = num(val()?)? as u32,
            "--max-ticks" => way.read.max_ticks = num(val()?)?,
            "--threads" => threads = num(val()?)?.max(1) as usize,
            "--skills" => skills = crate::list(&val()?),
            "--axes" => axes = crate::list(&val()?),
            "--config" => config = val()?,
            "--set" => set.push(val()?),
            "--fresh" => way.read.fresh = true,
            "--window" => way.read.window = Some(num(val()?)?),
            "--follow" => way.read.follow = true,
            "--last-run" => way.read.last_run = Some(num(val()?)? as u32),
            "--reference" => way.read.reference = true,
            "--knobs" => way.knobs = Some(val()?),
            other => return usage(format!("axes: unknown option {other:?}")),
        }
    }
    let read = way.read;
    if read.last_run.is_some() && !read.follow {
        return usage(
            "axes: --last-run plays rank 5's run out, then later runs: it needs --window DAYS --follow".to_string(),
        );
    }
    if read.follow && read.window.is_none() {
        return usage("axes: --follow plays on after --window's: it needs --window DAYS".to_string());
    }
    let base = load_config(&config)?;
    let config = crate::experiment::apply_set(&base, &set).map_err(Fail::Usage)?;
    let mut jobs: Vec<(&'static str, usize, &'static str, u64)> = Vec::new();
    for sk in &skills {
        let skill: &'static str = match sk.as_str() {
            "skilled" => "skilled",
            "medium" => "medium",
            other => return usage(format!("axes: unknown skill {other:?} (skilled, medium)")),
        };
        for ax in &axes {
            let Some(k) = AXES.iter().position(|a| a == ax) else {
                return usage(format!("axes: unknown axis {ax:?} ({})", AXES.join(", ")));
            };
            for seed in first..first + seeds {
                jobs.push((AXES[k], k + 1, skill, seed));
            }
        }
    }
    let results = crate::pool::par_map(jobs.len(), threads, |i| {
        let (axis, k, skill, seed) = jobs[i];
        play(&config, axis, k, skill, seed, &way)
    });
    let bar = ideology::score_for_rank(&hh_core::Rules::new(&config).map_err(Fail::Usage)?, RANK);
    let mut out = String::new();
    let _ = writeln!(out, "{} (config {}), rank {RANK} at score {bar}; runs: days (best score as % of rank {RANK}, f forced, c cut by --max-ticks; x@day: done that day)", config.name, config.hash());
    if read.fresh {
        let _ = writeln!(out, "medium from a new game");
    }
    let _ = writeln!(out, "players: skilled: the generalist (agents::skilled); medium: the same less what medium does not know to do (agents::MEDIUM_KNOBS)");
    let _ = writeln!(out, "| Skill | Axis | Seed | Reached | Runs | Projects done by then | Wall s |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|");
    let cases: Vec<Case> = results.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
    for c in &cases {
        let reached = c.reached.as_ref().map_or("no".to_string(), |(run, day, _)| format!("run {run} day {day}"));
        let runs: Vec<String> = c
            .runs
            .iter()
            .map(|r| {
                let pct = if bar > Fx::ZERO { (r.best.mul_int(100) / bar).floor_int() } else { 0 };
                let fd = r.fund_day.map_or(String::new(), |d| format!(" fund@{d}"));
                let td = r.trade_day.map_or(String::new(), |d| format!(" trade@{d}"));
                let at: String = r.done.iter().map(|(id, d)| format!(" {}@{d}", short(id))).collect();
                let fd =
                    format!("{td}{fd}{at} [{}]", r.projects.iter().map(|x| short(x)).collect::<Vec<_>>().join(" "));
                format!(
                    "{}{} ({pct}%{fd})",
                    r.days,
                    if r.forced {
                        "f"
                    } else if r.cut {
                        "c"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        let projects = c.reached.as_ref().map_or("-".to_string(), |(_, _, p)| p.join(", "));
        let _ = writeln!(
            out,
            "| {} | {} | {} | {reached} | {} | {projects} | {:.0} |",
            c.skill,
            c.axis,
            c.seed,
            runs.join(", "),
            c.wall_s
        );
    }
    if read.window.is_some() {
        out.push_str(&windows(&cases));
    }
    if let Some(n) = read.last_run {
        out.push_str(&last_run_output(&cases, n));
    }
    if read.reference {
        out.push_str(&reference_bars(&cases, read.last_run));
    }
    out.push_str(&parity(&cases, bar, read.fresh));
    Ok(out)
}
