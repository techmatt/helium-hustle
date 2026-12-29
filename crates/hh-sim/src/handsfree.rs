//! `hh-sim handsfree`: the hands-free benchmark (294; docs/handsfree.md). A set of saved
//! programs, one of them the startup program (the "hypervisor"), plays a career from Act
//! 2's first run until the mothership is destroyed; the score is the timelines it took.
//!
//! The player: the generalist plays from a new game through Act 1. At Act 2's first run
//! the set is put in the library (each program's Cortex setup in the Talents library, named
//! after it) and
//! the start's unlocks are granted where the career lacks them ([`grant`]). The new start
//! (296, the default) owns Metaprogramming: the hand loads the startup program for that first run
//! (its processors as the game starts a run, 436: one on Program A, the rest free for the
//! set's own `assign processors` lines), marks it startup, and never acts again. The old start (`--old-start`, 294's) owns only
//! Programming and Conditional Logic, and from then on:
//! - **before Metaprogramming** the player's hand buys that research once it can, and until
//!   then does only what its lines would do: it
//!   loads the startup program into Program A at each run's start, and at each look it plays
//!   the lines Metaprogramming still locks, as if they were open: `focus`, `pick`, `send
//!   science`, `load` (not inline code), `load talents`, `assign processors` and `retire`, and in an `if` block it locks (one
//!   reading the timeline or run number, a `%` or a variable) the `research` lines too (a
//!   command or a `build` in such a block is the program's own work and stays
//!   undone). As in the game, a tab without a processor runs nothing, an `if` locked for
//!   another reason (a panel not open) skips both its bodies, and a line locked on
//!   its own for another reason stays undone;
//! - **once Metaprogramming is bought** it marks the startup program and takes no action at all.
//!
//! A plain set (532, one program marked `@plain`) is a player's before Metaprogramming: the same
//! unlocks as the old start's, none bought later; the hand puts the program in Program A with every
//! processor on each run's first day, and does nothing else.
//!
//! Player strategy, not rules: the programs are data (`configs/sim/handsfree/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use hh_core::modules::achievements;
use hh_core::modules::programs as prog;
use hh_core::record::Session;
use hh_core::state::{Amount, CortexSetup, Entry, Loadout, Op, TalentSetup, Verb};
use hh_core::{Action, Fx, Rules};

use crate::agents::{self, Agent, Player};
use crate::career::{drive, Watch};
use crate::timelines::{Chronicle, Fall};
use crate::{load_config, usage, Fail, BASELINE};

mod hand;
mod report;
mod set;

use hand::*;
pub use report::*;
pub use set::*;

/// The shipped set's folder.
pub const DIR: &str = "configs/sim/handsfree";

