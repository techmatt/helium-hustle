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
use hh_core::state::{Amount, CortexSetup, Entry, Loadout, Op, Reserve, TalentSetup, Verb};
use hh_core::{Action, Fx, Rules};

use crate::agents::{self, Agent, Player};
use crate::career::{drive, Watch};
use crate::timelines::{Chronicle, Fall};
use crate::{load_config, usage, Fail, BASELINE};

mod hand;
mod report;
mod set;
mod stop_losing;
mod trace;

use hand::*;
pub use report::*;
pub use set::*;
pub use stop_losing::StopLosing;
pub use trace::ROW_HEAD;
use trace::{rank_letters, run_line, run_row};

/// The shipped set's folder.
pub const DIR: &str = "configs/sim/handsfree";

pub const USAGE: &str = "\
  hh-sim handsfree [--programs DIR] [--seed S | --seeds A,B,...] [--timelines N] [--threads T] [--quiet] [--trace [--trace-days A-B] | --trace-table]
                   [--old-start | --reference [--granted]] [--config PATH] [--without metaprogramming,introspect]
                   [--stop-losing MEAN] [--vars NAME=V,...] [--knobs k=v,...] [--json] [--save DIR] [--from STATE]
                                                   the hands-free benchmark (294, 296; docs/handsfree.md): the programs in
                                                   DIR (default configs/sim/handsfree) play from Act 2's first run, owning
                                                   every programming unlock and the Cortex, until the mothership is
                                                   destroyed or N timelines (default 20) end; per timeline what it
                                                   specialized in, the records, the fleet and the arrival, the growth
                                                   table, then the score (timelines to the win) and the programs' length;
                                                   --quiet: the growth table and score lines only; --trace: a line per run, its first days' seats;
                                                   --trace-days A-B (553): --trace, its day-by-day lines on a run's days A to B
                                                   in place of 600 to 641;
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
/// `--trace` lists each tab's lines on these days of a run (519; `--trace-days`: others).
const LINE_DAYS: (u64, u64) = (600, 641);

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
    /// processor on it, none on the other tabs.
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
            // A run's start: the startup program into Program A, the other tabs emptied (549: a
            // new run keeps them). Processors as the game
            // starts a run (436): `start_processors` on A, the rest free for the set's own
            // `assign processors` lines. A new run has them so already; the hand-over's run,
            // which the generalist seated, is set to it.
            let first = self.loaded.is_none();
            self.loaded = Some(key);
            let at = prog::loadout_named(p.state(), Some(self.startup.as_str()))
                .expect("the startup program is in the library");
            let n = p.state().run.programs.len() as u32;
            for t in 1..n {
                let _ = p.apply(&Action::SetProcessors { program: t, processors: 0 });
                p.apply(&Action::SetProgram { program: t, entries: Vec::new() }).expect("an empty program is taken");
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
    /// The run days whose lines the trace lists, first and last.
    trace_days: (u64, u64),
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
            let (first, last) = self.trace_days;
            if matches!(s.state.run.day, 100 | 300) || s.state.run.day == first {
                tr.0.push(format!("  {}", run_line(&s.rules, &s.state)));
            }
            // (519) The days after: the lines that ran, stocks beside them (what a stalled tab turns over).
            if s.state.run.day > first && s.state.run.day <= last {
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
            if s.state.run.day == first {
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
    /// `--trace-days` (none: [`LINE_DAYS`]).
    pub trace_days: Option<(u64, u64)>,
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
        trace_days,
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
    // From a saved state (`--from`) `start` counts the timelines it had already ended too.
    let asked = want;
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
        trace_days: trace_days.unwrap_or(LINE_DAYS),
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
        // The funnel the last player left open would send Earth all the science nothing spends: a player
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
    let ended_at =
        (!stopped && !w.chron.done(&s)).then(|| crate::timelines::Stopped::at(&s, w.chron.falls().len(), asked));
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
    let mut trace_days = None;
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
            "--threads" => threads = num(&val()?)?.max(1) as usize,
            "--programs" => dir = val()?,
            "--quiet" => quiet = true,
            "--json" => json = true,
            "--trace" => trace = true,
            "--trace-table" => (trace, table) = (true, true),
            "--trace-days" => {
                let v = val()?;
                let (from, to) = v.split_once('-').unwrap_or((&v, &v));
                let days = (num(from)?, num(to)?);
                if days.0 > days.1 {
                    return usage(format!("{a}: A-B, A no later than B: got {v}"));
                }
                (trace, trace_days) = (true, Some(days));
            }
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
        trace_days,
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
    Ok(Some(Read { seeds, threads, quiet, json, set, config, rules, opts }))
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
mod tests;
