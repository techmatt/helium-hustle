//! `hh-sim axes`: the committed ideology players (130; on plans, 148), one per axis
//! at each skill, each playing a career until this run's rank on its axis first
//! reaches 5 (quest 1.5 Friends in High Places' bar) or `--runs` runs end.
//!
//! - **skilled**: the oracle (quests profile) on the axis's searched plan
//!   (`oracle:profile=4,commit=k,plan=axis_<axis>_skilled`), from a new game.
//! - **medium**: the author on the axis's coarse plan
//!   (`author:commit=k,plan=axis_<axis>_medium`), from a new game with Blueprint
//!   Archive, Lunar Cartography and Foundation Grant already completed (`--fresh`: from a
//!   new game, as the plans are searched since 170; `--fresh --handoff`: 165's stopgap,
//!   the medium plan committed to the axis until those projects are done, then the axis plan).
//! - `--fixed`: 130's committed players (the oracle's strategy table, 131's rule).
//!
//! Each case prints the run and day rank 5 was first reached, the projects
//! completed by then, and each run's length and best score on the axis as a
//! share of the rank-5 score, with the days 1.4 Supply Line was done (`trade@`), Fund
//! opened (`fund@`) and each project completed that run (`ba@1012`, from the
//! career log), then the global projects done at its end (`[ba lc]`). Cases run
//! in parallel (`--threads`). `--window DAYS` (178) plays each case on from rank 5 to the
//! retirement ending that run (or DAYS) and tables what it made; `--follow` then plays on
//! until the act's capstone completes; `--last-run N` (180, with both) plays to run N's end,
//! the capstone done or not, and tables what it was paid and what run N made (the skilled
//! search's economy, run 3's).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::content::AXES;
use hh_core::modules::ideology;
use hh_core::scenario::Start;
use hh_core::{Config, Fx, Scenario, Session};

use crate::agents::{self, Player};
use crate::career;
use crate::{load_config, load_milestones, usage, Fail, BASELINE, MILESTONES, THREADS};

/// The rank the players race to (mirrors content/events.json 1.5 Friends in High Places'
/// `ideology_rank_any` 5).
const RANK: i64 = 5;

/// Quest 1.4 Supply Line, whose completion starts 1.5 Friends in High Places.
const TRADE: &str = "qtrade";

/// A project's initials, for the runs column (`blueprint_archive`: `ba`).
fn short(id: &str) -> String {
    id.split('_').filter_map(|w| w.chars().next()).collect()
}