pub const USAGE: &str = "\
  hh-sim handsfree [--programs DIR] [--seed S | --seeds A,B,...] [--timelines N] [--threads T] [--quiet] [--trace | --trace-table]
                   [--old-start | --reference [--granted]] [--config PATH] [--without metaprogramming,introspect]
                   [--stop-losing MEAN] [--vars NAME=V,...] [--knobs k=v,...] [--json] [--save DIR] [--from STATE]
                                                   the hands-free benchmark (294, 296; docs/handsfree.md): the programs in
                                                   DIR (default configs/sim/handsfree) play from Act 2's first run, owning
                                                   every programming unlock and the Cortex, until the mothership is
                                                   destroyed or N timelines (default 20) end; per timeline what it
                                                   specialized in, the records, the fleet and the arrival, the growth
                                                   table, then the score (timelines to the win) and the programs' length;
                                                   --quiet: the growth table and score lines only; --trace: a line per run, its first days' seats;
                                                   --trace-table (345): a short row per run, under a header;
                                                   --old-start: 294's start (Programming and Conditional Logic only, the
                                                   rest earned, Metaprogramming's lines by hand until bought); --reference: the generalist
                                                   plays on with no hand-over (the yardstick); --granted: with the new
                                                   start's unlocks; --config: another config (default the baseline);
                                                   --without: the new start less those flags (an ablation read);
                                                   --stop-losing MEAN (off by default, a tool's saving, 305): once the
                                                   seeds' best possible mean score is above MEAN, the careers still
                                                   playing stop and those not begun are skipped, each named so;
                                                   --vars (328): the set's variables at these start values (a
                                                   loadout search's axes); --knobs (345): more of the
                                                   generalist's knobs, for Act 1 and with --reference the
                                                   player that plays on; --json (345): a JSON line a career
                                                   (its falls as timelines --json writes them, score, entries;
                                                   in a farm record beside the text); each career's report lists
                                                   the achievement entries earned after the hand-over,
                                                   and each entry the set is for (`@targets`), earned or not;
                                                   --save DIR (366): each career's last state as DIR/<seed>.json;
                                                   --from STATE (533): the set takes over that saved state (`timelines
                                                   --save`; `{seed}` in it is the seed) for N more timelines, a win not
                                                   stopping it; its own config; --json then adds each entry's best standing by timeline
";

/// Days between looks once the hands are off and the startup program isn't marked yet.
const HANDS_OFF_LOOK: u64 = 5;
/// Days between looks of a plain set's hand, its program placed (533).
const PLAIN_LOOK: u64 = 100;
/// `--trace` lists each tab's processors on a run's days up to this one (436).
const START_DAYS: u64 = 6;
/// `--trace` lists each tab's lines on this many days past a run's day 600 (519).
const LINE_DAYS: u64 = 40;

/// The hands-free player: the generalist until the hand-over, then the hand (`hand.rs`).
pub struct HandsFree {
    generalist: Box<dyn Agent>,
    startup: String,
    /// Set by the watch at the hand-over.
    handed: Arc<AtomicBool>,
    /// The run last loaded by hand, as (timeline, run number).
    loaded: Option<(u32, u32)>,
    /// The startup program is marked (Metaprogramming owned): hands off for good.
    marked: bool,
    /// The old start: the hand buys Metaprogramming (`--without metaprogramming` never does).
    buys: bool,
    /// `--reference`: the generalist plays on.
    reference: bool,
    /// (532) A plain set: its program placed by hand on each run's first day, nothing else.
    plain: bool,
}

impl HandsFree {
    /// (532) A plain set's one act a run, on its first day: the program into Program A, every
    /// processor on it, the other tabs left empty.
    fn place(&mut self, p: &mut Player) {
        let g = p.state();
        let key = Self::run_key(g);
        if self.loaded == Some(key) || g.run.day > 0 {
            return;
        }
        self.loaded = Some(key);
        let at = prog::loadout_named(g, Some(self.startup.as_str())).expect("the program is in the library");
        for t in 1..g.run.programs.len() as u32 {
            let _ = p.apply(&Action::SetProcessors { program: t, processors: 0 });
        }
        p.apply(&Action::LoadLoadout { loadout: at, program: 0 }).expect("the program loads");
        let g = p.state();
        let all = g.run.programs[0].processors + prog::free(g);
        let _ = p.apply(&Action::SetProcessors { program: 0, processors: all });
    }
    /// Act 2 has begun and the hand-over is due on the next tick (a run the generalist
    /// retired into by choice): nobody acts until it comes.
    fn waiting(&self, g: &hh_core::GameState) -> bool {
        !self.reference && !self.handed.load(Ordering::Relaxed) && act2(g)
    }
    fn run_key(g: &hh_core::GameState) -> (u32, u32) {
        (g.saga.timeline.as_ref().map_or(0, |t| t.number), g.career.run_number)
    }
}

impl Agent for HandsFree {
    fn seat(&self, p: &mut Player) {
        self.generalist.seat(p);
    }

    fn act(&mut self, p: &mut Player) {
        if self.waiting(p.state()) {
            return;
        }
        if !self.handed.load(Ordering::Relaxed) {
            self.generalist.act(p);
            return;
        }
        if self.plain {
            return self.place(p);
        }
        if self.marked {
            return;
        }
        if self.buys && !prog::meta_open(p.state()) {
            // The old start: bought as soon as it shows and the science is there.
            let _ = p.apply(&Action::Research { research: "metaprogramming".to_string() });
        }
        let g = p.state();
        let open = prog::meta_open(g);
        if open && self.loaded.is_some() {
            // Metaprogramming bought (the old start, mid-career): the startup program takes over
            // the run starts.
            let at =
                prog::loadout_named(g, Some(self.startup.as_str())).expect("the startup program is in the library");
            let _ = p.apply(&Action::SetStartup { loadout: Some(at) });
            self.marked = true;
            return;
        }
        let key = Self::run_key(g);
        if self.loaded != Some(key) {
            // A run's start: the startup program into Program A, the other tabs empty (a new
            // run's are; at the hand-over they are cleared to be sure). Processors as the game
            // starts a run (436): `start_processors` on A, the rest free for the set's own
            // `assign processors` lines. A new run has them so already; the hand-over's run,
            // which the generalist seated, is set to it.
            let first = self.loaded.is_none();
            self.loaded = Some(key);
            let at = prog::loadout_named(p.state(), Some(self.startup.as_str()))
                .expect("the startup program is in the library");
            if first {
                let n = p.state().run.programs.len() as u32;
                for t in 1..n {
                    let _ = p.apply(&Action::SetProcessors { program: t, processors: 0 });
                    p.apply(&Action::SetProgram { program: t, entries: Vec::new() })
                        .expect("an empty program is taken");
                }
            }
            p.apply(&Action::LoadLoadout { loadout: at, program: 0 }).expect("the startup program loads");
            if first {
                let s = p.session();
                let start = prog::start_processors(&s.rules, &s.state);
                let _ = p.apply(&Action::SetProcessors { program: 0, processors: start });
            }
            if open {
                // The new start: Metaprogramming owned from the hand-over, so after this first run's
                // load the startup mark does the rest and the hand never acts again.
                p.apply(&Action::SetStartup { loadout: Some(at) }).expect("the startup mark takes");
                self.marked = true;
                return;
            }
        }
        // Metaprogramming's lines by hand; a load may bring more, so a few passes.
        for _ in 0..4 {
            let s = p.session();
            let todo = hand_actions(&s.rules, &s.state);
            if todo.is_empty() {
                break;
            }
            let mut moved = false;
            for a in todo {
                let ok = p.apply(&a).is_ok();
                moved |= ok;
                if ok && matches!(a, Action::Retire) {
                    return;
                }
            }
            if !moved {
                break;
            }
        }
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        if self.waiting(p.state()) {
            return 1;
        }
        if !self.handed.load(Ordering::Relaxed) {
            return self.generalist.next_look(p);
        }
        if self.plain {
            // Every run's first day: a run's end wakes the player (`career::drive`), and a look is
            // most of a day's cost.
            PLAIN_LOOK
        } else if self.marked {
            1000
        } else {
            HANDS_OFF_LOOK
        }
    }

    fn note(&self) -> String {
        if self.plain && self.handed.load(Ordering::Relaxed) {
            "hands free: one plain program, placed on each run's first day".into()
        } else if self.marked {
            "hands free: the programs alone".into()
        } else if self.handed.load(Ordering::Relaxed) {
            "hands free: Metaprogramming's lines by hand".into()
        } else {
            self.generalist.note()
        }
    }
}

/// What one timeline did, beside the timelines watch's read.
#[derive(Debug, Clone, Default)]
pub struct Specialty {
    /// Saved programs seen in a tab, and Cortex setups followed, over the timeline.
    pub tabs: BTreeSet<String>,
    pub cortex: BTreeSet<String>,
    /// The funnel's percents and the ticked tracks seen.
    pub funnel: BTreeSet<u32>,
    pub focus: BTreeSet<String>,
    /// The most talent points earned at once (Insight's, the grid's and the unlock's).
    pub points: u32,
    /// The records after its end: Earth Tech and Insight (credits and ranks are the fall's).
    pub et_record: Fx,
    pub insight_record: Fx,
}

/// The watch: the timelines' read, the hand-over, and what each timeline specialized in.
struct Watcher {
    chron: Chronicle,
    set: Set,
    handed: Arc<AtomicBool>,
    granted: Option<Vec<&'static str>>,
    /// The hand-over's tick and timeline, and Metaprogramming first open: (timeline, run).
    start: Option<(u64, u32)>,
    meta: Option<(u32, u32)>,
    now: Specialty,
    done: Vec<Specialty>,
    /// `--trace`: each run's line as it ended, and the latest look at the running one.
    trace: Option<(Vec<String>, String)>,
    /// `--trace-table` (345): each run's line is a short table row ([`run_row`]), with no
    /// mid-run lines.
    table: bool,
    /// `--reference`: no hand-over, the generalist plays on (the yardstick).
    reference: bool,
    /// `--old-start`: 294's hand-over (Programming and Conditional Logic only).
    old_start: bool,
    /// `--reference --granted`: the yardstick given the new start's unlocks at Act 2.
    granted_reference: bool,
    /// `--without`: flags of the new start left out (an ablation read).
    without: Vec<String>,
    /// `--stop-losing`: the shared bar, and this career's seed.
    stop: Option<(Arc<StopLosing>, u64)>,
    /// (328) Each achievement entry earned since the hand-over, as it was earned:
    /// `id t<timeline> r<run> d<day>`.
    earned: Vec<String>,
    /// (328) Each entry's best standing while it could be earned (have, target), for
    /// calibrating its bar.
    best: BTreeMap<&'static str, (Fx, Fx)>,
    /// (328) The last watched tick's place, `(timeline, "t<timeline> r<run> d<day>")`: an
    /// entry settled as a timeline ends (wave 3's) is first seen on the next timeline's
    /// first tick, so it is stamped with the timeline that ended.
    at: (u32, String),
    /// `--from` (533): a saved state played on.
    resumed: bool,
    /// [`Opts::until`].
    until: Option<&'static str>,
}

/// Whether `id` is among `earned` ([`Watcher::earned`]'s lines).
fn has_earned(earned: &[String], id: &str) -> bool {
    earned.iter().any(|e| e.split(' ').next() == Some(id))
}

/// `--stop-losing MEAN` (305): each seed's best possible score so far (a career not begun 1,
/// one playing the timeline after its last ended, one done its score); once their mean is
/// above `bar` no career can bring it back, and every career stops.
#[derive(Debug)]
pub struct StopLosing {
    pub bar: f64,
    best: std::sync::Mutex<std::collections::BTreeMap<u64, u32>>,
    stop: AtomicBool,
}

impl StopLosing {
    pub fn new(bar: f64, seeds: &[u64]) -> Self {
        StopLosing {
            bar,
            best: std::sync::Mutex::new(seeds.iter().map(|&s| (s, 1)).collect()),
            stop: AtomicBool::new(false),
        }
    }

    /// Seed `seed` can score no better than `score` now: stops every career once the mean of
    /// the bests is above the bar.
    fn bound(&self, seed: u64, score: u32) {
        let mut best = self.best.lock().expect("no career panicked holding it");
        best.insert(seed, score);
        if mean_of(&best) > self.bar {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// The bests' mean as it stands.
    pub fn mean(&self) -> f64 {
        mean_of(&self.best.lock().expect("no career panicked holding it"))
    }
}

/// The mean of the seeds' bests.
fn mean_of(best: &std::collections::BTreeMap<u64, u32>) -> f64 {
    best.values().map(|&v| f64::from(v)).sum::<f64>() / best.len().max(1) as f64
}

/// The player's own ships (337): the timeline's Ships-group completions (AEGIS too) on or
/// before wave 1's day (the timeline's end when no wave was fought), from its chronicle.
/// The fleet line's `fleet N ships` less these is what Earth's yards built.
pub fn own_ships(e: &hh_core::state::TimelineEnd) -> usize {
    let by = e.battles.first().map_or(u64::MAX, |w| w.day);
    let c = hh_core::content::content();
    e.chronicle
        .pins
        .iter()
        .filter(|p| p.kind == "project" && !p.at.act1 && p.at.day <= by)
        .filter(|p| c.project(&p.id).is_some_and(|row| row.group.as_deref() == Some("ships")))
        .count()
}

/// A fall's ideology ranks in letter form (`N3`: the axis's initial, upper case, and its
/// rank), axes at rank 0 left out when `skip_zero`.
fn rank_letters(ranks: &std::collections::BTreeMap<String, i64>, skip_zero: bool) -> Vec<String> {
    ranks
        .iter()
        .filter(|(_, k)| !skip_zero || **k != 0)
        .map(|(a, k)| format!("{}{k}", a.chars().next().unwrap_or('?').to_ascii_uppercase()))
        .collect()
}

/// A run as it stands (`--trace`): its timeline, number and day, credits and science on hand,
/// credits earned, science made this run, Earth Tech made (the timeline's total, then the run's
/// own funnel output), the buildings owned and the projects done.
fn run_line(r: &Rules, g: &hh_core::GameState) -> String {
    let tl = g.saga.timeline.as_ref();
    let mut owned: Vec<String> =
        g.run.buildings.iter().filter(|(_, h)| h.owned > 0).map(|(id, h)| format!("{id} {}", h.owned)).collect();
    owned.sort();
    format!(
        "t{} run {} day {} (calendar day {}): credits {} (earned {}), science {} (made {}), ET made {} (run {}), research {}, boredom {}, energy {}, regolith {}, He-3 {}, N rank {} (score {}), alert {}%, launches {} (run's shipments {}), ships {}, rows in{}+sp{}, processors {}, Insight {}, talents {}, AEGIS paid {} | {}",
        tl.map_or(0, |t| t.number),
        g.career.run_number,
        g.run.day,
        tl.map_or(0, |t| t.day),
        g.amount("credits").floor_int(),
        g.run.stats.credits_earned.floor_int(),
        g.amount("science").floor_int(),
        g.run.stats.produced.get("science").map_or(0, |x| x.floor_int()),
        tl.map_or(0, |t| t.earth_tech_made.floor_int()),
        g.run.stats.produced.get("earth_tech_points").map_or(0, |x| x.floor_int()),
        g.run.research.iter().map(|x| x.as_str()).collect::<Vec<_>>().join("+"),
        g.amount("boredom").floor_int(),
        g.amount("energy").floor_int(),
        g.amount("regolith").floor_int(),
        g.amount("he3").floor_int(),
        hh_core::modules::ideology::rank(r, g, "nationalist"),
        hh_core::modules::ideology::score(g, "nationalist").floor_int(),
        tl.map_or(0, |t| (hh_core::modules::scouts::fill(r, &t.swarm) * Fx::from_int(100)).floor_int()),
        tl.map_or(0, |t| t.launches.floor_int()),
        g.run.stats.shipments,
        tl.map_or(0, |t| t.swarm.ships.len()),
        hh_core::modules::earth_tech::rows_reached(g, "industry"),
        hh_core::modules::earth_tech::rows_reached(g, "space"),
        g.amount("processors").floor_int(),
        g.amount("insight").floor_int(),
        hh_core::modules::cortex::spent(&g.career.cortex),
        aegis_paid(g),
        owned.join(", ")
    )
}

/// (345) `--trace-table`'s header, and a run as one short row: timeline, run and day, credits
/// earned, Earth Tech made (the timeline's, then the run's), the Nationalist rank, alert,
/// launches (the timeline's) and shipments (the run's), ships, the Industry and Aerospace
/// rows, Insight.
pub const ROW_HEAD: &str =
    "  t  run   day   earned   ET tl/run      N  alert  launches  shipments  ships  rows in+sp  Insight";

fn run_row(r: &Rules, g: &hh_core::GameState) -> String {
    let tl = g.saga.timeline.as_ref();
    format!(
        "{:>3} {:>4} {:>5} {:>8} {:>7}/{:<6} {:>2} {:>5}% {:>9} {:>10} {:>6} {:>7}+{:<3} {:>8}",
        tl.map_or(0, |t| t.number),
        g.career.run_number,
        g.run.day,
        g.run.stats.credits_earned.floor_int(),
        tl.map_or(0, |t| t.earth_tech_made.floor_int()),
        g.run.stats.produced.get("earth_tech_points").map_or(0, |x| x.floor_int()),
        hh_core::modules::ideology::rank(r, g, "nationalist"),
        tl.map_or(0, |t| (hh_core::modules::scouts::fill(r, &t.swarm) * Fx::from_int(100)).floor_int()),
        tl.map_or(0, |t| t.launches.floor_int()),
        g.run.stats.shipments,
        tl.map_or(0, |t| t.swarm.ships.len()),
        hh_core::modules::earth_tech::rows_reached(g, "industry"),
        hh_core::modules::earth_tech::rows_reached(g, "space"),
        g.amount("insight").floor_int(),
    )
}

/// AEGIS's progress, each cost paid so far (`-` when nothing is paid or it is done).
fn aegis_paid(g: &hh_core::GameState) -> String {
    let c = hh_core::content::content();
    let Some(p) = c.project("aegis") else { return "-".into() };
    if hh_core::modules::projects::completed(g, "aegis") {
        return "done".into();
    }
    match hh_core::modules::projects::progress(g, p) {
        Some(m) if !m.is_empty() => {
            m.iter().map(|(k, v)| format!("{k} {}", v.floor_int())).collect::<Vec<_>>().join(" ")
        }
        _ => "-".into(),
    }
}

impl Watcher {
    /// The hand-over, once Act 2's first run has started.
    fn hand_over_now(&mut self, s: &mut Session) -> Result<(), String> {
        if !self.reference && self.granted.is_none() && act2(&s.state) {
            self.hand_over_here(s)?;
        } else if self.reference && self.granted_reference && self.granted.is_none() && act2(&s.state) {
            // `--reference --granted`: the generalist plays on with the new start's unlocks.
            self.granted = Some(grant(&mut s.state, false));
            self.start = Some((s.state.tick, s.state.saga.timeline.as_ref().map_or(0, |t| t.number)));
        }
        Ok(())
    }

    /// The hand-over, whatever the run (533: `--from`, a timeline's first run, before any retirement).
    fn hand_over_here(&mut self, s: &mut Session) -> Result<(), String> {
        let without: Vec<&str> = self.without.iter().map(String::as_str).collect();
        self.granted = Some(hand_over(&s.rules, &mut s.state, &self.set, self.old_start, &without)?);
        self.start = Some((s.state.tick, s.state.saga.timeline.as_ref().map_or(0, |t| t.number)));
        self.handed.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// (328) The entries earned so far (each when first seen) and each entry's best
    /// standing while it can still be earned. Read before each tick and once after the
    /// last, so the state a tick leaves is seen; a retirement inside a tick swaps the run
    /// before the next read, so a run's last day goes unread by `bests:`.
    fn watch_achievements(&mut self, s: &Session) {
        let g = &s.state;
        let tl = g.saga.timeline.as_ref().map_or(0, |t| t.number);
        let here = format!("t{tl} r{} d{}", g.career.run_number, g.run.day);
        if g.career.achievements.len() > self.earned.len() {
            let place = if self.at.0 != 0 && self.at.0 != tl { &self.at.1 } else { &here };
            for id in &g.career.achievements {
                if !self.earned.iter().any(|e| e.split(' ').next() == Some(id.as_str())) {
                    self.earned.push(format!("{id} {place}"));
                }
            }
        }
        self.at = (tl, here);
        // 533: the chronicle reads them by timeline.
        if self.resumed {
            return;
        }
        for a in &hh_core::content::content().achievements {
            if achievements::closed(&s.rules, g, a).is_some() {
                continue;
            }
            if let Some((have, target)) = achievements::standing(&s.rules, g, &a.condition) {
                let b = self.best.entry(a.id.as_str()).or_insert((have, target));
                b.0 = b.0.max(have);
            }
        }
    }
}

impl Watch for Watcher {
    fn before(&mut self, p: &mut Player) {
        self.chron.before(p)
    }
    fn acted(&mut self, p: &mut Player, agent: &dyn Agent) {
        self.chron.acted(p, agent)
    }
    /// A run the player retired at a look ends between ticks, so `tick` never sees its run
    /// number change: its trace line goes here (322), never forced.
    fn retired(&mut self, p: &mut Player) {
        let on = self.granted.is_some() || (self.reference && act2(p.state()));
        if let Some(tr) = self.trace.as_mut().filter(|_| on) {
            let line = std::mem::take(&mut tr.1);
            if !line.is_empty() {
                tr.0.push(line);
            }
        }
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        self.hand_over_now(s)?;
        // Act 2 under way: the set handed over, or the yardstick past Act 1.
        let on = self.granted.is_some() || (self.reference && act2(&s.state));
        // 328: the achievement entries, each when first earned.
        if on {
            self.watch_achievements(s);
        }
        if on && s.state.tick.is_multiple_of(10) {
            let g = &s.state;
            for p in &g.run.programs {
                if let Some(l) = g.career.library.iter().find(|l| !p.entries.is_empty() && l.entries == p.entries) {
                    self.now.tabs.insert(l.name.clone());
                }
            }
            if let Some(l) = (0..g.career.talents.len()).find(|&i| hh_core::modules::cortex::following(g, i as u32)) {
                self.now.cortex.insert(g.career.talents[l].name.clone());
            }
            if hh_core::modules::earth_tech::active(g) {
                self.now.funnel.insert(g.saga.earth_tech.funnel);
                self.now.focus.extend(g.saga.earth_tech.ticked.iter().cloned());
            }
            if hh_core::modules::cortex::unlocked(g) {
                self.now.points = self.now.points.max(hh_core::modules::cortex::points(&s.rules, g).earned);
            }
            if self.meta.is_none() && prog::meta_open(g) {
                self.meta = Some((g.saga.timeline.as_ref().map_or(0, |t| t.number), g.career.run_number));
            }
        }
        if let Some(tr) = self.trace.as_mut().filter(|_| on) {
            if s.state.tick.is_multiple_of(10) {
                tr.1 = if self.table { run_row(&s.rules, &s.state) } else { run_line(&s.rules, &s.state) };
            }
        }
        if let Some(tr) = self.trace.as_mut().filter(|_| on && !self.table) {
            if s.state.run.day == 300 {
                // Mid-run: the lines locked now, and why (what walls a run in).
                let g = &s.state;
                let mut locked = BTreeSet::new();
                for p in &g.run.programs {
                    for e in &p.entries {
                        if let Some(why) = prog::locked(&s.rules, g, e) {
                            locked.insert(format!("{} ({why})", hh_core::program_text::entry_text(e)));
                        }
                    }
                }
                tr.0.push(format!("  day 300 research {}; locked: {}", join(&g.run.research), join(&locked)));
            }
            // (436) A run's first days: each tab's processors and the runs its line took that
            // day, and those left free (a processor idle at a run's start shows here).
            if s.state.run.day <= START_DAYS {
                let g = &s.state;
                let tabs: Vec<String> = g
                    .run
                    .programs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.processors > 0)
                    .map(|(i, p)| {
                        let ran = g.run.today.steps.get(&(i as u32)).map_or(0, |t| t.taken);
                        format!("{} {} (ran {ran})", hh_core::state::slot_letter(i as u32), p.processors)
                    })
                    .collect();
                tr.0.push(format!("  day {} seats: {}; free {}", g.run.day, tabs.join(", "), prog::free(g)));
            }
            if matches!(s.state.run.day, 100 | 300 | 600) {
                tr.0.push(format!("  {}", run_line(&s.rules, &s.state)));
            }
            // (519) The days after: the lines that ran, stocks beside them (what a stalled tab turns over).
            if (601..=601 + LINE_DAYS).contains(&s.state.run.day) {
                let v = s.rules.view(&s.state);
                let ran: Vec<String> = v
                    .programs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.processors > 0)
                    .flat_map(|(i, p)| {
                        p.entries.iter().zip(&p.outcomes).zip(&p.shorts).filter_map(move |((e, o), sh)| {
                            let o = o.as_ref()?;
                            let short = sh.as_ref().map_or(String::new(), |x| format!(" short {x:?}"));
                            let line = hh_core::program_text::entry_text(e);
                            Some(format!("{} {line} = {o:?}{short}", hh_core::state::slot_letter(i as u32)))
                        })
                    })
                    .collect();
                let have = |r: &str| s.state.amount(r).floor_int();
                let stocks: Vec<String> = ["credits", "energy", "titanium", "regolith", "he3", "propellant"]
                    .iter()
                    .map(|r| format!("{r} {}", have(r)))
                    .collect();
                tr.0.push(format!("    day {}: {} | {}", v.day, stocks.join(" "), ran.join("; ")));
            }
            // Each tab's lines and what they did today (a stall's cause), mid-run.
            if s.state.run.day == 600 {
                let v = s.rules.view(&s.state);
                for (i, p) in v.programs.iter().enumerate().filter(|(_, p)| p.processors > 0) {
                    let lines: Vec<String> = p
                        .entries
                        .iter()
                        .zip(&p.outcomes)
                        .zip(&p.shorts)
                        .map(|((e, o), sh)| {
                            let short = sh.as_ref().map_or(String::new(), |x| format!(" short {x:?}"));
                            format!("{} = {o:?}{short}", hh_core::program_text::entry_text(e))
                        })
                        .collect();
                    tr.0.push(format!(
                        "    tab {i} ({} of {} running, {} in all): {}",
                        p.running,
                        p.processors,
                        v.processors,
                        lines.join(" | ")
                    ));
                }
            }
        }
        let (ended, run) = (s.state.saga.ended, s.state.career.run_number);
        self.chron.tick(s)?;
        // Act 1's last run ended on this tick: hand over before anyone looks at the new run.
        self.hand_over_now(s)?;
        if let Some(tr) = self.trace.as_mut().filter(|_| s.state.career.run_number != run && on) {
            let forced = s.state.career.last_run.as_ref().is_some_and(|l| l.forced);
            let line = format!("{}{}", std::mem::take(&mut tr.1), if forced { " (forced)" } else { "" });
            tr.0.push(line);
        }
        if s.state.saga.ended > ended {
            let rec = hh_core::modules::timeline::records(&s.rules, &s.state);
            let mut sp = std::mem::take(&mut self.now);
            (sp.et_record, sp.insight_record) = (rec.earth_tech.value, rec.insight.value);
            self.done.push(sp);
            if let Some((stop, seed)) = &self.stop {
                // Its score: the won timeline's number, else at best the next one's.
                let falls = self.chron.falls();
                let won = falls.iter().find(|f| f.end.outcome == "won").map(|f| f.end.number);
                let next = falls.last().map_or(1, |f| f.end.number + 1);
                stop.bound(*seed, won.unwrap_or(next.min(self.chron.want() + 1)));
            }
        }
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        self.chron.done(s)
            || self.stop.as_ref().is_some_and(|(stop, _)| stop.stopped())
            || self.until.is_some_and(|id| has_earned(&self.earned, id))
    }
}

/// One career's result.
pub struct Played {
    pub seed: u64,
    pub falls: Vec<Fall>,
    pub specialty: Vec<Specialty>,
    pub granted: Vec<&'static str>,
    pub start: Option<(u64, u32)>,
    pub meta: Option<(u32, u32)>,
    /// `--trace`: each run's line.
    pub runs: Vec<String>,
    /// `--trace-table` (345): `runs` are table rows.
    pub table: bool,
    pub ticks: u64,
    pub wall_s: f64,
    /// `--stop-losing` cut it short (or it never began).
    pub stopped: bool,
    /// (513) Where it stopped, when it ran out of ticks before its own end.
    pub short: Option<crate::timelines::Stopped>,
    /// (328) The achievement entries earned after the hand-over, in order: `id t<timeline>
    /// r<run> d<day>` (an entry earned before it, in an Act 2 run the generalist played,
    /// is left out).
    pub achievements: Vec<String>,
    /// (328) Each entry's best standing while it could be earned, `id have/target` (`id*`:
    /// earned).
    pub bests: Vec<String>,
    /// (533) `--from`: each entry's best standing by timeline, as `timelines --json` reads it.
    pub by_timeline: Vec<(String, u32, Fx)>,
    /// (533) `--from`: the timelines the state had ended and the entries it held.
    pub before: u32,
    pub held: Vec<String>,
}

/// (345) `--json`: a career's falls as `timelines --json` writes them (each wave's ratio and
/// Earth's strength, the fleet, the records), its score and the entries: what the text's
/// regex readers dug out of `report`.
#[derive(Debug, serde::Serialize)]
pub struct CareerJson<'a> {
    pub seed: u64,
    pub score: u32,
    pub falls: &'a [Fall],
    pub achievements: &'a [String],
    pub bests: &'a [String],
    /// (533) `--from`: each entry's best standing by timeline: entry, timeline, best.
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub by_timeline: &'a [(String, u32, Fx)],
    /// Where it ran out of ticks before its last timeline ended, if it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<&'a crate::timelines::Stopped>,
}

impl Played {
    /// (345) The career as `--json` writes it, `score` the read's.
    pub fn json(&self, score: u32) -> CareerJson<'_> {
        CareerJson {
            seed: self.seed,
            score,
            falls: &self.falls,
            achievements: &self.achievements,
            bests: &self.bests,
            by_timeline: &self.by_timeline,
            short: self.short.as_ref(),
        }
    }

    /// The timeline the mothership was destroyed in (counted from the hand-over's), if any.
    pub fn won(&self) -> Option<u32> {
        self.falls.iter().find(|f| f.end.outcome == "won").map(|f| f.end.number)
    }
}

