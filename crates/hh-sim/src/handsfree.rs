//! `hh-sim handsfree`: the hands-free benchmark (294; docs/handsfree.md). A set of saved
//! programs, one of them the startup program (the "hypervisor"), plays a career from Act
//! 2's first run until the mothership is destroyed; the score is the timelines it took.
//!
//! The player: the generalist plays from a new game through Act 1. At Act 2's first run
//! the set is put in the library (each program with the Cortex setup saved beside it),
//! Programming and Conditional Logic are owned (granted when the career lacks them), and
//! from then on:
//! - **before Bootstrap** the player's hand does only what Bootstrap's lines would do: it
//!   loads the startup program into Program A at each run's start, and at each look it plays
//!   the lines Bootstrap still locks, as if they were open: `focus`, `pick`, `send science`,
//!   `load cortex`, and every line of a locked `if` block reading the timeline, the run
//!   number or a `%` (the run day alone opens with `if` since 295) (its `load`, `assign processors`, `research` and `retire`
//!   lines; a command or a `build` in such a block is the program's own work and stays
//!   undone). As in the game, a tab without a processor runs nothing, an `if` locked for
//!   another reason (another Telemetry reading) skips both its bodies, and a line locked on
//!   its own for another reason stays undone;
//! - **once Bootstrap is built** it marks the startup program and takes no action at all.
//!
//! Player strategy, not rules: the programs are data (`configs/sim/handsfree/`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use hh_core::modules::programs as prog;
use hh_core::record::Session;
use hh_core::state::{Amount, Clause, Condition, CortexSetup, Entry, Join, Loadout, Op, Reading, Verb};
use hh_core::{Action, Fx, Rules};

use crate::agents::{self, Agent, Player};
use crate::career::{drive, Watch};
use crate::timelines::{Chronicle, Fall};
use crate::{load_config, usage, Fail, BASELINE};

/// The shipped set's folder.
pub const DIR: &str = "configs/sim/handsfree";

pub const USAGE: &str = "\
  hh-sim handsfree [--programs DIR] [--seed S | --seeds A,B,...] [--timelines N] [--threads T] [--quiet] [--trace] [--reference]
                                                   the hands-free benchmark (294, docs/handsfree.md): the programs in DIR
                                                   (default configs/sim/handsfree) play from Act 2's first run until the
                                                   mothership is destroyed or N timelines (default 20) end; per timeline
                                                   what it specialized in, the records, the fleet and the arrival, then the
                                                   score (timelines to the win) and the programs' length; --quiet: the
                                                   score lines only; --trace: a line per run; --reference: the generalist
                                                   plays on with no hand-over, scored the same way (the yardstick)
";

/// One saved program of the set: its name (the file's stem), lines and Cortex setup.
#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub entries: Vec<Entry>,
    pub cortex: Option<Vec<String>>,
    /// Statement lines (no notes, blanks or directives): the length the score reports.
    pub lines: usize,
}

/// The set: its programs, the startup one first.
#[derive(Debug, Clone)]
pub struct Set {
    pub programs: Vec<Program>,
}

impl Set {
    /// Every program's statement lines.
    pub fn length(&self) -> usize {
        self.programs.iter().map(|p| p.lines).sum()
    }
}

/// Reads one program file. Lines are the game's text form (`hh_core::program_text`, as a
/// loadout file's); a `#` opening the line or after a space starts a note; `@startup` marks the startup program; `@cortex a, b,
/// ...` is the Cortex setup saved with it, in order (`node`, `node#part`, a Theorem id).
pub fn parse_program(name: &str, text: &str) -> Result<(Program, bool), String> {
    let mut p = Program { name: name.to_string(), entries: Vec::new(), cortex: None, lines: 0 };
    let mut startup = false;
    for (n, raw) in text.lines().enumerate() {
        let at = |e: String| format!("{name} line {}: {e}", n + 1);
        // A note starts at a `#` opening the line or after a space (`b#1` is a Cortex part).
        let note = raw.char_indices().find(|&(i, ch)| ch == '#' && (i == 0 || raw[..i].ends_with(char::is_whitespace)));
        let t = raw[..note.map_or(raw.len(), |(i, _)| i)].trim_end();
        if t.trim().is_empty() {
            continue;
        }
        if let Some(d) = t.trim().strip_prefix('@') {
            match d.split_once(' ').map_or((d, ""), |(a, b)| (a, b.trim())) {
                ("startup", "") => startup = true,
                ("cortex", list) => {
                    p.cortex = Some(list.split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect())
                }
                _ => return Err(at(format!("unknown directive {t:?}"))),
            }
            continue;
        }
        let op = hh_core::program_text::parse_op(t.trim()).map_err(at)?;
        p.entries.push(Entry { op, indented: t.starts_with([' ', '\t']) });
        p.lines += 1;
    }
    Ok((p, startup))
}

