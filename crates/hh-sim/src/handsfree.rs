//! `hh-sim handsfree`: the hands-free benchmark (294; docs/handsfree.md). A set of saved
//! programs, one of them the startup program (the "hypervisor"), plays a career from Act
//! 2's first run until the mothership is destroyed; the score is the timelines it took.
//!
//! The player: the generalist plays from a new game through Act 1. At Act 2's first run
//! the set is put in the library (each program's Cortex setup in the Talents library, named
//! after it) and
//! the start's unlocks are granted where the career lacks them ([`grant`]). The new start
//! (296, the default) owns Bootstrap: the hand loads the startup program for that first run,
//! marks it startup, and never acts again. The old start (`--old-start`, 294's) owns only
//! Programming and Conditional Logic, and from then on:
//! - **before Bootstrap** the player's hand does only what Bootstrap's lines would do: it
//!   loads the startup program into Program A at each run's start, and at each look it plays
//!   the lines Bootstrap still locks, as if they were open: `focus`, `pick`, `send science`,
//!   and every line of a locked `if` block reading the timeline, the run
//!   number or a `%` (the run day alone opens with `if` since 295) (its `load`, `assign processors`, `research` and `retire`
//!   lines; a command or a `build` in such a block is the program's own work and stays
//!   undone). As in the game, a tab without a processor runs nothing, an `if` locked for
//!   another reason (another Telemetry reading) skips both its bodies, and a line locked on
//!   its own for another reason stays undone;
//! - **once Bootstrap is built** it marks the startup program and takes no action at all.
//!
//! Player strategy, not rules: the programs are data (`configs/sim/handsfree/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use hh_core::modules::achievements;
use hh_core::modules::programs as prog;
use hh_core::record::Session;
use hh_core::state::{Amount, Clause, Condition, CortexSetup, Entry, Join, Loadout, Op, Reading, TalentSetup, Verb};
use hh_core::{Action, Fx, Rules};

use crate::agents::{self, Agent, Player};
use crate::career::{drive, Watch};
use crate::timelines::{Chronicle, Fall};
use crate::{load_config, usage, Fail, BASELINE};

/// The shipped set's folder.
pub const DIR: &str = "configs/sim/handsfree";

pub const USAGE: &str = "\
  hh-sim handsfree [--programs DIR] [--seed S | --seeds A,B,...] [--timelines N] [--threads T] [--quiet] [--trace | --trace-table]
                   [--old-start | --reference [--granted]] [--config PATH] [--without program_readings,bootstrap,introspect]
                   [--stop-losing MEAN] [--vars NAME=V,...] [--knobs k=v,...] [--json] [--save DIR]
                                                   the hands-free benchmark (294, 296; docs/handsfree.md): the programs in
                                                   DIR (default configs/sim/handsfree) play from Act 2's first run, owning
                                                   every programming unlock and the Cortex, until the mothership is
                                                   destroyed or N timelines (default 20) end; per timeline what it
                                                   specialized in, the records, the fleet and the arrival, the growth
                                                   table, then the score (timelines to the win) and the programs' length;
                                                   --quiet: the growth table and score lines only; --trace: a line per run;
                                                   --trace-table (345): a short row per run, under a header;
                                                   --old-start: 294's start (Programming and Conditional Logic only, the
                                                   rest earned, Bootstrap's lines by hand); --reference: the generalist
                                                   plays on with no hand-over (the yardstick); --granted: with the new
                                                   start's unlocks; --config: another config (default the baseline);
                                                   --without: the new start less those flags (an ablation read);
                                                   --stop-losing MEAN (off by default, a tool's saving, 305): once the
                                                   seeds' best possible mean score is above MEAN, the careers still
                                                   playing stop and those not begun are skipped, each named so;
                                                   --vars (328): the set's variables at these initial values (a
                                                   loadout search's axes); --knobs (345): more of the
                                                   generalist's knobs, for Act 1 and with --reference the
                                                   player that plays on; --json (345): a JSON line a career
                                                   (its falls as timelines --json writes them, score, entries;
                                                   in a farm record beside the text); each career's report lists
                                                   the achievement entries earned after the hand-over;
                                                   --save DIR (366): each career's last state as DIR/<seed>.json
";

/// One saved program of the set: its name (the file's stem), lines and Cortex setup.
#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub entries: Vec<Entry>,
    pub cortex: Option<Vec<String>>,
    /// (328) Its variable header lines (`RESERVE = 3000`): name and initial value.
    pub variables: Vec<(String, Fx)>,
    /// Statement lines (no notes, blanks or directives): the length the score reports.
    pub lines: usize,
}