/// What a career starts Act 2 with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// 296's: every programming unlock and Artificial Cognition's permanent one.
    New,
    /// `--old-start`: 294's, Programming and Conditional Logic only (Metaprogramming's lines by hand until
    /// it is bought).
    Old,
    /// `--reference --granted`: the generalist plays on, given the new start's unlocks.
    Granted,
}

/// How a career is played: its length and what it starts Act 2 with.
#[derive(Debug, Clone)]
pub struct Opts {
    /// Timelines at most (it stops at the first win), and a tick bound.
    pub want: u32,
    pub max_ticks: u64,
    /// `--trace`: a line per run, and each tab's processors on a run's first days (436).
    pub trace: bool,
    /// `--trace-table` (345): with `trace`, each run as a short row.
    pub table: bool,
    /// `--reference`: the generalist plays on.
    pub reference: bool,
    pub start: Start,
    /// `--without`: flags of the new start left out.
    pub without: Vec<String>,
    /// `--stop-losing`: the shared bar (none: every career plays out).
    pub stop_losing: Option<Arc<StopLosing>>,
    /// `--knobs` (345): more of the generalist's knobs, for the Act 1 player and, with
    /// `--reference`, the one that plays on (empty: none).
    pub knobs: String,
    /// `--save DIR` (366): each career's state as it stops, written to `DIR/<seed>.json`
    /// (`timelines --from` plays on from it).
    pub save: Option<String>,
    /// `--from STATE` (533): the saved state the set takes over, in place of a new game.
    pub from: Option<String>,
    /// Tests only (547): the career stops once this achievement entry is earned.
    pub until: Option<&'static str>,
}