/// No folder to read in wasm (295: `run` calls this on every target, so the wasm build
/// needs it to exist).
#[cfg(target_arch = "wasm32")]
pub fn read_set(dir: &str) -> Result<Set, String> {
    Err(format!("{dir}: no files to read in wasm"))
}

/// Reads a set's folder: every `*.txt`, exactly one marked `@startup`.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_set(dir: &str) -> Result<Set, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{dir}: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    files.sort();
    let mut programs = Vec::new();
    let mut first = None;
    for f in files {
        let name = f.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
        let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let (p, startup) = parse_program(&name, &text)?;
        if startup {
            if first.is_some() {
                return Err(format!("{dir}: two @startup programs"));
            }
            first = Some(programs.len());
        }
        programs.push(p);
    }
    let i = first.ok_or_else(|| format!("{dir}: no program marked @startup"))?;
    let s = programs.remove(i);
    programs.insert(0, s);
    Ok(Set { programs })
}

/// The hand-over at Act 2's first run (the watch's, before that run's first tick): the set
/// into the library (any earlier slots cleared, as a player tidying it), each setup beside
/// its program, and Programming and Conditional Logic owned. Returns what it granted.
/// A set the game would refuse (too many programs, a name too long, a program badly formed:
/// an `else` out of place, too many lines) is an error here, not a panic mid-career.
fn hand_over(r: &Rules, g: &mut hh_core::GameState, set: &Set) -> Result<Vec<&'static str>, String> {
    let pr = r.view(g);
    if set.programs.len() > pr.library_slots {
        return Err(format!("{} programs; the library holds {}", set.programs.len(), pr.library_slots));
    }
    for p in &set.programs {
        if p.name.chars().count() > pr.loadout_name_max {
            return Err(format!("{}: a program name is at most {} characters", p.name, pr.loadout_name_max));
        }
        prog::set_program(r, &mut g.clone(), 0, &p.entries).map_err(|e| format!("{}: {e}", p.name))?;
    }
    g.career.library = set
        .programs
        .iter()
        .map(|p| Loadout {
            name: p.name.clone(),
            entries: p.entries.clone(),
            cortex: p.cortex.as_ref().map(|order| CortexSetup { order: order.clone(), ..Default::default() }),
        })
        .collect();
    let mut granted = Vec::new();
    for f in ["programming", prog::LOGIC_FLAG, prog::IF_FLAG] {
        if !hh_core::modules::career::flag_set(g, f) {
            g.career.flags.insert(f.to_string());
            granted.push(f);
        }
    }
    Ok(granted)
}

/// Act 2's first run: Act 1 is over and a run has started since.
fn act2(g: &hh_core::GameState) -> bool {
    !hh_core::modules::career::act1(g) && g.career.retirements >= 1
}