/// `--knobs` (189): more knobs for the `econ` skill's player.
static ECON_KNOBS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// `--reference` (189): each case also plays the reference opening from the start of run
/// 1 and of `--last-run`'s run.
static REFERENCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The reference opening (189; Matt, 2026-11-30: the yardstick is a hand-written reference
/// opening): the author on a fixed script (`configs/sim/reference_opening.json`), no
/// projects, Fund, market or construction program.
pub const REFERENCE_SPEC: &str = "author:plan=configs/sim/reference_opening.json,cond=0,fund=0,market=0,construct=0";

/// The `econ` skill's plan (189): the three-run arc with no build order or research, any axis.
pub const ECON_PLAN: &str = "configs/sim/plans/econ_arc.json";

/// A run's credits: earned, of them launch pay, and its days.
pub(crate) type Credits = (Fx, Fx, u64);

/// The reference opening played on a fork of `s` from where it stands to the end of the
/// run under way.
fn reference_run(s: &Session, seed: u64) -> Result<Credits, String> {
    let ms = load_milestones(MILESTONES).map_err(|e| format!("{e:?}"))?;
    let mut agent = agents::build(REFERENCE_SPEC, seed, &ms)?;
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
    /// The day quest 1.4 Supply Line was first seen done at a look (Friends in High Places' start).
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
    /// The capstone's unpaid share at the case's end, in thousandths of each cost, summed
    /// over its costs (180: the search's gradient toward a Telescope not yet finished).
    pub(crate) capstone_left: i64,
    /// What the capstone had been paid of each cost at the case's end (its costs once
    /// completed; 180: the walls a run-3 read reports).
    pub(crate) capstone_paid: BTreeMap<String, Fx>,
    /// `--last-run N` (180): what run N produced, by resource, and its days, once it ended.
    pub(crate) last_made: Option<(BTreeMap<String, Fx>, u64)>,
    /// `--last-run N` (183): run N's credits earned, and of them launch pay.
    pub(crate) last_credits: Option<(Fx, Fx)>,
    /// `--last-run N` (186): the most of each building owned at once in run N.
    pub(crate) last_peak: BTreeMap<String, u32>,
    /// `--bank` (183): the capstone's paid progress, banked each day so it never completes
    /// (the arc search's 100,000-a-cost Telescope), by resource.
    pub(crate) bank: Option<BTreeMap<String, Fx>>,
    /// Each finished run's credits, by run number (189).
    pub(crate) run_credits: BTreeMap<u32, Credits>,
    /// `--reference` (189): the reference opening's credits from the same start, by run.
    pub(crate) reference: BTreeMap<u32, Credits>,
    wall_s: f64,
}

/// The capstone's paid amounts now, each at most its cost ([`Case::capstone_paid`]), and
/// its unpaid share ([`Case::capstone_left`]: 0 once completed).
fn capstone_paid(g: &hh_core::state::GameState) -> (BTreeMap<String, Fx>, i64) {
    let Some(p) = hh_core::content::content().project(capstone_id()) else { return (BTreeMap::new(), 0) };
    let done = hh_core::modules::projects::completed(g, &p.id);
    let progress = hh_core::modules::projects::progress(g, p);
    let paid: BTreeMap<String, Fx> =
        p.costs.iter().map(|(r, c)| (r.clone(), if done { *c } else { progress.and_then(|m| m.get(r)).copied().unwrap_or(Fx::ZERO).min(*c) })).collect();
    let left = p.costs.iter().filter(|(_, c)| **c > Fx::ZERO).map(|(r, c)| ((*c - paid[r]).mul_int(1000) / *c).floor_int()).sum();
    (paid, left)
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

/// The plan-file name of an axis's plan at a skill (148): `axis_humanist_skilled`.
pub(crate) fn plan_name(axis: &str, skill: &str) -> String {
    format!("axis_{axis}_{skill}")
}

/// The agent spec of a skill on an axis (`k` its `commit` knob value): the tier's
/// player on the axis's searched plan (148; `--fixed`: 130's committed players, the
/// oracle's strategy table and 131's hard-wired run-1 rule).
fn spec(skill: &str, axis: &str, k: usize, fixed: bool) -> String {
    let plan = if fixed { String::new() } else { format!(",plan={}", plan_name(axis, skill)) };
    match skill {
        "skilled" => format!("oracle:profile=4,commit={k}{plan}"),
        // The planner (188) plays no plan: its axis is a knob.
        "planner" => format!("planner:axis={k}"),
        // The planner under the author (189): the author on the axis's arc plan, what it
        // builds and researches the planner's (`--knobs`: more of its knobs).
        "econ" => format!("author:econ=1,cond=0,commit={k},plan={ECON_PLAN}{}", ECON_KNOBS.get().map_or(String::new(), |x| format!(",{x}"))),
        _ => format!("author:commit={k}{plan}"),
    }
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
    /// Stop once this run ends (180: the skilled search's three-run arc).
    last_run: Option<u32>,
}

/// Moves the capstone's paid progress into `bank` (183, `--bank`): it never completes, as
/// at a cost no run pays (the arc search's 100,000 a cost), and what was paid is counted.
fn bank_capstone(g: &mut hh_core::state::GameState, bank: &mut BTreeMap<String, Fx>) {
    if let Some(m) = g.career.projects.progress.get_mut(capstone_id()) {
        for (r, x) in m.iter_mut() {
            if *x > Fx::ZERO {
                *bank.entry(r.clone()).or_insert(Fx::ZERO) += *x;
                *x = Fx::ZERO;
            }
        }
    }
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
        let projects = v.projects.iter().filter(|x| x.completed && x.scope != "run").map(|x| x.id.to_string()).collect();
        let log = &s.state.career.log;
        let done = log[self.from..].iter().filter(|e| e.kind == "project").map(|e| (e.id.clone(), e.day)).collect();
        self.from = log.len();
        let (fund_day, trade_day) = (self.fund_day.take(), self.trade_day.take());
        self.case.runs.push(Run { days: self.last_day, best: self.best, forced, cut: false, fund_day, trade_day, projects, done });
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
        if REFERENCE.load(std::sync::atomic::Ordering::Relaxed) && (run == 1 || Some(run) == self.last_run) && !self.case.reference.contains_key(&run) {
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
        if let Some(bank) = &mut self.case.bank {
            bank_capstone(&mut s.state, bank);
        }
        let g = &s.state;
        if Some(g.career.run_number) == self.last_run {
            for (id, h) in &g.run.buildings {
                let peak = self.case.last_peak.entry(id.clone()).or_insert(0);
                *peak = (*peak).max(h.owned);
            }
        }
        if self.follow && self.case.capstone_at.is_none() && hh_core::modules::projects::completed(g, capstone_id()) {
            self.case.capstone_at = Some((g.career.run_number, g.run.day, g.tick));
        }
        if g.career.run_number != run {
            self.note_run(s);
            self.reference(s)?;
            let g = &s.state;
            // The run ended (chosen or forced): `retirements` rose either way.
            let forced = crate::milestones::last_retirement(g).is_some_and(|e| e.kind == "forced_retirement");
            if self.win.is_some() {
                self.close_window(if forced { "forced" } else { "retired" });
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
            let done: Vec<String> = v.projects.iter().filter(|p| p.completed && p.scope != "run").map(|p| p.id.to_string()).collect();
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
            return s.state.career.run_number > n || (self.case.reached.is_none() && self.case.runs.len() as u32 >= self.max_runs);
        }
        let followed = !self.follow || self.case.capstone_at.is_some();
        let reached = self.case.reached.is_some() && (self.window_cap.is_none() || (self.case.window.is_some() && followed));
        reached || (self.case.reached.is_none() && self.case.runs.len() as u32 >= self.max_runs)
    }
}

/// How a case starts and who plays it (`hh-sim axes`'s `--fixed`, `--fresh`, `--handoff`).
#[derive(Debug, Clone, Copy, Default)]
struct Way {
    fixed: bool,
    fresh: bool,
    handoff: bool,
    /// `--window DAYS` (178): after rank 5, play on to the run's retirement (or DAYS)
    /// and report what it made.
    window: Option<u64>,
    /// `--follow` (178): with `--window`, play on until the capstone completes.
    follow: bool,
    /// `--last-run N` (180): stop once run N ends (the three-run arc: run 3).
    last_run: Option<u32>,
    /// `--bank` (183): the capstone never completes, its paid progress banked each day.
    bank: bool,
}

#[allow(clippy::too_many_arguments)]
fn play(config: &Config, axis: &'static str, k: usize, skill: &'static str, seed: u64, max_runs: u32, max_ticks: u64, way: Way) -> Result<Case, String> {
    let ms = load_milestones(MILESTONES).map_err(|e| format!("{e:?}"))?;
    let mut agent = agents::build(&spec(skill, axis, k, way.fixed), seed, &ms)?;
    if way.handoff && skill == "medium" {
        let before = agents::build(&format!("author:commit={k},plan=medium"), seed, &ms)?;
        let mut h = Handoff { before: Some(before), after: agent };
        return play_agent(config, axis, skill, seed, max_runs, max_ticks, &mut h, way.fresh, way.window.map(|w| (w, way.follow)), way.last_run, way.bank);
    }
    play_agent(config, axis, skill, seed, max_runs, max_ticks, agent.as_mut(), way.fresh, way.window.map(|w| (w, way.follow)), way.last_run, way.bank)
}

/// 165's stopgap, as a read (170): the medium plan committed to the axis until the career
/// has the medium start's projects ([`MEDIUM_START`]), then the axis plan, as the live
/// autoplayer played an ideology from a fresh game before 170.
struct Handoff {
    before: Option<Box<dyn agents::Agent>>,
    after: Box<dyn agents::Agent>,
}

impl Handoff {
    fn now(&mut self, p: &Player) -> &mut dyn agents::Agent {
        if MEDIUM_START.iter().all(|x| hh_core::modules::projects::completed(p.state(), x)) {
            self.before = None;
        }
        match &mut self.before {
            Some(b) => b.as_mut(),
            None => self.after.as_mut(),
        }
    }
}

impl agents::Agent for Handoff {
    fn act(&mut self, p: &mut Player) {
        self.now(p).act(p);
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        self.now(p).next_look(p)
    }

    fn new_run(&mut self, p: &mut Player) {
        self.now(p).new_run(p);
    }

    fn note(&self) -> String {
        self.before.as_ref().unwrap_or(&self.after).note()
    }
}

/// One case played by `agent` (the search's plan-runner, or a roster spec).
/// `fresh`: a medium case from a new game (170: the medium axis plans are searched so),
/// else from the medium start.
#[allow(clippy::too_many_arguments)]
pub(crate) fn play_agent(config: &Config, axis: &'static str, skill: &'static str, seed: u64, max_runs: u32, max_ticks: u64, agent: &mut dyn agents::Agent, fresh: bool, window: Option<(u64, bool)>, last_run: Option<u32>, bank: bool) -> Result<Case, String> {
    // No clock in wasm (std's `Instant` panics there: the farm bundle plays these cases).
    #[cfg(not(target_arch = "wasm32"))]
    let start = std::time::Instant::now();
    let scenario = (skill == "medium" && !fresh).then(medium_start);
    let mut s = Session::new(config, seed, scenario.as_ref())?;
    let case = Case { axis, skill, seed, runs: Vec::new(), reached: None, reached_run: 0, window: None, capstone_at: None, capstone_left: 0, capstone_paid: BTreeMap::new(), last_made: None, last_credits: None, last_peak: BTreeMap::new(), bank: bank.then(BTreeMap::new), run_credits: BTreeMap::new(), reference: BTreeMap::new(), wall_s: 0.0 };
    let from = s.state.career.log.len();
    let mut race = Race { axis, fund: format!("fund_{axis}"), max_runs, case, best: Fx::ZERO, last_day: 0, fund_day: None, trade_day: None, trade_seen: false, from, window_cap: window.map(|w| w.0), follow: window.is_some_and(|w| w.1), rest_of_reached: false, win: None, last_run };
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
    (race.case.capstone_paid, race.case.capstone_left) = capstone_paid(&s.state);
    if let Some(bank) = &race.case.bank {
        race.case.capstone_paid = bank.clone();
    }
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
/// [--threads T] [--fixed] [--fresh [--handoff]] [--window DAYS [--follow]] [--last-run N]`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seeds, mut first, mut runs, mut max_ticks, mut threads) = (1u64, 1u64, 3u32, 40_000u64, THREADS);
    let mut skills: Vec<String> = vec!["skilled".into(), "medium".into()];
    let mut axes: Vec<String> = AXES.iter().map(|a| a.to_string()).collect();
    let mut config = BASELINE.to_string();
    let mut set: Vec<String> = Vec::new();
    let mut way = Way::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: {s} is not a number")));
        match a.as_str() {
            "--seeds" => seeds = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--runs" => runs = num(val()?)? as u32,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--threads" => threads = num(val()?)?.max(1) as usize,
            "--skills" => skills = crate::list(&val()?),
            "--axes" => axes = crate::list(&val()?),
            "--config" => config = val()?,
            "--set" => set.push(val()?),
            "--fixed" => way.fixed = true,
            "--fresh" => way.fresh = true,
            "--handoff" => way.handoff = true,
            "--window" => way.window = Some(num(val()?)?),
            "--follow" => way.follow = true,
            "--last-run" => way.last_run = Some(num(val()?)? as u32),
            "--bank" => way.bank = true,
            "--reference" => REFERENCE.store(true, std::sync::atomic::Ordering::Relaxed),
            "--knobs" => {
                let _ = ECON_KNOBS.set(val()?);
            }
            other => return usage(format!("axes: unknown option {other:?}")),
        }
    }
    if way.last_run.is_some() && !way.follow {
        return usage("axes: --last-run plays rank 5's run out, then later runs: it needs --window DAYS --follow".to_string());
    }
    if way.follow && way.window.is_none() {
        return usage("axes: --follow plays on after --window's: it needs --window DAYS".to_string());
    }
    if REFERENCE.load(std::sync::atomic::Ordering::Relaxed) && way.bank {
        return usage("axes: --reference reads the capstone's completion, which --bank holds off: drop one".to_string());
    }
    if way.handoff && (!way.fresh || way.fixed) {
        return usage("axes: --handoff plays 165's stopgap from a new game: it needs --fresh, not --fixed".to_string());
    }
    let base = load_config(&config)?;
    let config = crate::experiment::apply_set(&base, &set).map_err(Fail::Usage)?;
    let mut jobs: Vec<(&'static str, usize, &'static str, u64)> = Vec::new();
    for sk in &skills {
        let skill: &'static str = match sk.as_str() {
            "skilled" => "skilled",
            "medium" => "medium",
            "planner" => "planner",
            "econ" => "econ",
            other => return usage(format!("axes: unknown skill {other:?} (skilled, medium, planner, econ)")),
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
    // Workers without a case, and each one the queue runs dry for, lend their
    // thread to the cases still playing (the oracle's rollouts).
    let results = crate::pool::par_map(jobs.len(), threads, |i| {
        let (axis, k, skill, seed) = jobs[i];
        play(&config, axis, k, skill, seed, runs, max_ticks, way)
    });
    let bar = ideology::score_for_rank(&hh_core::Rules::new(&config).map_err(Fail::Usage)?, RANK);
    let mut out = String::new();
    let _ = writeln!(out, "{} (config {}), rank {RANK} at score {bar}; runs: days (best score as % of rank {RANK}, f forced, c cut by --max-ticks; x@day: done that day)", config.name, config.hash());
    if way.fresh {
        let _ = writeln!(out, "medium from a new game{}", if way.handoff { ", 165's handoff (the medium plan committed to the axis until the medium start's projects)" } else { "" });
    }
    let _ = writeln!(out, "players: {}", if way.fixed { "--fixed (130's committed players: the oracle's strategy table, 131's run-1 rule)" } else { "each axis's searched plan per skill (configs/sim/plans/, axis_<axis>_<skill>); planner: no plan, the axis its knob" });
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
                let fd = format!("{td}{fd}{at} [{}]", r.projects.iter().map(|x| short(x)).collect::<Vec<_>>().join(" "));
                format!("{}{} ({pct}%{fd})", r.days, if r.forced { "f" } else if r.cut { "c" } else { "" })
            })
            .collect();
        let projects = c.reached.as_ref().map_or("-".to_string(), |(_, _, p)| p.join(", "));
        let _ = writeln!(out, "| {} | {} | {} | {reached} | {} | {projects} | {:.0} |", c.skill, c.axis, c.seed, runs.join(", "), c.wall_s);
    }
    if way.window.is_some() {
        out.push_str(&windows(&cases));
    }
    if let Some(n) = way.last_run {
        out.push_str(&last_run_output(&cases, n));
    }
    if REFERENCE.load(std::sync::atomic::Ordering::Relaxed) {
        out.push_str(&reference_bars(&cases, way.last_run));
    }
    out.push_str(&parity(&cases, bar, way.fresh));
    Ok(out)
}