/// The set: its programs, the startup one first.
#[derive(Debug, Clone)]
pub struct Set {
    pub programs: Vec<Program>,
}

impl Set {
    /// (328) `--vars`: each named variable's initial value, wherever the set's header lines
    /// give one; a name no program gives is an error.
    pub fn override_vars(&mut self, vars: &[(String, Fx)]) -> Result<(), String> {
        for (n, v) in vars {
            let mut hit = false;
            for p in &mut self.programs {
                for x in p.variables.iter_mut().filter(|x| x.0 == *n) {
                    x.1 = *v;
                    hit = true;
                }
            }
            if !hit {
                return Err(format!("--vars: no program in the set gives {n} a header line"));
            }
        }
        Ok(())
    }

    /// Every program's statement lines.
    pub fn length(&self) -> usize {
        self.programs.iter().map(|p| p.lines).sum()
    }
}

/// Reads one program file. Lines are the game's text form (`hh_core::program_text`, as a
/// loadout file's); a `#` opening the line or after a space starts a note; `@startup` marks the startup program; `@cortex a, b,
/// ...` is a talent setup named after it in the Talents library (360), in order (`node`,
/// `node#part`, a Theorem id);
/// (328) `NAME = <number>` is a program variable and its initial value (the set's table is
/// every file's, one value a name).
pub fn parse_program(name: &str, text: &str) -> Result<(Program, bool), String> {
    let mut p = Program { name: name.to_string(), entries: Vec::new(), cortex: None, variables: Vec::new(), lines: 0 };
    let mut startup = false;
    let mut levels = hh_core::program_text::Levels::default();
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
        if let Some(v) = hh_core::program_text::header(t) {
            p.variables.push(v);
            continue;
        }
        let (op, var) = hh_core::program_text::parse_line(t.trim()).map_err(at)?;
        let depth = levels.depth(t).min(u8::MAX as usize) as u8;
        p.entries.push(Entry { op, depth, var });
        p.lines += 1;
    }
    Ok((p, startup))
}

/// Reads a set's folder: every `*.txt`, exactly one marked `@startup` (from the farm's
/// tree in a farm run, `files.rs`).
pub fn read_set(dir: &str) -> Result<Set, String> {
    let files = crate::files::texts_in(dir)?;
    let mut programs = Vec::new();
    let mut first = None;
    for (name, text) in files {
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
    // 328: one initial value a variable across the set.
    let mut seen: std::collections::BTreeMap<&str, (Fx, &str)> = Default::default();
    for p in &programs {
        for (n, v) in &p.variables {
            match seen.get(n.as_str()) {
                Some((w, other)) if w != v => {
                    return Err(format!("{dir}: {n} is {w} in {other} but {v} in {}", p.name));
                }
                _ => {
                    seen.insert(n, (*v, &p.name));
                }
            }
        }
    }
    let s = programs.remove(i);
    programs.insert(0, s);
    Ok(Set { programs })
}

/// The hand-over at Act 2's first run (the watch's, before that run's first tick): the set
/// into the library (any earlier slots cleared, as a player tidying it), each `@cortex` list a
/// talent setup of its program's name (360), and the start's unlocks owned ([`grant_without`]).
/// Returns what it granted. A set the game would refuse (a name too long, a program badly formed:
/// an `else` out of place, too many lines) is an error here, not a panic mid-career.
fn hand_over(
    r: &Rules,
    g: &mut hh_core::GameState,
    set: &Set,
    old_start: bool,
    without: &[&str],
) -> Result<Vec<&'static str>, String> {
    let pr = r.view(g);
    // 328: the set's variables into the table first (a player filling the Variables panel),
    // refused as the game refuses them (a bad name, a full table).
    for p in &set.programs {
        for (n, v) in &p.variables {
            prog::variables::set_variable(r, g, n, *v).map_err(|e| format!("{}: {e}", p.name))?;
        }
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
            cortex: None,
            variables: prog::variables::named_in(g, &p.entries),
        })
        .collect();
    // 360: each program's `@cortex` list a talent setup of its name, in the Talents library.
    g.career.talents = set
        .programs
        .iter()
        .filter_map(|p| {
            let order = p.cortex.as_ref()?;
            Some(TalentSetup {
                name: p.name.clone(),
                setup: CortexSetup { order: order.clone(), ..Default::default() },
            })
        })
        .collect();
    Ok(grant_without(g, old_start, without))
}