/// A clause as Bootstrap would read it: the timeline, run and run day and `%` open (the
/// ruling's "branches reading the timeline, run or run day"). None: something else still locks
/// it (a reading Process Telemetry opens, say), and the game skips the line. An open reading
/// that reads nothing (no timeline yet, a resource with no cap) is a false clause, as in game.
fn clause_open(r: &Rules, g: &hh_core::GameState, c: &Clause) -> Option<bool> {
    let telemetry = hh_core::modules::research::opens_program_readings(g);
    let v = match c.reading {
        Reading::RunNumber => Some(Fx::from_int(i64::from(g.career.run_number))),
        Reading::Timeline => g.saga.timeline.as_ref().map(|t| Fx::from_int(i64::from(t.number))),
        Reading::RunDay => Some(Fx::from_int(g.run.day as i64)),
        _ if c.reading.researched() && !telemetry => return None,
        _ => prog::reading(r, g, &c.reading),
    };
    let Some(v) = v else { return Some(false) };
    let v = match c.modulo {
        Some(m) if m > 0 => Fx::from_int(v.floor_int().rem_euclid(i64::from(m))),
        _ => v,
    };
    Some(match c.cmp {
        hh_core::state::Cmp::Lt => v < c.value,
        hh_core::state::Cmp::Gt => v > c.value,
        hh_core::state::Cmp::Le => v <= c.value,
        hh_core::state::Cmp::Ge => v >= c.value,
        hh_core::state::Cmp::Eq => v == c.value,
    })
}

/// None: the condition is locked for a reason Bootstrap doesn't lift.
fn holds_open(r: &Rules, g: &hh_core::GameState, c: &Condition) -> Option<bool> {
    // A locked clause locks the whole line, whatever the other reads.
    let first = clause_open(r, g, &c.first)?;
    let Some(j) = &c.rest else { return Some(first) };
    let second = clause_open(r, g, &j.clause)?;
    Some(if j.join == Join::And { first && second } else { first || second })
}

fn bootstrap_verb(op: &Op) -> bool {
    matches!(op, Op::Act { verb: Verb::Focus | Verb::Pick | Verb::SendScience | Verb::LoadCortex, .. })
}

/// The first saved program named `name` (with a setup, for `load cortex`).
fn slot(g: &hh_core::GameState, name: &str, with_setup: bool) -> Option<u32> {
    let name = name.trim();
    let first = g.career.library.iter().position(|l| l.name == name && (!with_setup || l.cortex.is_some()));
    first.or_else(|| g.career.library.iter().position(|l| l.name == name)).map(|i| i as u32)
}

/// The action a line would take now, as Bootstrap's program would run it (none: done, or
/// nothing the hand does).
fn hand_action(r: &Rules, g: &hh_core::GameState, tab: u32, op: &Op) -> Option<Action> {
    let Op::Act { verb, target, tab: to, amount } = op else { return None };
    let target = target.as_deref();
    match verb {
        Verb::Focus => {
            let t = target?;
            let c = hh_core::content::content();
            let open: Vec<_> =
                c.earth_tech_tracks.iter().filter(|x| hh_core::modules::earth_tech::track_open(r, g, x)).collect();
            // A track not open yet: the game refuses the line and changes nothing.
            if !open.iter().any(|x| x.id == t) {
                return None;
            }
            // One tick at a time: the next look sees the rest.
            open.into_iter().find_map(|x| {
                let want = x.id == t;
                (g.saga.earth_tech.ticked.contains(&x.id) != want)
                    .then(|| Action::SetEarthTechTrack { track: x.id.clone(), on: want })
            })
        }
        Verb::Pick => {
            let part = target?;
            let c = hh_core::content::content();
            let row = c
                .earth_tech
                .iter()
                .find(|u| u.parts.iter().flatten().any(|p| p.id == part || p.name.eq_ignore_ascii_case(part)))?;
            if !hh_core::modules::earth_tech::waiting(g, row) {
                return None;
            }
            let p = row.parts.iter().flatten().find(|p| p.id == part || p.name.eq_ignore_ascii_case(part))?;
            Some(Action::EarthTechPick { upgrade: row.id.clone(), part: p.id.clone() })
        }
        Verb::SendScience => {
            let Some(Amount::N(n)) = amount else { return None };
            (hh_core::modules::earth_tech::active(g) && g.saga.earth_tech.funnel != *n)
                .then_some(Action::SetEarthTechFunnel { percent: *n })
        }
        Verb::LoadCortex => {
            let at = slot(g, target?, true)?;
            (!hh_core::modules::cortex::following(g, at)).then_some(Action::LoadCortex { loadout: at })
        }
        Verb::LoadProgram => {
            let at = slot(g, target?, false)?;
            let program = to.unwrap_or(tab);
            (!prog::holds_loadout(g, at, program)).then_some(Action::LoadLoadout { loadout: at, program })
        }
        Verb::AssignProcessors => {
            let program = to.unwrap_or(tab);
            let have = g.run.programs.get(program as usize)?.processors;
            let want = match amount {
                Some(Amount::N(n)) => *n,
                _ => have + prog::free(g),
            };
            (want != have).then_some(Action::SetProcessors { program, processors: want })
        }
        Verb::Research => {
            let mut id = target?;
            // `research cheapest`: the cheapest on sale, as the interpreter resolves it.
            if id == hh_core::modules::programs::CHEAPEST {
                id = hh_core::modules::research::cheapest(r, g)?.id.as_str();
            }
            (!g.run.research.contains(id)).then(|| Action::Research { research: id.to_string() })
        }
        Verb::Retire => Some(Action::Retire),
        _ => None,
    }
}