/// Credits a day, in tenths.
fn a_day(c: &Credits) -> i64 {
    if c.2 == 0 {
        0
    } else {
        (c.0.mul_int(10) / Fx::from_int(c.2 as i64)).floor_int()
    }
}

fn tenths(x: i64) -> String {
    format!("{}.{}", x / 10, x % 10)
}

fn median(mut xs: Vec<i64>) -> Option<i64> {
    xs.sort_unstable();
    let n = xs.len();
    (n > 0).then(|| if n % 2 == 1 { xs[n / 2] } else { (xs[n / 2 - 1] + xs[n / 2]) / 2 })
}

/// `--reference`'s tables (189): each case's run-1 and last-run credits a day beside the
/// reference opening's from the same start, then 189's three bars for each skill and axis:
/// the median credits a day strictly above the reference's in both runs, launches paying
/// more than half the last run's credits, and the arc held (rank 5 by the end of run 2,
/// the capstone done in the last run) on all seeds but one.
fn reference_bars(cases: &[Case], last_run: Option<u32>) -> String {
    let n = last_run.unwrap_or(1);
    let mut out = format!(
        "\n## Against the reference opening ({REFERENCE_SPEC})\n\n| Skill | Axis | Seed | Run 1 days | credits a day | reference days | reference a day | Run {n} days | credits a day | launch share | reference days | reference a day | reference launch share | Rank 5 | Capstone |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"
    );
    let share = |c: &Credits| if c.0 > Fx::ZERO { (c.1.mul_int(100) / c.0).floor_int() } else { 0 };
    let cell = |c: Option<&Credits>| c.map_or(("-".to_string(), "-".to_string(), "-".to_string()), |c| (c.2.to_string(), tenths(a_day(c)), format!("{}%", share(c))));
    for c in cases {
        let (d1, a1, _) = cell(c.run_credits.get(&1));
        let (rd1, ra1, _) = cell(c.reference.get(&1));
        let (dn, an, sn) = cell(c.run_credits.get(&n));
        let (rdn, ran, rsn) = cell(c.reference.get(&n));
        let rank = c.reached.as_ref().map_or("no".to_string(), |(run, day, _)| format!("run {run} day {day}"));
        let cap = c.capstone_at.map_or("no".to_string(), |(run, day, _)| format!("run {run} day {day}"));
        let _ = writeln!(out, "| {} | {} | {} | {d1} | {a1} | {rd1} | {ra1} | {dn} | {an} | {sn} | {rdn} | {ran} | {rsn} | {rank} | {cap} |", c.skill, c.axis, c.seed);
    }
    out.push_str("\n## Bars (189)\n\n| Skill | Axis | Bar | Player | Reference | Met |\n|---|---|---|---|---|---|\n");
    let mut groups: Vec<(&str, &str)> = cases.iter().map(|c| (c.skill, c.axis)).collect();
    groups.dedup();
    let yes = |b: bool| if b { "yes" } else { "**no**" };
    for (skill, axis) in groups {
        let of: Vec<&Case> = cases.iter().filter(|c| c.skill == skill && c.axis == axis).collect();
        let seeds = of.len();
        // A seed whose run never finished (or whose reference failed) is counted out
        // loud, and a bar read on fewer seeds than played is not met.
        let cell = |xs: &[i64], show: &dyn Fn(i64) -> String| match median(xs.to_vec()) {
            Some(m) if xs.len() == seeds => show(m),
            Some(m) => format!("{} ({} of {seeds} seeds)", show(m), xs.len()),
            None => "-".to_string(),
        };
        for run in if n == 1 { vec![1] } else { vec![1, n] } {
            let mine: Vec<i64> = of.iter().filter_map(|c| c.run_credits.get(&run).map(a_day)).collect();
            let theirs: Vec<i64> = of.iter().filter_map(|c| c.reference.get(&run).map(a_day)).collect();
            let met = mine.len() == seeds && theirs.len() == seeds && matches!((median(mine.clone()), median(theirs.clone())), (Some(a), Some(b)) if a > b);
            let _ = writeln!(out, "| {skill} | {axis} | run {run} median credits a day above the reference | {} | {} | {} |", cell(&mine, &tenths), cell(&theirs, &tenths), yes(met));
        }
        // The launch share and the arc are the last run's: read only with `--last-run`.
        if last_run.is_none() {
            continue;
        }
        let pct = |x: i64| format!("{x}%");
        let shares: Vec<i64> = of.iter().filter_map(|c| c.run_credits.get(&n).map(share)).collect();
        let ref_shares: Vec<i64> = of.iter().filter_map(|c| c.reference.get(&n).map(share)).collect();
        let _ = writeln!(out, "| {skill} | {axis} | run {n} launches pay more than half its credits (median share) | {} | {} | {} |", cell(&shares, &pct), cell(&ref_shares, &pct), yes(shares.len() == seeds && median(shares.clone()).is_some_and(|x| x > 50)));
        let arc = of.iter().filter(|c| c.reached.as_ref().is_some_and(|r| r.0 <= 2) && c.capstone_at.is_some_and(|a| a.0 == n)).count();
        let _ = writeln!(out, "| {skill} | {axis} | the arc: rank 5 by the end of run 2, the capstone in run {n} | {arc} of {seeds} seeds | - | {} |", yes(arc + 1 >= seeds && seeds > 0));
    }
    out
}