/// Plays one career: the generalist to Act 2, then the set, through `want` timelines or the
/// first win.
pub fn career(config: &hh_core::Config, seed: u64, set: &Set, o: &Opts) -> Result<Played, String> {
    let Opts {
        want,
        max_ticks,
        trace,
        table,
        reference,
        start,
        ref without,
        ref stop_losing,
        ref knobs,
        ref save,
        ref from,
        until,
    } = *o;
    #[cfg(not(target_arch = "wasm32"))]
    let clock = std::time::Instant::now();
    let frozen = crate::timelines::Frozen { from: from.clone(), ..Default::default() };
    let (mut s, want) = crate::timelines::start(config, seed, want, &frozen)?;
    let before = s.state.saga.ended;
    if stop_losing.as_ref().is_some_and(|x| x.stopped()) {
        // Stopped before it began.
        return Ok(Played {
            seed,
            falls: Vec::new(),
            specialty: Vec::new(),
            granted: Vec::new(),
            start: None,
            meta: None,
            runs: Vec::new(),
            table,
            ticks: 0,
            wall_s: 0.0,
            stopped: true,
            short: None,
            achievements: Vec::new(),
            bests: Vec::new(),
            by_timeline: Vec::new(),
            before: 0,
            held: Vec::new(),
        });
    }
    let handed = Arc::new(AtomicBool::new(false));
    let mut spec = agents::skilled(None);
    agents::add_knobs(&mut spec, knobs);
    let mut agent = HandsFree {
        generalist: agents::build(&spec, seed)?,
        startup: set.programs[0].name.clone(),
        handed: handed.clone(),
        loaded: None,
        marked: false,
        buys: start == Start::Old,
        reference,
        plain: set.plain() && !reference,
    };
    let mut w = Watcher {
        chron: if from.is_some() { Chronicle::resumed(&s, want) } else { Chronicle::new(&s, want, true) },
        set: set.clone(),
        handed,
        granted: None,
        start: None,
        meta: None,
        now: Specialty::default(),
        done: Vec::new(),
        trace: trace.then(Default::default),
        table,
        reference,
        old_start: start == Start::Old || set.plain(),
        granted_reference: start == Start::Granted,
        without: without.clone(),
        stop: stop_losing.clone().map(|x| (x, seed)),
        earned: Vec::new(),
        best: BTreeMap::new(),
        at: (0, String::new()),
        resumed: from.is_some(),
        until,
    };
    // 533: entries the state already held are not the set's.
    let held = s.state.career.achievements.clone();
    if from.is_some() {
        // The funnel the last player left open would send every lab's science to Earth: a player
        // setting up a run for one entry closes it first.
        s.state.saga.earth_tech.funnel = 0;
        w.hand_over_here(&mut s)?;
    }
    drive(&mut s, &mut agent, max_ticks, &mut w)?;
    if let Some(dir) = save {
        let f = format!("{dir}/{seed}.json");
        std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(&f, s.state.to_json()))
            .map_err(|e| format!("--save {f}: {e} (a local read only: a farm's workers write no files)"))?;
    }
    // 328: what the last tick earned.
    if w.granted.is_some() || (w.reference && act2(&s.state)) {
        w.watch_achievements(&s);
    }
    // Ended by the bar, not by its own end.
    let stopped = w.stop.as_ref().is_some_and(|(x, _)| x.stopped()) && !w.chron.done(&s);
    let ended_at = (!stopped && !w.chron.done(&s))
        .then(|| crate::timelines::Stopped::at(&s, w.chron.falls().len(), w.chron.want()));
    #[cfg(not(target_arch = "wasm32"))]
    let wall_s = clock.elapsed().as_secs_f64();
    #[cfg(target_arch = "wasm32")]
    let wall_s = 0.0;
    Ok(Played {
        seed,
        falls: w.chron.falls().to_vec(),
        specialty: w.done,
        granted: w.granted.unwrap_or_default(),
        start: w.start,
        meta: w.meta,
        runs: w.trace.map(|t| t.0).unwrap_or_default(),
        table,
        ticks: s.state.tick,
        wall_s,
        stopped,
        short: ended_at,
        bests: w
            .best
            .iter()
            .map(|(id, (have, target))| {
                let star = if has_earned(&w.earned, id) { "*" } else { "" };
                format!("{id}{star} {}/{}", short(*have), short(*target))
            })
            .collect(),
        achievements: w
            .earned
            .into_iter()
            .filter(|e| !e.split(' ').next().is_some_and(|id| held.contains(id)))
            .collect(),
        by_timeline: w.chron.bests(),
        before,
        held: held.into_iter().collect(),
    })
}