/// The actions the hand takes this look: per tab with a processor (a tab without one runs
/// nothing), in line order, each Bootstrap verb whose block runs now and every hand line of a
/// Bootstrap-locked `if` (or its `else`) that holds. An `if` something else locks skips both
/// bodies, as the game does.
fn hand_actions(r: &Rules, g: &hh_core::GameState) -> Vec<Action> {
    let mut out = Vec::new();
    for (tab, p) in g.run.programs.iter().enumerate().filter(|(_, p)| p.processors > 0) {
        let tab = tab as u32;
        // The open block: whether it runs now, whether the game locks it (so the hand plays
        // all its lines), and whether its `else` is skipped too.
        let mut block: Option<(bool, bool, bool)> = None;
        for e in &p.entries {
            match &e.op {
                Op::If { when } => {
                    block = Some(match holds_open(r, g, when) {
                        Some(h) => (h, prog::locked(r, g, e).is_some(), false),
                        None => (false, false, true),
                    });
                    continue;
                }
                Op::Else {} => {
                    block = block.map(|(runs, locked, skip)| (!runs && !skip, locked, skip));
                    continue;
                }
                _ => {}
            }
            let (runs, locked) = match block {
                Some((runs, locked, _)) if e.indented => (runs, locked),
                _ => {
                    block = None;
                    (true, false)
                }
            };
            // A line locked on its own for another reason (`research cheapest` before
            // Telemetry, say) stays undone: Bootstrap wouldn't lift that.
            let own = prog::locked(r, g, e);
            let lifted = own.as_deref().is_none_or(|why| why == prog::BOOTSTRAP_LOCKED);
            if runs && lifted && (locked || bootstrap_verb(&e.op)) {
                out.extend(hand_action(r, g, tab, &e.op));
            }
        }
    }
    out
}

/// The hands-free player: the generalist until the hand-over, then the hand above.
pub struct HandsFree {
    generalist: Box<dyn Agent>,
    startup: String,
    /// Set by the watch at the hand-over.
    handed: Arc<AtomicBool>,
    /// The run last loaded by hand, as (timeline, run number).
    loaded: Option<(u32, u32)>,
    /// The startup program is marked (Bootstrap built): hands off for good.
    marked: bool,
    every: u64,
    /// `--reference`: the generalist plays on.
    reference: bool,
}

impl HandsFree {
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
    fn act(&mut self, p: &mut Player) {
        if self.waiting(p.state()) {
            return;
        }
        if !self.handed.load(Ordering::Relaxed) {
            self.generalist.act(p);
            return;
        }
        if self.marked {
            return;
        }
        let g = p.state();
        if prog::bootstrap_open(g) {
            // Bootstrap built: the startup program takes over the run starts.
            let at = slot(g, &self.startup, false).expect("the startup program is in the library");
            let _ = p.apply(&Action::SetStartup { loadout: Some(at) });
            self.marked = true;
            return;
        }
        let key = Self::run_key(g);
        if self.loaded != Some(key) {
            // A run's start: the startup program into Program A, every processor on it, the
            // other tabs empty (a new run's are; at the hand-over they are cleared to be sure).
            let first = self.loaded.is_none();
            self.loaded = Some(key);
            let at = slot(p.state(), &self.startup, false).expect("the startup program is in the library");
            if first {
                let n = p.state().run.programs.len() as u32;
                for t in 1..n {
                    let _ = p.apply(&Action::SetProcessors { program: t, processors: 0 });
                    let _ = p.apply(&Action::SetProgram { program: t, entries: Vec::new() });
                }
            }
            p.apply(&Action::LoadLoadout { loadout: at, program: 0 }).expect("the startup program loads");
            let free = prog::free(p.state());
            let have = p.state().run.programs[0].processors;
            let _ = p.apply(&Action::SetProcessors { program: 0, processors: have + free });
        }
        // Bootstrap's lines by hand; a load may bring more, so a few passes.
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
        if self.marked {
            1000
        } else {
            self.every
        }
    }