/// Resources a window reports (178: the Telescope's four costs and He-3).
pub(crate) const WINDOW_GOODS: [&str; 5] = ["credits", "titanium", "circuits", "science", "he3"];

/// `--window`'s table (178): what each case made from rank 5 to its run's end.
fn windows(cases: &[Case]) -> String {
    let mut out = String::from("\n## After rank 5 (1.6 open) to the run's end\n\n");
    let goods = WINDOW_GOODS.join(" | ");
    let _ = writeln!(out, "| Skill | Axis | Seed | From day | Days | End | {} capstone | made: {goods} | a day: {goods} |", capstone_id());
    let _ = writeln!(out, "|---|---|---|---|---|---|---|{}{}", "---|".repeat(WINDOW_GOODS.len()), "---|".repeat(WINDOW_GOODS.len()));
    for c in cases {
        let Some(w) = &c.window else {
            let _ = writeln!(out, "| {} | {} | {} | - | - | not reached | - |{}{}", c.skill, c.axis, c.seed, " - |".repeat(WINDOW_GOODS.len()), " - |".repeat(WINDOW_GOODS.len()));
            continue;
        };
        let made = |g: &str| w.made.get(g).copied().unwrap_or(Fx::ZERO);
        let total: String = WINDOW_GOODS.iter().map(|g| format!(" {} |", made(g).floor_int())).collect();
        let daily: String = WINDOW_GOODS.iter().map(|g| format!(" {:.2} |", made(g).to_f64() / w.days.max(1) as f64)).collect();
        let cap = w.capstone.map_or("-".to_string(), |d| format!("+{d}"));
        let cap = match c.capstone_at {
            Some((run, day, tick)) => format!("{cap} (run {run} day {day}, career tick {tick})"),
            None => cap,
        };
        let _ = writeln!(out, "| {} | {} | {} | {} | {} | {} | {cap} |{total}{daily}", c.skill, c.axis, c.seed, w.start_day, w.days, w.end);
    }
    // 180: what the capstone had been paid when the case ended (`--last-run`: the walls at
    // that run's end).
    let _ = writeln!(out, "\n## {} paid at the case's end\n\n| Skill | Axis | Seed | Runs played | Completed (run) | Paid |\n|---|---|---|---|---|---|", capstone_id());
    for c in cases {
        let paid: Vec<String> = c.capstone_paid.iter().map(|(r, x)| format!("{r} {}", x.floor_int())).collect();
        let done = c.capstone_at.map_or("no".to_string(), |(run, ..)| format!("run {run}"));
        let _ = writeln!(out, "| {} | {} | {} | {} | {done} | {} |", c.skill, c.axis, c.seed, c.runs.len(), paid.join(", "));
    }
    out
}