/// The start's unlocks, each granted where the career lacks it; returns those granted.
/// 296's start (the default): every programming unlock (Process Telemetry's readings and
/// Bootstrap's lines too) and Artificial Cognition's permanent one (Introspect, the Cortex
/// and its free point). Its timeline project stays unbuilt. The old start (294's): only
/// Programming and Conditional Logic, the rest earned.
fn grant(g: &mut hh_core::GameState, old_start: bool) -> Vec<&'static str> {
    grant_without(g, old_start, &[])
}

/// [`grant`] less the flags in `without` (`--without`, an ablation read: the parts of the
/// head start one at a time).
fn grant_without(g: &mut hh_core::GameState, old_start: bool, without: &[&str]) -> Vec<&'static str> {
    let flags: &[&'static str] = if old_start {
        &["programming", prog::LOGIC_FLAG, prog::IF_FLAG]
    } else {
        &[
            "programming",
            prog::LOGIC_FLAG,
            prog::IF_FLAG,
            hh_core::modules::research::PROGRAM_READINGS_FLAG,
            prog::BOOTSTRAP_FLAG,
            hh_core::modules::cortex::UNLOCK_FLAG,
            // 328: the Fringe Institute's, below Bootstrap on its track.
            prog::variables::VARIABLES_FLAG,
        ]
    };
    let mut granted = Vec::new();
    for &f in flags.iter().filter(|f| !without.contains(f)) {
        if !hh_core::modules::career::flag_set(g, f) {
            g.career.flags.insert(f.to_string());
            granted.push(f);
        }
    }
    granted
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
    let v = match prog::modulus(g, c) {
        Some(m) if m > 0 => Fx::from_int(v.floor_int().rem_euclid(i64::from(m))),
        _ => v,
    };
    let value = c.var.as_deref().map_or(c.value, |n| prog::variables::value(g, n));
    Some(c.cmp.test(v, value))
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
    matches!(op, Op::Act { verb: Verb::Focus | Verb::Pick | Verb::SendScience, .. })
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
        Verb::LoadProgram => {
            let at = prog::loadout_named(g, target)?;
            let program = to.unwrap_or(tab);
            (!prog::holds_loadout(g, at, program)).then_some(Action::LoadLoadout { loadout: at, program })
        }
        Verb::AssignProcessors => {
            let program = to.unwrap_or(tab);
            let have = g.run.programs.get(program as usize)?.processors;
            // 360: up to N, with spare processors only, as the game runs the line.
            let spare = have + prog::free(g);
            let want = match amount {
                Some(Amount::N(n)) => (*n).min(spare),
                _ => spare,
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
        // The open blocks, outermost first (311: they nest): each one's depth, whether the
        // blocks around it run, whether its condition holds, whether the game locks it (so
        // the hand plays all its lines), and whether its `else` is skipped too.
        struct Open {
            depth: u8,
            outer: bool,
            holds: bool,
            locked: bool,
            skip: bool,
        }
        let mut open: Vec<Open> = Vec::new();
        for e in &p.entries {
            // An `else` keeps its own block open; any other line closes those at its depth.
            let keep = matches!(e.op, Op::Else {});
            open.retain(|b| b.depth < e.depth || (keep && b.depth == e.depth));
            let (outer, outer_locked) = open.last().map_or((true, false), |b| (b.outer && b.holds, b.locked));
            match &e.op {
                // 374: an `until done` the hand plays is played once, as a true `if`; locked
                // (before Conditional Logic), its body is skipped, as in the game.
                Op::UntilDone {} => {
                    let holds = prog::locked(r, g, e).is_none();
                    open.push(Open { depth: e.depth, outer, holds, locked: outer_locked, skip: !holds });
                    continue;
                }
                // 311: a `while` the hand plays is played once, as an `if`.
                Op::If { when } | Op::While { when } => {
                    let lock = prog::locked(r, g, e);
                    open.push(match holds_open(r, g, when) {
                        // 328: an `if` locked for a reason Bootstrap doesn't lift (a variable
                        // before its unlock) skips both bodies, as in the game.
                        Some(_) if lock.as_deref().is_some_and(|w| w != prog::BOOTSTRAP_LOCKED) => {
                            Open { depth: e.depth, outer, holds: false, locked: false, skip: true }
                        }
                        Some(h) => Open {
                            depth: e.depth,
                            outer,
                            holds: h,
                            locked: outer_locked || lock.is_some(),
                            skip: false,
                        },
                        None => Open { depth: e.depth, outer, holds: false, locked: false, skip: true },
                    });
                    continue;
                }
                Op::Else {} => {
                    if let Some(b) = open.last_mut().filter(|b| b.depth == e.depth) {
                        b.holds = !b.holds && !b.skip;
                    }
                    continue;
                }
                _ => {}
            }
            let (runs, locked) = (outer, outer_locked);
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
        if self.marked {
            return;
        }
        let g = p.state();
        let open = prog::bootstrap_open(g);
        if open && self.loaded.is_some() {
            // Bootstrap built (the old start, mid-career): the startup program takes over
            // the run starts.
            let at =
                prog::loadout_named(g, Some(self.startup.as_str())).expect("the startup program is in the library");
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
            let at = prog::loadout_named(p.state(), Some(self.startup.as_str()))
                .expect("the startup program is in the library");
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
            if open {
                // The new start: Bootstrap owned from the hand-over, so after this first run's
                // load the startup mark does the rest and the hand never acts again.
                p.apply(&Action::SetStartup { loadout: Some(at) }).expect("the startup mark takes");
                self.marked = true;
                return;
            }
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
    /// The hand-over's tick and timeline, and Bootstrap first open: (timeline, run).
    start: Option<(u64, u32)>,
    bootstrap: Option<(u32, u32)>,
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
    /// The bar stopped this career early.
    stopped: bool,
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
/// own funnel output, which Hands Off the Lab counts), the buildings owned and the projects done.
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
            let without: Vec<&str> = self.without.iter().map(String::as_str).collect();
            self.granted = Some(hand_over(&s.rules, &mut s.state, &self.set, self.old_start, &without)?);
            self.start = Some((s.state.tick, s.state.saga.timeline.as_ref().map_or(0, |t| t.number)));
            self.handed.store(true, Ordering::Relaxed);
        } else if self.reference && self.granted_reference && self.granted.is_none() && act2(&s.state) {
            // `--reference --granted`: the generalist plays on with the new start's unlocks.
            self.granted = Some(grant(&mut s.state, false));
            self.start = Some((s.state.tick, s.state.saga.timeline.as_ref().map_or(0, |t| t.number)));
        }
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
        for a in &hh_core::content::content().achievements {
            if achievements::closed(&s.rules, g, a).is_some() {
                continue;
            }
            if let Some((have, target, _)) = achievements::standing(&s.rules, g, &a.condition) {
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
            if self.bootstrap.is_none() && prog::bootstrap_open(g) {
                self.bootstrap = Some((g.saga.timeline.as_ref().map_or(0, |t| t.number), g.career.run_number));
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
        self.chron.done(s) || self.stop.as_ref().is_some_and(|(stop, _)| stop.stopped())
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
    /// `--trace-table` (345): `runs` are table rows.
    pub table: bool,
    pub ticks: u64,
    pub wall_s: f64,
    /// `--stop-losing` cut it short (or it never began).
    pub stopped: bool,
    /// (328) The achievement entries earned after the hand-over, in order: `id t<timeline>
    /// r<run> d<day>` (an entry earned before it, in an Act 2 run the generalist played,
    /// is left out).
    pub achievements: Vec<String>,
    /// (328) Each entry's best standing while it could be earned, `id have/target` (`id*`:
    /// earned).
    pub bests: Vec<String>,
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
}

impl Result1 {
    /// (345) The career as `--json` writes it, `score` the read's.
    pub fn json(&self, score: u32) -> CareerJson<'_> {
        CareerJson { seed: self.seed, score, falls: &self.falls, achievements: &self.achievements, bests: &self.bests }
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
    /// `--old-start`: 294's, Programming and Conditional Logic only (Bootstrap's lines by hand).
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
    /// `--trace`: a line per run.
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
}

/// Plays one career: the generalist to Act 2, then the set, through `want` timelines or the
/// first win.
pub fn career(config: &hh_core::Config, seed: u64, set: &Set, o: &Opts) -> Result<Result1, String> {
    let Opts { want, max_ticks, trace, table, reference, start, ref without, ref stop_losing, ref knobs, ref save } =
        *o;
    #[cfg(not(target_arch = "wasm32"))]
    let clock = std::time::Instant::now();
    let mut s = Session::new(config, seed, None)?;
    if stop_losing.as_ref().is_some_and(|x| x.stopped()) {
        // Stopped before it began.
        return Ok(Result1 {
            seed,
            falls: Vec::new(),
            specialty: Vec::new(),
            granted: Vec::new(),
            start: None,
            bootstrap: None,
            runs: Vec::new(),
            table,
            ticks: 0,
            wall_s: 0.0,
            stopped: true,
            achievements: Vec::new(),
            bests: Vec::new(),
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
        table,
        reference,
        old_start: start == Start::Old,
        granted_reference: start == Start::Granted,
        without: without.clone(),
        stop: stop_losing.clone().map(|x| (x, seed)),
        stopped: false,
        earned: Vec::new(),
        best: BTreeMap::new(),
        at: (0, String::new()),
    };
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
    w.stopped = w.stop.as_ref().is_some_and(|(x, _)| x.stopped()) && !w.chron.done(&s);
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
        table,
        ticks: s.state.tick,
        wall_s,
        stopped: w.stopped,
        bests: w
            .best
            .iter()
            .map(|(id, (have, target))| {
                let star = if w.earned.iter().any(|e| e.split(' ').next() == Some(*id)) { "*" } else { "" };
                format!("{id}{star} {}/{}", short(*have), short(*target))
            })
            .collect(),
        achievements: w.earned,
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
/// hand-over, no programs' length). `timed`: the career's wall time on its first line (the
/// farm's records leave it out: no two machines reproduce it).
pub fn report(r: &Rules, c: &Result1, set: Option<&Set>, quiet: bool, timed: bool) -> String {
    let mut t = String::new();
    if !quiet {
        let wall = if timed { format!(", {:.1}s", c.wall_s) } else { String::new() };
        let handed = match (c.start, set.is_some()) {
            (Some((tick, tl)), true) => {
                format!("hand-over at tick {tick} (timeline {tl}), granted [{}]", c.granted.join(", "))
            }
            (Some((tick, tl)), false) => format!(
                "no hand-over (the generalist plays on), granted [{}] at tick {tick} (timeline {tl})",
                c.granted.join(", ")
            ),
            (None, _) => "no hand-over (the generalist plays on)".to_string(),
        };
        // Open, not built: under the new start Bootstrap is granted at the hand-over.
        let _ = writeln!(
            t,
            "seed {}: {} ticks{wall}; {handed}; Bootstrap open {}",
            c.seed,
            c.ticks,
            c.bootstrap.map_or("never".to_string(), |(tl, run)| format!("from timeline {tl}, run {run}"))
        );
        if c.table && !c.runs.is_empty() {
            let _ = writeln!(t, "{ROW_HEAD}");
        }
        for l in &c.runs {
            let _ = writeln!(t, "  {l}");
        }
        // 328: what the set earned, for the achievement programs' reads.
        let _ = writeln!(
            t,
            "  achievements: {}",
            if c.achievements.is_empty() { "none".to_string() } else { c.achievements.join(", ") }
        );
        if !c.bests.is_empty() {
            let _ = writeln!(t, "  bests: {}", c.bests.join(", "));
        }
        for (f, sp) in c.falls.iter().zip(&c.specialty) {
            let e = &f.end;
            let ranks = rank_letters(&f.ranks, false);
            let waves: Vec<String> = e
                .battles
                .iter()
                .map(|w| {
                    let summary = hh_core::view::battle_summary(r, w);
                    let ratio = summary.ratio;
                    // The production-side levers as it began: alert fill, yards, ship tech.
                    let lv = w.levers.as_ref().map_or(String::new(), |l| {
                        let p = |x: Fx| x.round_to(Fx::from_f64(0.01));
                        format!(" (fill {} yards x{} tech x{})", p(l.alert_fill), p(l.shipyard), p(l.ship_tech))
                    });
                    // The ships that met it still alive after it (331: Iron Wall's measure).
                    // And Earth's strength as it began (339: what the last wave's damage carried in).
                    let kept = format!(
                        " kept {}/{} str {}",
                        w.ships_left,
                        w.start.ships.len(),
                        summary.earth.strength.round_to(Fx::ONE).floor_int()
                    );
                    format!("w{} {} x{}{kept}{lv}", w.wave, w.outcome, ratio.round_to(Fx::from_f64(0.01)))
                })
                .collect();
            let _ = writeln!(
                t,
                "t{:<2} {} {}-{} runs {:<2} | tabs {} | cortex {} | funnel {} focus {} | records: credits x{}, ranks {}, ET {}, Insight {} | rows {} | fleet {} ships str {} intel {} cost {} own {} | {} | done {}",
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
                // What the fleet that met wave 1 cost in ship points (331: Lean Fleet's measure).
                e.battles
                    .first()
                    .map_or(Fx::ZERO, |w| hh_core::modules::achievements::fleet_cost(w.start.ships.iter()))
                    .floor_int(),
                own_ships(e),
                if waves.is_empty() { "no wave".to_string() } else { waves.join(", ") },
                join(f.done.iter().map(|(id, y)| format!("{id} {y}")))
            );
            // 340: the timeline's ship-project funding, and its launches.
            let launches = f.launches.last().map_or(0, |l| l.1);
            let _ = writeln!(t, "    ships t{}: {} | launches {launches}", e.number, f.ship_funding.line());
        }
    }
    // The growth table (296): a line per timeline, kept under --quiet. Fleet strength at the
    // arrival, the most talent points earned, the records after the fall in order (credit
    // multiplier, ideology ranks, Earth Tech, Insight), credits a run, wave 1's ratio.
    let _ = writeln!(
        t,
        "seed {} tl | fleet | points | credits x | ranks | ET rec | Insight rec | credits/run | wave 1",
        c.seed
    );
    let mut per_run = Vec::new();
    for (f, sp) in c.falls.iter().zip(&c.specialty) {
        let e = &f.end;
        let ranks = rank_letters(&f.ranks, true);
        let cpr = e.credits_earned.floor_int() / i64::from(f.runs.max(1));
        if e.number > 1 {
            per_run.push(cpr);
        }
        let w1 = e
            .battles
            .iter()
            .find(|w| w.wave == 1)
            .map_or("-".to_string(), |w| format!("x{:.2}", hh_core::view::battle_summary(r, w).ratio.to_f64()));
        let _ = writeln!(
            t,
            "seed {} t{:<2} | {:>4} | {:>2} | x{:.3} | {} | {} | {} | {} | {w1}",
            c.seed,
            e.number,
            e.fleet_strength.floor_int(),
            sp.points,
            f.credit_mult.to_f64(),
            if ranks.is_empty() { "-".to_string() } else { ranks.join(" ") },
            sp.et_record.floor_int(),
            sp.insight_record.floor_int(),
            cpr
        );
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
    let best = fights.iter().max_by_key(|x| x.2).map(|x| format!("x{:.2} (t{} w{})", x.2.to_f64(), x.0, x.1));
    let w1: Vec<Fx> = fights.iter().filter(|x| x.1 == 1).map(|x| x.2).collect();
    let mean =
        if w1.is_empty() { Fx::ZERO } else { w1.iter().fold(Fx::ZERO, |a, x| a + *x) / Fx::from_int(w1.len() as i64) };
    let strength: Vec<String> = c.falls.iter().map(|f| f.end.fleet_strength.floor_int().to_string()).collect();
    // Timeline 1 is mostly Act 1's generalist: the means start at timeline 2.
    let later: Vec<i64> =
        c.falls.iter().filter(|f| f.end.number > 1).map(|f| f.end.fleet_strength.floor_int()).collect();
    let avg = |v: &[i64]| if v.is_empty() { 0 } else { v.iter().sum::<i64>() / v.len() as i64 };
    let _ = writeln!(
        t,
        "seed {} waves won {won} of {}; best ratio {}; mean wave-1 ratio x{:.2}; fleet strength by timeline {}; mean fleet (t2 on) {}; mean credits a run (t2 on) {}",
        c.seed,
        fights.len(),
        best.unwrap_or("-".into()),
        mean.to_f64(),
        strength.join(" "),
        avg(&later),
        avg(&per_run)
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

/// A read's mean-score line (more than one seed), as `run` prints it and the farm's table
/// (`farm.rs`) after the same careers.
pub fn mean_line(scores: &[u32], cap: u32, length: &str) -> String {
    let mean = scores.iter().map(|&s| f64::from(s)).sum::<f64>() / scores.len() as f64;
    format!("mean score {mean:.2} over {} seeds (a career with no win counts {cap}); {length}\n", scores.len())
}

/// A `handsfree` read: its options, parsed, and what they load.
pub struct Read {
    pub seeds: Vec<u64>,
    /// `--seed` or `--seeds` given (the farm names its own).
    pub seeds_given: bool,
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

    /// A career's score: the timeline of its win, else `want + 1`.
    pub fn score(&self, c: &Result1) -> u32 {
        c.won().unwrap_or(self.opts.want + 1)
    }
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some(r) = parse(args)? else { return Ok(USAGE.into()) };
    let (seeds, want, opts) = (&r.seeds, r.opts.want, &r.opts);
    let results: Vec<Result<Result1, String>> =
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
    let (mut seeds_given, mut threads_given) = (false, false);
    let (mut reference, mut old_start, mut granted) = (false, false, false);
    let mut config_path = BASELINE.to_string();
    let mut without: Vec<String> = Vec::new();
    let mut vars: Vec<(String, Fx)> = Vec::new();
    let mut stop_bar: Option<f64> = None;
    let mut dir = DIR.to_string();
    let mut knobs = String::new();
    let mut save = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: &str| v.trim().parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: not a number: {v}")));
        match a.as_str() {
            "--seed" => (seeds, seeds_given) = (vec![num(&val()?)?], true),
            "--seeds" => (seeds, seeds_given) = (val()?.split(',').map(num).collect::<Result<_, _>>()?, true),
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
            "--without" => without = val()?.split(',').map(|s| s.trim().to_string()).collect(),
            // 328: a loadout search's axes: the set's variables at other initial values.
            "--vars" => {
                for kv in val()?.split(',').filter(|s| !s.trim().is_empty()) {
                    let (k, v) =
                        kv.split_once('=').ok_or_else(|| Fail::Usage(format!("{a}: NAME=VALUE, got {kv:?}")))?;
                    let v = Fx::parse(v.trim()).map_err(|e| Fail::Usage(format!("{a}: {e}")))?;
                    vars.push((k.trim().to_string(), v));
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
    const PARTS: [&str; 3] = [
        hh_core::modules::research::PROGRAM_READINGS_FLAG,
        prog::BOOTSTRAP_FLAG,
        hh_core::modules::cortex::UNLOCK_FLAG,
    ];
    if let Some(w) = without.iter().find(|w| !PARTS.contains(&w.as_str())) {
        return usage(format!("handsfree: --without {w}: one of {}", PARTS.join(", ")));
    }
    if !without.is_empty() && (start != Start::New || reference) {
        return usage("handsfree: --without leaves parts out of the new start only");
    }
    let mut set = read_set(&dir).map_err(Fail::Usage)?;
    set.override_vars(&vars).map_err(Fail::Usage)?;
    let config = load_config(&config_path)?;
    let rules = Rules::new(&config).map_err(Fail::Check)?;
    let stop_losing = stop_bar.map(|bar| Arc::new(StopLosing::new(bar, &seeds)));
    let opts = Opts { want, max_ticks: 4_000_000, trace, table, reference, start, without, stop_losing, knobs, save };
    Ok(Some(Read { seeds, seeds_given, threads, threads_given, quiet, json, set, config, rules, opts }))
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
        // 328: header lines are the set's variables; `--vars` overrides them.
        let (p, _) = parse_program("y", "@startup\nRESERVE = 3000\nwhile credits < RESERVE\n  idle\n").unwrap();
        assert_eq!(p.variables, vec![("RESERVE".to_string(), Fx::from_int(3000))]);
        let mut set = Set { programs: vec![p] };
        set.override_vars(&[("RESERVE".into(), Fx::from_int(5))]).unwrap();
        assert_eq!(set.programs[0].variables[0].1, Fx::from_int(5));
        assert!(set.override_vars(&[("NOPE".into(), Fx::ONE)]).is_err());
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

    /// The new start owns every programming unlock and the Cortex (its free point too); the
    /// old start only Programming and Conditional Logic; nothing is granted twice.
    #[test]
    fn the_starts_grant_their_unlocks_once() {
        let config = load_config(&format!("{}/../../{BASELINE}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut s = Session::new(&config, 1, None).unwrap();
        let mut old = s.state.clone();
        assert_eq!(grant(&mut old, true), ["programming", prog::LOGIC_FLAG, prog::IF_FLAG]);
        assert!(!prog::bootstrap_open(&old) && !hh_core::modules::cortex::unlocked(&old));
        assert_eq!(grant(&mut s.state, false).len(), 7);
        assert!(prog::bootstrap_open(&s.state) && hh_core::modules::cortex::unlocked(&s.state));
        assert_eq!(hh_core::modules::cortex::bonus_points(&s.rules, &s.state), 1);
        assert!(hh_core::modules::career::flag_set(&s.state, hh_core::modules::research::PROGRAM_READINGS_FLAG));
        assert!(grant(&mut s.state, false).is_empty(), "nothing is granted twice");
    }
}