/// A `handsfree` read: its options, parsed, and what they load.
pub struct Read {
    pub seeds: Vec<u64>,
    pub threads: usize,
    pub threads_given: bool,
    pub quiet: bool,
    /// `--json` (345): a JSON line a career (`CareerJson`); in a farm record, beside the text.
    pub json: bool,
    pub set: Set,
    pub config: hh_core::Config,
    pub rules: Rules,
    pub opts: Opts,
}

impl Read {
    /// The set, unless `--reference` (the generalist's own play).
    pub fn shown_set(&self) -> Option<&Set> {
        (!self.opts.reference).then_some(&self.set)
    }

    /// The score lines' length text.
    pub fn length(&self) -> String {
        length_text(self.shown_set())
    }

    /// A career's score: the timeline of its win (`--from`: counted from the state), else `want + 1`.
    pub fn score(&self, c: &Played) -> u32 {
        c.won().map_or(self.opts.want + 1, |tl| tl - c.before)
    }
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some(r) = parse(args)? else { return Ok(USAGE.into()) };
    let (seeds, want, opts) = (&r.seeds, r.opts.want, &r.opts);
    let results: Vec<Result<Played, String>> =
        crate::pool::par_map(seeds.len(), r.threads, |j| career(&r.config, seeds[j], &r.set, opts));
    let mut t = String::new();
    let mut scores = Vec::new();
    let mut stopped = Vec::new();
    for c in results {
        let c = c.map_err(Fail::Check)?;
        if c.stopped {
            stopped.push(c.seed);
            let n = c.falls.len();
            let s = if n == 1 { "" } else { "s" };
            let _ = writeln!(t, "seed {}: stopped by --stop-losing after {n} timeline{s} ended", c.seed);
            continue;
        }
        scores.push(r.score(&c));
        if r.json {
            t.push_str(&serde_json::to_string(&c.json(r.score(&c))).expect("a career serializes"));
            t.push('\n');
            continue;
        }
        t.push_str(&report(&r.rules, &c, r.shown_set(), r.quiet, true));
        if let Some(x) = &c.short {
            let _ = writeln!(t, "seed {}: ran out of ticks: {}", c.seed, x.line());
        }
    }
    if let Some(x) = opts.stop_losing.as_ref().filter(|x| x.stopped()) {
        let _ = writeln!(
            t,
            "stopped by --stop-losing {}: the mean score is at least {:.2} over {} seeds; seeds {} cut short or not begun",
            x.bar,
            x.mean(),
            seeds.len(),
            join(&stopped)
        );
        return Ok(t);
    }
    if seeds.len() > 1 && !r.json {
        t.push_str(&mean_line(&scores, want + 1, &r.length()));
    }
    Ok(t)
}