/// `--last-run N`'s output table (180): what run N made, each case, and the median over
/// the cases that played it with 70% of it (Matt, 2026-11-30: each Telescope cost about
/// 70% of a skilled run 3's output, the median over fresh seeds).
fn last_run_output(cases: &[Case], n: u32) -> String {
    let goods = WINDOW_GOODS.join(" | ");
    let mut out = format!(
        "\n## Run {n}'s output\n\n| Skill | Axis | Seed | Days | made: {goods} | credits earned | of them launches | credits a day | capstone paid (career): credits, titanium, circuits, science |\n|---|---|---|---|{}---|---|---|---|\n",
        "---|".repeat(WINDOW_GOODS.len())
    );
    let mut all: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for c in cases {
        let Some((made, days)) = &c.last_made else {
            let _ = writeln!(out, "| {} | {} | {} | not played |{}", c.skill, c.axis, c.seed, " - |".repeat(WINDOW_GOODS.len()));
            continue;
        };
        let row: String = WINDOW_GOODS
            .iter()
            .map(|g| {
                let x = made.get(*g).copied().unwrap_or(Fx::ZERO).floor_int();
                all.entry(g).or_default().push(x);
                format!(" {x} |")
            })
            .collect();
        let (earned, launches) = c.last_credits.unwrap_or((Fx::ZERO, Fx::ZERO));
        let tenths = if *days > 0 { (earned.mul_int(10) / Fx::from_int(*days as i64)).floor_int() } else { 0 };
        let paid: Vec<String> =
            ["credits", "titanium", "circuits", "science"].iter().map(|r| c.capstone_paid.get(*r).copied().unwrap_or(Fx::ZERO).floor_int().to_string()).collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {days} |{row} {} | {} | {}.{} | {} |",
            c.skill,
            c.axis,
            c.seed,
            earned.floor_int(),
            launches.floor_int(),
            tenths / 10,
            tenths % 10,
            paid.join(", ")
        );
    }
    let median = |v: &mut Vec<i64>| {
        v.sort_unstable();
        let k = v.len();
        if k == 0 {
            0
        } else if k % 2 == 1 {
            v[k / 2]
        } else {
            (v[k / 2 - 1] + v[k / 2]) / 2
        }
    };
    let (mut med, mut seventy) = (String::new(), String::new());
    for g in WINDOW_GOODS {
        let m = all.get_mut(g).map_or(0, median);
        med.push_str(&format!(" {m} |"));
        seventy.push_str(&format!(" {} |", m * 7 / 10));
    }
    let _ = writeln!(out, "| median | | | |{med}\n| 70% | | | |{seventy}");
    if cases.iter().any(|c| c.bank.is_some()) {
        out.push_str("\n(--bank: the capstone never completed; its paid column is what was funded toward a cost no run pays.)\n");
    }
    out
}