    fn note(&self) -> String {
        if self.marked {
            "hands free: the programs alone".into()
        } else if self.handed.load(Ordering::Relaxed) {
            "hands free: Bootstrap's lines by hand".into()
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
    /// The hand-over's tick and timeline, and Bootstrap built: (timeline, run).
    start: Option<(u64, u32)>,
    bootstrap: Option<(u32, u32)>,
    now: Specialty,
    done: Vec<Specialty>,
    /// `--trace`: each run's line as it ended, and the latest look at the running one.
    trace: Option<(Vec<String>, String)>,
    /// `--reference`: no hand-over, the generalist plays on (the yardstick).
    reference: bool,
}

/// A run as it stands (`--trace`): its timeline, number and day, credits and science on hand,
/// credits earned, Earth Tech sent, the buildings owned and the projects done.
fn run_line(r: &Rules, g: &hh_core::GameState) -> String {
    let tl = g.saga.timeline.as_ref();
    let mut owned: Vec<String> =
        g.run.buildings.iter().filter(|(_, h)| h.owned > 0).map(|(id, h)| format!("{id} {}", h.owned)).collect();
    owned.sort();
    format!(
        "t{} run {} day {} (calendar day {}): credits {} (earned {}), science {}, ET made {}, research {}, boredom {}, energy {}, regolith {}, He-3 {}, N rank {} (score {}), alert {}%, launches {}, ships {}, rows in{}+sp{} | {}",
        tl.map_or(0, |t| t.number),
        g.career.run_number,
        g.run.day,
        tl.map_or(0, |t| t.day),
        g.amount("credits").floor_int(),
        g.run.stats.credits_earned.floor_int(),
        g.amount("science").floor_int(),
        tl.map_or(0, |t| t.earth_tech_made.floor_int()),
        g.run.research.iter().map(|x| x.as_str()).collect::<Vec<_>>().join("+"),
        g.amount("boredom").floor_int(),
        g.amount("energy").floor_int(),
        g.amount("regolith").floor_int(),
        g.amount("he3").floor_int(),
        hh_core::modules::ideology::rank(r, g, "nationalist"),
        hh_core::modules::ideology::score(g, "nationalist").floor_int(),
        tl.map_or(0, |t| (hh_core::modules::scouts::fill(r, &t.swarm) * Fx::from_int(100)).floor_int()),
        tl.map_or(0, |t| t.launches.floor_int()),
        tl.map_or(0, |t| t.swarm.ships.len()),
        hh_core::modules::earth_tech::rows_reached(g, "industry"),
        hh_core::modules::earth_tech::rows_reached(g, "space"),
        owned.join(", ")
    )
}

impl Watcher {
    /// The hand-over, once Act 2's first run has started.
    fn hand_over_now(&mut self, s: &mut Session) -> Result<(), String> {
        if !self.reference && self.granted.is_none() && act2(&s.state) {
            self.granted = Some(hand_over(&s.rules, &mut s.state, &self.set)?);
            self.start = Some((s.state.tick, s.state.saga.timeline.as_ref().map_or(0, |t| t.number)));
            self.handed.store(true, Ordering::Relaxed);
        }
        Ok(())
    }
}

impl Watch for Watcher {
    fn before(&mut self, p: &mut Player) {
        self.chron.before(p)
    }
    fn acted(&mut self, p: &mut Player, agent: &dyn Agent) {
        self.chron.acted(p, agent)
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        self.hand_over_now(s)?;
        // Act 2 under way: the set handed over, or the yardstick past Act 1.
        let on = self.granted.is_some() || (self.reference && act2(&s.state));
        if on && s.state.tick.is_multiple_of(10) {
            let g = &s.state;
            for p in &g.run.programs {
                if let Some(l) = g.career.library.iter().find(|l| !p.entries.is_empty() && l.entries == p.entries) {
                    self.now.tabs.insert(l.name.clone());
                }
            }
            if let Some(l) = (0..g.career.library.len()).find(|&i| hh_core::modules::cortex::following(g, i as u32)) {
                self.now.cortex.insert(g.career.library[l].name.clone());
            }
            if hh_core::modules::earth_tech::active(g) {
                self.now.funnel.insert(g.saga.earth_tech.funnel);
                self.now.focus.extend(g.saga.earth_tech.ticked.iter().cloned());
            }
            if self.bootstrap.is_none() && prog::bootstrap_open(g) {
                self.bootstrap = Some((g.saga.timeline.as_ref().map_or(0, |t| t.number), g.career.run_number));
            }
        }
        if let Some(tr) = self.trace.as_mut().filter(|_| on) {
            if s.state.tick.is_multiple_of(10) {
                tr.1 = run_line(&s.rules, &s.state);
            }
            if s.state.run.day == 300 {
                // Mid-run: the lines locked now, and why (what walls a run in).
                let g = &s.state;
                let mut locked = BTreeSet::new();
                for p in &g.run.programs {
                    for e in &p.entries {
                        if let Some(why) = prog::locked(&s.rules, g, e) {
                            locked.insert(format!("{} ({why})", hh_core::program_text::op_text(&e.op)));
                        }
                    }
                }
                tr.0.push(format!("  day 300 research {}; locked: {}", join(&g.run.research), join(&locked)));
            }
            if matches!(s.state.run.day, 100 | 300 | 600) {
                tr.0.push(format!("  {}", run_line(&s.rules, &s.state)));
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
                            format!("{} = {o:?}{short}", hh_core::program_text::op_text(&e.op))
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
            let rec = hh_core::modules::timeline::records(&s.state);
            let mut sp = std::mem::take(&mut self.now);
            (sp.et_record, sp.insight_record) = (rec.earth_tech, rec.insight);
            self.done.push(sp);
        }
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        self.chron.done(s)
    }
}

/// One career's result.
pub struct Result1 {
    pub seed: u64,
    pub falls: Vec<Fall>,
    pub specialty: Vec<Specialty>,
    pub granted: Vec<&'static str>,
    pub start: Option<(u64, u32)>,
    pub bootstrap: Option<(u32, u32)>,
    /// `--trace`: each run's line.
    pub runs: Vec<String>,
    pub ticks: u64,
    pub wall_s: f64,
}

impl Result1 {
    /// The timeline the mothership was destroyed in (counted from the hand-over's), if any.
    pub fn won(&self) -> Option<u32> {
        self.falls.iter().find(|f| f.end.outcome == "won").map(|f| f.end.number)
    }
}

/// Plays one career: the generalist to Act 2, then the set, through `want` timelines or the
/// first win.
pub fn career(
    config: &hh_core::Config,
    seed: u64,
    set: &Set,
    want: u32,
    max_ticks: u64,
    trace: bool,
    reference: bool,
) -> Result<Result1, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let clock = std::time::Instant::now();
    let mut s = Session::new(config, seed, None)?;
    let handed = Arc::new(AtomicBool::new(false));
    let mut agent = HandsFree {
        generalist: agents::build(&agents::skilled(None), seed)?,
        startup: set.programs[0].name.clone(),
        handed: handed.clone(),
        loaded: None,
        marked: false,
        every: 5,
        reference,
    };
    let mut w = Watcher {
        chron: Chronicle::new(&s, want, true),
        set: set.clone(),
        handed,
        granted: None,
        start: None,
        bootstrap: None,
        now: Specialty::default(),
        done: Vec::new(),
        trace: trace.then(Default::default),
        reference,
    };
    drive(&mut s, &mut agent, max_ticks, &mut w)?;
    #[cfg(not(target_arch = "wasm32"))]
    let wall_s = clock.elapsed().as_secs_f64();
    #[cfg(target_arch = "wasm32")]
    let wall_s = 0.0;
    Ok(Result1 {
        seed,
        falls: w.chron.falls().to_vec(),
        specialty: w.done,
        granted: w.granted.unwrap_or_default(),
        start: w.start,
        bootstrap: w.bootstrap,
        runs: w.trace.map(|t| t.0).unwrap_or_default(),
        ticks: s.state.tick,
        wall_s,
    })
}

fn join<T: std::fmt::Display>(xs: impl IntoIterator<Item = T>) -> String {
    let v: Vec<String> = xs.into_iter().map(|x| x.to_string()).collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join("+")
    }
}

/// The per-timeline table and the score lines.
/// One career's report. `set` is `None` for `--reference` (the generalist's own play: no
/// hand-over, no programs' length).
pub fn report(r: &Rules, c: &Result1, set: Option<&Set>, quiet: bool) -> String {
    let mut t = String::new();
    if !quiet {
        let handed = match c.start {
            Some((tick, tl)) => format!("hand-over at tick {tick} (timeline {tl}), granted [{}]", c.granted.join(", ")),
            None => "no hand-over (the generalist plays on)".to_string(),
        };
        let _ = writeln!(
            t,
            "seed {}: {} ticks, {:.1}s; {handed}; Bootstrap built {}",
            c.seed,
            c.ticks,
            c.wall_s,
            c.bootstrap.map_or("never".to_string(), |(tl, run)| format!("in timeline {tl}, run {run}"))
        );
        for l in &c.runs {
            let _ = writeln!(t, "  {l}");
        }
        for (f, sp) in c.falls.iter().zip(&c.specialty) {
            let e = &f.end;
            let ranks: Vec<String> = f
                .ranks
                .iter()
                .map(|(a, k)| format!("{}{k}", a.chars().next().unwrap_or('?').to_ascii_uppercase()))
                .collect();
            let waves: Vec<String> = e
                .battles
                .iter()
                .map(|w| {
                    let ratio = hh_core::view::battle_summary(r, w).ratio;
                    // The production-side levers as it began: alert fill, yards, ship tech.
                    let lv = w.levers.as_ref().map_or(String::new(), |l| {
                        let p = |x: Fx| x.round_to(Fx::from_f64(0.01));
                        format!(" (fill {} yards x{} tech x{})", p(l.alert_fill), p(l.shipyard), p(l.ship_tech))
                    });
                    format!("w{} {} x{}{lv}", w.wave, w.outcome, ratio.round_to(Fx::from_f64(0.01)))
                })
                .collect();
            let _ = writeln!(
                t,
                "t{:<2} {} {}-{} runs {:<2} | tabs {} | cortex {} | funnel {} focus {} | records: credits x{}, ranks {}, ET {}, Insight {} | rows {} | fleet {} ships str {} intel {} | {} | done {}",
                e.number,
                e.outcome,
                f.from_year,
                e.year,
                f.runs,
                join(&sp.tabs),
                join(&sp.cortex),
                join(&sp.funnel),
                join(&sp.focus),
                f.credit_mult.round_to(Fx::from_f64(0.001)),
                ranks.join(" "),
                sp.et_record.floor_int(),
                sp.insight_record.floor_int(),
                join(f.earth_tech.tracks.iter().map(|(id, n, _, _)| format!("{}{n}", &id[..2]))),
                e.fleet.len(),
                e.fleet_strength.floor_int(),
                e.intel_rank,
                if waves.is_empty() { "no wave".to_string() } else { waves.join(", ") },
                join(f.done.iter().map(|(id, y)| format!("{id} {y}")))
            );
        }
    }
    let score = match c.won() {
        Some(n) => format!("won in timeline {n}"),
        None => {
            let best = c.falls.iter().map(|f| f.end.battles.len()).max().unwrap_or(0);
            format!("none won in {} timelines (best: wave {best} reached)", c.falls.len())
        }
    };
    // The measure short of a win: waves won, the best ratio any wave met, and wave 1's mean.
    let fights: Vec<(u32, u32, Fx, bool)> = c
        .falls
        .iter()
        .flat_map(|f| f.end.battles.iter().map(move |w| (f.end.number, w.wave, w, w.outcome == "won")))
        .map(|(tl, wave, w, won)| (tl, wave, hh_core::view::battle_summary(r, w).ratio, won))
        .collect();
    let won = fights.iter().filter(|x| x.3).count();
    let best =
        fights.iter().max_by_key(|x| x.2).map(|x| format!("x{} (t{} w{})", x.2.round_to(Fx::from_f64(0.01)), x.0, x.1));
    let w1: Vec<Fx> = fights.iter().filter(|x| x.1 == 1).map(|x| x.2).collect();
    let mean =
        if w1.is_empty() { Fx::ZERO } else { w1.iter().fold(Fx::ZERO, |a, x| a + *x) / Fx::from_int(w1.len() as i64) };
    let strength: Vec<String> = c.falls.iter().map(|f| f.end.fleet_strength.floor_int().to_string()).collect();
    let _ = writeln!(
        t,
        "seed {} waves won {won} of {}; best ratio {}; mean wave-1 ratio x{}; fleet strength by timeline {}",
        c.seed,
        fights.len(),
        best.unwrap_or("-".into()),
        mean.round_to(Fx::from_f64(0.01)),
        strength.join(" ")
    );
    let _ = writeln!(t, "seed {} score: {score}; {}", c.seed, length_text(set));
    t
}

/// The programs' length as the score lines give it: every program's statement lines.
fn length_text(set: Option<&Set>) -> String {
    match set {
        Some(set) => {
            let lens: Vec<String> = set.programs.iter().map(|p| format!("{} {}", p.name, p.lines)).collect();
            format!("length {} lines ({})", set.length(), lens.join(", "))
        }
        None => "the generalist (no programs)".to_string(),
    }
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seeds, mut want, mut threads, mut quiet, mut trace) = (vec![1u64], 20u32, 1usize, false, false);
    let mut reference = false;
    let mut dir = DIR.to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: &str| v.trim().parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: not a number: {v}")));
        match a.as_str() {
            "--seed" => seeds = vec![num(&val()?)?],
            "--seeds" => seeds = val()?.split(',').map(num).collect::<Result<_, _>>()?,
            "--timelines" => want = num(&val()?)? as u32,
            "--threads" => threads = num(&val()?)?.max(1) as usize,
            "--programs" => dir = val()?,
            "--quiet" => quiet = true,
            "--trace" => trace = true,
            "--reference" => reference = true,
            "help" | "--help" => return Ok(USAGE.into()),
            s => return usage(format!("handsfree: unknown argument {s}")),
        }
    }
    let set = read_set(&dir).map_err(Fail::Usage)?;
    let config = load_config(BASELINE)?;
    let rules = Rules::new(&config).map_err(Fail::Check)?;
    let results: Vec<Result<Result1, String>> = crate::pool::par_map(seeds.len(), threads, |j| {
        career(&config, seeds[j], &set, want, 4_000_000, trace, reference)
    });
    let mut t = String::new();
    let mut scores = Vec::new();
    for r in results {
        let c = r.map_err(Fail::Check)?;
        scores.push(c.won().unwrap_or(want + 1));
        t.push_str(&report(&rules, &c, (!reference).then_some(&set), quiet));
    }
    if seeds.len() > 1 {
        let mean = scores.iter().map(|&s| f64::from(s)).sum::<f64>() / scores.len() as f64;
        let _ = writeln!(
            t,
            "mean score {mean:.2} over {} seeds (a career with no win counts {}); {}",
            scores.len(),
            want + 1,
            length_text((!reference).then_some(&set))
        );
    }
    Ok(t)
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
        assert_eq!(p.entries.iter().map(|e| e.indented).collect::<Vec<_>>(), [false, true, false]);
        assert!(parse_program("x", "@nope\n").is_err());
    }

    /// The shipped set reads, its startup program first, and every program it loads is in it.
    #[test]
    fn the_shipped_set_reads_and_loads_only_its_own_programs() {
        let set = read_set(&format!("{}/../../{DIR}", env!("CARGO_MANIFEST_DIR"))).unwrap();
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
    }
}