/// `handsfree`'s options, the set and config loaded; `None` for `help`.
pub fn parse(args: &[String]) -> Result<Option<Read>, Fail> {
    let (mut seeds, mut want, mut threads, mut quiet, mut trace) = (vec![1u64], 20u32, 1usize, false, false);
    let (mut json, mut table) = (false, false);
    let mut threads_given = false;
    let (mut reference, mut old_start, mut granted) = (false, false, false);
    let mut config_path = BASELINE.to_string();
    let mut without: Vec<String> = Vec::new();
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut stop_bar: Option<f64> = None;
    let mut dir = DIR.to_string();
    let mut knobs = String::new();
    let (mut save, mut from) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: &str| crate::number(a, v.trim());
        match a.as_str() {
            "--seed" => seeds = vec![num(&val()?)?],
            "--seeds" => seeds = val()?.split(',').map(num).collect::<Result<_, _>>()?,
            // 0 played nothing and scored every seed 1, a timeline-1 win (322).
            "--timelines" => {
                want = u32::try_from(num(&val()?)?)
                    .ok()
                    .filter(|&w| w >= 1)
                    .ok_or_else(|| Fail::Usage(format!("{a}: 1 or more")))?
            }
            "--threads" => (threads, threads_given) = (num(&val()?)?.max(1) as usize, true),
            "--programs" => dir = val()?,
            "--quiet" => quiet = true,
            "--json" => json = true,
            "--trace" => trace = true,
            "--trace-table" => (trace, table) = (true, true),
            "--reference" => reference = true,
            "--old-start" => old_start = true,
            "--granted" => granted = true,
            "--config" => config_path = val()?,
            "--knobs" => knobs = val()?,
            "--save" => save = Some(val()?),
            "--from" => from = Some(val()?),
            "--without" => without = val()?.split(',').map(|s| s.trim().to_string()).collect(),
            // 328: a loadout search's axes: the set's variables at other start values.
            "--vars" => {
                for kv in val()?.split(',').filter(|s| !s.trim().is_empty()) {
                    let (k, v) =
                        kv.split_once('=').ok_or_else(|| Fail::Usage(format!("{a}: NAME=VALUE, got {kv:?}")))?;
                    vars.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
            "--stop-losing" => {
                let v = val()?;
                stop_bar = Some(
                    v.trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|x| x.is_finite())
                        .ok_or_else(|| Fail::Usage(format!("{a}: not a number: {v}")))?,
                )
            }
            "help" | "--help" => return Ok(None),
            s => return usage(format!("handsfree: unknown argument {s}")),
        }
    }
    if granted && !reference {
        return usage("handsfree: --granted goes with --reference");
    }
    if old_start && reference {
        return usage("handsfree: --old-start is the programs' start, not the reference's");
    }
    let start = if old_start {
        Start::Old
    } else if granted {
        Start::Granted
    } else {
        Start::New
    };
    const PARTS: [&str; 2] = [prog::META_FLAG, hh_core::modules::cortex::UNLOCK_FLAG];
    if let Some(w) = without.iter().find(|w| !PARTS.contains(&w.as_str())) {
        return usage(format!("handsfree: --without {w}: one of {}", PARTS.join(", ")));
    }
    if !without.is_empty() && (start != Start::New || reference) {
        return usage("handsfree: --without leaves parts out of the new start only");
    }
    if from.is_some() && (config_path != BASELINE || stop_bar.is_some()) {
        return usage("handsfree: --from plays a state on its own config and has no score to stop at (no --config, no --stop-losing)");
    }
    if from.is_some() && (reference || old_start) {
        return usage("handsfree: --from hands a saved state to the set (the generalist's own: timelines --from)");
    }
    let mut set = read_set(&dir).map_err(Fail::Usage)?;
    set.override_vars(&vars).map_err(Fail::Usage)?;
    if set.plain() && (old_start || !without.is_empty()) {
        return usage("handsfree: a @plain set has its own start (no --old-start or --without)");
    }
    let config = load_config(&config_path)?;
    let rules = Rules::new(&config).map_err(Fail::Check)?;
    let stop_losing = stop_bar.map(|bar| Arc::new(StopLosing::new(bar, &seeds)));
    let opts = Opts {
        want,
        max_ticks: 4_000_000,
        trace,
        table,
        reference,
        start,
        without,
        stop_losing,
        knobs,
        save,
        from,
        until: None,
    };
    Ok(Some(Read { seeds, threads, threads_given, quiet, json, set, config, rules, opts }))
}