/// Each axis's result against the ideology-parity ruling's bars (docs/rulings/sim.md,
/// *Ideology parity*), over the seeds played: skilled, run 1 finishes Blueprint Archive
/// and Lunar Cartography and ends under 80% of the rank-5 score, run 2 reaches rank 5,
/// each axis's run-2 day within 15% of the three axes' mean; medium, rank 5 within one run
/// (`fresh`: from a new game, where that bar doesn't apply: reached, and the career days).
fn parity(cases: &[Case], bar: Fx, fresh: bool) -> String {
    let mut out = String::from("\n## Parity bars\n\n| Skill | Axis | Bar | Result | Met |\n|---|---|---|---|---|\n");
    let yes = |b: bool| if b { "yes" } else { "**no**" };
    for skill in ["skilled", "medium"] {
        let of = |axis: &str| cases.iter().filter(move |c| c.skill == skill && c.axis == axis).collect::<Vec<_>>();
        let axes: Vec<&str> = AXES.iter().copied().filter(|a| !of(a).is_empty()).collect();
        if axes.is_empty() {
            continue;
        }
        // Mean run-2 day of rank 5 per axis (over the seeds that reached it in run 2).
        let day2 = |axis: &str| {
            let d: Vec<u64> = of(axis).iter().filter_map(|c| c.reached.as_ref().filter(|r| r.0 == 2).map(|r| r.1)).collect();
            (!d.is_empty()).then(|| d.iter().sum::<u64>() as f64 / d.len() as f64)
        };
        let days: Vec<f64> = axes.iter().filter_map(|a| day2(a)).collect();
        // The three-axis mean (the ruling's): none when an axis wasn't played or missed.
        let mean = (days.len() == AXES.len()).then(|| days.iter().sum::<f64>() / days.len() as f64);
        for axis in &axes {
            let cs = of(axis);
            let n = cs.len();
            if skill == "skilled" {
                let both = cs.iter().filter(|c| c.runs.first().is_some_and(|r| crate::search::RULING.iter().all(|p| r.done.iter().any(|d| d.0 == *p)))).count();
                let pct: Vec<i64> = cs.iter().filter_map(|c| c.runs.first()).map(|r| if bar > Fx::ZERO { (r.best.mul_int(100) / bar).floor_int() } else { 0 }).collect();
                let under = cs.iter().all(|c| c.reached.as_ref().is_none_or(|r| r.0 > 1)) && pct.iter().all(|&p| p < 80);
                let r2 = cs.iter().filter(|c| c.reached.as_ref().is_some_and(|r| r.0 == 2)).count();
                let _ = writeln!(out, "| skilled | {axis} | run 1 finishes BA and LC | {both} of {n} seeds | {} |", yes(both == n));
                let _ = writeln!(out, "| skilled | {axis} | run 1 under 80% of rank 5 | {:?}% | {} |", pct, yes(under));
                let _ = writeln!(out, "| skilled | {axis} | run 2 reaches rank 5 | {r2} of {n} seeds | {} |", yes(r2 == n));
                let (res, met) = match (day2(axis), mean) {
                    (Some(d), Some(m)) => (format!("day {d:.0}, {:+.0}% of the mean {m:.0}", (d / m - 1.0) * 100.0), (d / m - 1.0).abs() <= 0.15),
                    (Some(d), None) => (format!("day {d:.0}; no three-axis mean (an axis not played or not reached in run 2)"), false),
                    _ => ("not reached in run 2".to_string(), false),
                };
                let _ = writeln!(out, "| skilled | {axis} | run-2 day within 15% of the mean | {res} | {} |", yes(met));
            } else if fresh {
                // From a new game (170) the medium-start bar doesn't apply: reached, and the
                // career days to it.
                let got: Vec<String> = cs.iter().filter_map(|c| c.reached.as_ref().map(|r| (c, r))).map(|(c, r)| {
                    // The runs before the reaching one (`--follow` plays runs after it).
                    let before: u64 = c.runs[..c.reached_run.saturating_sub(1)].iter().map(|x| x.days).sum();
                    format!("run {} career day {}", r.0, before + r.1)
                }).collect();
                let _ = writeln!(out, "| medium | {axis} | rank 5 from a new game | {} of {n} seeds ({}) | - |", got.len(), got.join("; "));
            } else {
                let one = cs.iter().filter(|c| c.reached.as_ref().is_some_and(|r| r.0 == 1)).count();
                let days: Vec<u64> = cs.iter().filter_map(|c| c.reached.as_ref().map(|r| r.1)).collect();
                let _ = writeln!(out, "| medium | {axis} | rank 5 within one run | {one} of {n} seeds (days {days:?}) | {} |", yes(one == n));
            }
        }
    }
    out
}