/// A standing for the `bests:` line: whole numbers bare, others to two places.
fn short(v: Fx) -> String {
    if v == Fx::from_int(v.floor_int()) {
        v.floor_int().to_string()
    } else {
        format!("{:.2}", v.to_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notes, directives and indents read; an unknown directive is refused.
    #[test]
    fn a_program_file_reads() {
        let (p, startup) = parse_program(
            "x",
            "@startup\n@cortex a, b#1\n# a note\n\nif credits > 5  # trailing note\n  10x cloud_compute\nretire\n",
        )
        .unwrap();
        assert!(startup);
        assert_eq!(p.cortex, Some(vec!["a".to_string(), "b#1".to_string()]));
        assert_eq!(p.lines, 3);
        assert_eq!(p.entries.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 1, 0]);
        assert!(parse_program("x", "@nope\n").is_err());
        // 440: the entries a set is for, by content id.
        let (p, _) = parse_program("x", "@targets railgun, iron_wall\nretire\n").unwrap();
        assert_eq!(p.targets, ["railgun", "iron_wall"]);
        assert!(parse_program("x", "@targets Railgun\n").unwrap_err().contains("no achievement"));
        // 524: `var` lines declare the set's variables and aren't counted; `--vars` overrides them.
        let text = "@startup\nvar RESERVE = 3000\nvar GOOD = titanium\nRESERVE = 9\nretire\n";
        let (p, _) = parse_program("y", text).unwrap();
        let number = |n| hh_core::state::VarValue::Number(Fx::from_int(n));
        let vars = prog::variables::var_lines(&p.entries);
        assert_eq!((vars[0].line, vars[0].name.as_str(), &vars[0].value), (0, "RESERVE", &number(3000)));
        assert_eq!((vars.len(), p.entries.len(), p.lines), (2, 4, 2));
        assert!(parse_program("y", "retire\nvar RESERVE = 3000\n").unwrap_err().contains("below"));
        let mut set = Set { programs: vec![p] };
        set.override_vars(&[("RESERVE".into(), "5".into()), ("GOOD".into(), "he3".into())]).unwrap();
        assert_eq!(prog::variables::var_lines(&set.programs[0].entries)[0].value, number(5));
        assert!(set.override_vars(&[("NOPE".into(), "1".into())]).is_err());
        assert!(set.override_vars(&[("GOOD".into(), "1".into())]).is_err());
    }

    /// The shipped set reads, its startup program first, and every program it loads is in it.
    #[test]
    fn the_shipped_set_reads_and_loads_only_its_own_programs() {
        let set = read_set(&format!("../../{DIR}")).unwrap();
        assert_eq!(set.programs[0].name, "hypervisor");
        let names: BTreeSet<&str> = set.programs.iter().map(|p| p.name.as_str()).collect();
        for p in &set.programs {
            for e in &p.entries {
                if let Op::Act { verb: Verb::LoadProgram, target: Some(t), .. } = &e.op {
                    assert!(names.contains(t.as_str()), "{}: loads {t}, not in the set", p.name);
                }
            }
        }
        assert!(set.length() > 0);
        opens_in_turn(&set);
    }

    /// (449) The set's saved talent setups each open in turn, so none waits on a talent it
    /// doesn't reach.
    fn opens_in_turn(set: &Set) {
        for p in &set.programs {
            let order = p.cortex.iter().flatten().map(String::as_str);
            assert_eq!(crate::agents::generalist::cases::first_stuck(order), None, "{}", p.name);
        }
    }

    /// (440) `@include NAME` puts `NAME.txt`'s lines, from the folder above the set's, in its place.
    #[test]
    fn a_set_includes_the_lines_it_shares() {
        let tree = crate::files::Tree(
            [
                ("configs/s/open.txt", "# shared\nassign processors 2 1\nidle"),
                ("configs/s/one/hyper.txt", "@startup\n@include open\n\nretire\n"),
            ]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into(),
        );
        crate::files::with_tree(Some(Arc::new(tree)), || {
            let lines: Vec<String> =
                read_set("configs/s/one/").unwrap().programs[0].entries.iter().map(Entry::describe).collect();
            assert_eq!(lines, ["assign_processors program B 1", "idle x1", "retire"]);
        });
    }

    /// (397) Every achievement program set (`configs/sim/achievements/<entry>/`, examples no
    /// routine read plays) still reads: its lines parse, one program is its startup and (524) the game
    /// takes it, every variable declared.
    #[test]
    fn every_achievement_set_reads() {
        let s = Session::new(&load_config(&format!("../../{BASELINE}")).unwrap(), 1, None).unwrap();
        let root = "../../configs/sim/achievements".to_string();
        let mut sets = 0;
        for d in std::fs::read_dir(&root).unwrap() {
            let d = d.unwrap().path();
            if d.is_dir() {
                let set = read_set(d.to_str().unwrap()).unwrap_or_else(|e| panic!("{}: {e}", d.display()));
                assert!(set.length() > 0, "{}", d.display());
                opens_in_turn(&set);
                assert!(set.targets().next().is_some(), "{}: no @targets", d.display());
                let mut g = s.state.clone();
                let taken = hand_over(&s.rules, &mut g, &set, set.plain(), &[]);
                assert!(taken.is_ok(), "{}: {taken:?}", d.display());
                // 532: a plain program holds no line Metaprogramming opens.
                let meta = |e: &&Entry| prog::locked(&s.rules, &g, e).as_deref() == Some(prog::META_LOCKED);
                if set.plain() {
                    assert_eq!(set.programs[0].entries.iter().find(meta), None, "{}", d.display());
                }
                sets += 1;
            }
        }
        assert!(sets > 10, "{sets} sets under {root}");
    }

    /// A new game played through `want` timelines at most, nothing printed, saved or added.
    fn quiet(want: u32) -> Opts {
        Opts {
            want,
            max_ticks: 4_000_000,
            trace: false,
            table: false,
            reference: false,
            start: Start::New,
            without: Vec::new(),
            stop_losing: None,
            knobs: String::new(),
            save: None,
            from: None,
            until: None,
        }
    }

    /// Where [`standing_order`] saves its career.
    const FROM: &str = "../../out/hh-sim-tests/from";

    /// Standing Order's plain program on seed 1 through timeline 1, saved in [`FROM`]: played once for
    /// the two tests that read it (547).
    fn standing_order() -> &'static Played {
        static C: std::sync::OnceLock<Played> = std::sync::OnceLock::new();
        C.get_or_init(|| {
            let config = load_config(&format!("../../{BASELINE}")).unwrap();
            let set = read_set("../../configs/sim/achievements/standing_order").unwrap();
            career(&config, 1, &set, &Opts { save: Some(FROM.to_string()), ..quiet(1) }).unwrap()
        })
    }

    /// (532) Each Hands-free runs entry but Platform Vote has its plain program, and that program earns
    /// it: placed on a run's first day in timeline 1, never touched again. Five careers side by side
    /// (slow lane), each stopped once its entry is earned but Standing Order's ([`standing_order`]).
    #[test]
    #[ignore = "slow lane: plays five careers into timeline 1 (~3 s)"]
    fn each_plain_program_earns_its_hands_free_run_entry() {
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let entries: Vec<_> = achievements::entries("hands_free_runs").filter(|e| e.id != "platform_vote").collect();
        let results = crate::pool::par_map(entries.len(), entries.len(), |i| {
            let id = entries[i].id.as_str();
            let set = read_set(&format!("../../configs/sim/achievements/{id}")).unwrap_or_else(|e| panic!("{e}"));
            assert!(set.plain() && set.targets().eq([id]), "{id}");
            let own;
            let c = if id == "standing_order" {
                standing_order()
            } else {
                own = career(&config, 1, &set, &Opts { until: Some(id), ..quiet(1) }).unwrap();
                &own
            };
            has_earned(&c.achievements, id).then_some(()).ok_or((id, c.bests.clone()))
        });
        let missed: Vec<_> = results.into_iter().filter_map(Result::err).collect();
        assert!(missed.is_empty(), "{missed:?}");
    }

    /// (537) Platform Vote's set earns it in a later timeline: a run's credits have to pay a rank-5 project
    /// whole, and a plain program's do not (experiments/results/537). It takes over the Mid-Act 2
    /// checkpoint's career on timeline 4's first day (547). That is one career, and a rules change can
    /// make any one miss (538: 5 of seeds 1-8 got there), so only if it does miss are 537's three medium
    /// careers played, two timelines and the set's third each (~24 s), one of which must earn it.
    #[test]
    #[ignore = "slow lane: a set plays into the Mid-Act 2 checkpoint's timeline (~2 s; it may rebuild stale checkpoints first)"]
    fn platform_votes_set_earns_it_in_a_later_timeline() {
        const ID: &str = "platform_vote";
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let set = read_set("../../configs/sim/achievements/platform_vote").unwrap();
        let dir = "../../out/hh-sim-tests/platform_vote".to_string();
        std::fs::create_dir_all(&dir).unwrap();
        let root = std::path::PathBuf::from("../..");
        crate::checkpoints::current(&root).unwrap();
        let cp = crate::checkpoints::load(&format!("../../{}", crate::checkpoints::DIR), "mid_act2").unwrap();
        let from = format!("{dir}/mid_act2.json");
        std::fs::write(&from, &cp.state).unwrap();
        let last = Opts { until: Some(ID), ..quiet(1) };
        let c = career(&config, 1, &set, &Opts { from: Some(from), ..last.clone() }).unwrap();
        assert!(!c.held.contains(&ID.to_string()), "the checkpoint's career earned it itself: this tells nothing");
        if has_earned(&c.achievements, ID) {
            return;
        }
        eprintln!("not earned from the checkpoint ({:?}): three medium careers", c.bests);
        let play = |seed: u64| {
            let knobs = format!("commit=1,{}", agents::MEDIUM_KNOBS);
            let first = Opts { reference: true, knobs: knobs.clone(), save: Some(dir.clone()), ..quiet(2) };
            career(&config, seed, &set, &first).unwrap();
            let from = Some(format!("{dir}/{{seed}}.json"));
            career(&config, seed, &set, &Opts { knobs, from, ..last.clone() }).unwrap()
        };
        let careers = crate::pool::par_map(3, 3, |i| play(i as u64 + 6));
        let earned = |c: &Played| has_earned(&c.achievements, ID);
        assert!(careers.iter().any(earned), "{:?}", careers.iter().map(|c| &c.bests).collect::<Vec<_>>());
    }

    /// (533) `--from`: a set takes over a saved career for one more timeline, on its first day, and
    /// what the career had earned is not the set's.
    #[test]
    #[ignore = "slow lane: plays timeline 1 and a set's timeline 2"]
    fn a_set_takes_over_a_saved_career() {
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let set = read_set("../../configs/sim/achievements/standing_order").unwrap();
        let before = standing_order();
        assert!(has_earned(&before.achievements, "standing_order"), "{:?}", before.achievements);
        let opts = Opts { from: Some(format!("{FROM}/{{seed}}.json")), ..quiet(1) };
        let after = career(&config, 1, &set, &opts).unwrap();
        assert!(!has_earned(&after.achievements, "standing_order"), "held already: {:?}", after.achievements);
        let best = |id: &str| after.by_timeline.iter().find(|(e, tl, _)| e.starts_with(id) && *tl == 2).map(|b| b.2);
        assert!(best("standing_order").is_some_and(|b| b >= Fx::from_int(10)), "{:?}", after.by_timeline);
    }

    /// (527) A program the startup one loads over its own tab may name the variables it declared.
    #[test]
    fn a_loaded_program_names_the_startup_ones_variables() {
        let s = Session::new(&load_config(&format!("../../{BASELINE}")).unwrap(), 1, None).unwrap();
        let programs =
            [("hyper", "@startup\nvar LAB = 0\nload \"economy\" into this"), ("economy", "if LAB = 1\n  idle")];
        let set = Set { programs: programs.map(|(n, t)| parse_program(n, t).unwrap().0).into() };
        let taken = hand_over(&s.rules, &mut s.state.clone(), &set, false, &[]);
        assert!(taken.is_ok(), "{taken:?}");
    }

    /// The new start owns every programming unlock and the Cortex (its free point too); the
    /// old start only Programming and Conditional Logic; nothing is granted twice.
    #[test]
    fn the_starts_grant_their_unlocks_once() {
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let mut s = Session::new(&config, 1, None).unwrap();
        let mut old = s.state.clone();
        assert_eq!(grant(&mut old, true), ["programming", prog::LOGIC_FLAG, prog::IF_FLAG]);
        assert!(!prog::meta_open(&old) && !hh_core::modules::cortex::unlocked(&old));
        assert_eq!(grant(&mut s.state, false).len(), 5);
        assert!(prog::meta_open(&s.state) && hh_core::modules::cortex::unlocked(&s.state));
        assert_eq!(hh_core::modules::cortex::bonus_points(&s.rules, &s.state), 1);
        assert!(grant(&mut s.state, false).is_empty(), "nothing is granted twice");
    }

    /// (509) The hand plays a several-tab `assign processors` line whole in one look, though the
    /// line takes its own tab's last processor.
    #[test]
    fn the_hand_plays_a_several_tab_line_whole() {
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let mut s = Session::new(&config, 1, None).unwrap();
        grant(&mut s.state, true);
        for (k, n) in [3, 0, 0, 1, 0].into_iter().enumerate() {
            s.state.run.programs[k].processors = n;
        }
        let read = hh_core::program_text::parse(&s.rules, &s.state, "assign processors A 0, C all, D 0");
        s.state.run.programs[0].entries = read.entries;
        let todo = hand_actions(&s.rules, &s.state);
        let set = |program, processors| Action::SetProcessors { program, processors };
        assert!(todo.len() == 3 && todo[2] == set(2, 4 + prog::free(&s.state)), "{todo:?}");
        assert!(todo.contains(&set(0, 0)) && todo.contains(&set(3, 0)), "{todo:?}");
    }
}
