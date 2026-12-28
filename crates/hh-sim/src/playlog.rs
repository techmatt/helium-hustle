//! `hh-sim playlog FILE`: replays a human's play log (the web client writes
//! one per career, `web/PLAYLOGS.md`) and measures the career as
//! the ladder measures a sim player's ([`crate::career::Meter`]), in game
//! time, with real time from the log's wall clock (a sim player's is a human
//! model's projection); then reports where the human's real time went (speed
//! mix, pauses, sessions). `hh-sim vs-human` ([`crate::vs`]) sets the same
//! career beside the sim players'.
//!
//! A log is JSON lines, in the order the client sent them. The first is the
//! header (`kind: "header"`, `format: "hh-playlog/1"`): rules revision, config
//! hash and the config itself, seed, scenario, the repo commit (stamped by the
//! dev server), and any actions taken before the log began (`prior_actions`).
//! Every other line has `t` (wall-clock ms), `kind`, `tick`, `run`, `day` and
//! `speed`; `action` lines carry the action as applied at that tick (the
//! game's record), `checkpoint` lines the state's fingerprint.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::{Action, Config, Scenario, Session, Stamped, RULES_REVISION};
use serde::Serialize;
use serde_json::Value;

use crate::career::{GameResult, Meter};
use crate::experiment::{self, Cell, Loaded, Spec};
use crate::human::{Clock, Humans};
use crate::milestones::Milestones;
use crate::playrecord::PlayRecord;

pub mod runs;
mod today;
pub use today::{replay_today, today_report, Skip, Today};

pub const FORMAT: &str = "hh-playlog/1";

/// A line with a place in time: wall-clock ms, the career tick, the speed.
#[derive(Debug, Clone)]
struct Point {
    t: f64,
    tick: u64,
    speed: u32,
    kind: String,
    hidden: bool,
}

/// A parsed log.
pub struct Log {
    pub career: String,
    pub rules_revision: u32,
    pub config_hash: String,
    pub commit: String,
    pub config: Config,
    pub seed: u64,
    pub scenario: Option<Scenario>,
    pub actions: Vec<Stamped>,
    /// The last tick the log reached, and the fingerprint logged there, if any.
    pub last_tick: u64,
    pub last_fingerprint: Option<String>,
    points: Vec<Point>,
    /// Lines by kind, and actions the engine refused, by type.
    pub kinds: BTreeMap<String, u64>,
    pub rejected: BTreeMap<String, u64>,
    pub panels: BTreeMap<String, u64>,
    /// Lines dropped as repeats of an earlier line's `id`.
    pub duplicates: u64,
    /// The career used an accelerator (a boost, the autopilot or a debug
    /// speed): no human's pace, so `vs-human` refuses it.
    pub accelerated: bool,
    /// What loading had to bend: a config key the log lacks (today's default used) or
    /// one today's config dropped ([`tolerant_config`]).
    pub warnings: Vec<String>,
    /// Action lines this build can't read (an action since renamed or reshaped): their
    /// tick and why. Exact replay refuses a log with any; [`replay_today`] skips them.
    pub unreadable: Vec<(u64, String)>,
    /// The play record the log carries (logs from 135 on), if any.
    pub record: Option<PlayRecord>,
    /// The live autoplayer played part of the career (158): the tick it last handed the
    /// game back (its last move or switch-off, or a checkpoint log's `human_from_tick`).
    /// The human's play is read from there ([`Log::human_from`]).
    pub autoplayed_to: Option<u64>,
    /// The page was reloaded onto another rules revision mid-career (a `rebased` line, 528):
    /// the replay is this log's game only up to there.
    pub rebased: Option<Rebased>,
    /// Each finished run as the page logged it (528: the runs after a rebase).
    pub ended: Vec<runs::Logged>,
}

/// Where a log's page first changed rules: the tick, the revision it went to, and the last
/// fingerprint before it with its tick.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rebased {
    pub tick: u64,
    pub revision: u64,
    pub before: Option<(u64, String)>,
}

/// A logged config, read tolerantly (Matt, 2026-11-27): as it is if this build takes it;
/// else laid over today's config (`defaults`, configs/baseline.json: the one home of a
/// key's default), each key the log lacks taking today's value and each key today's
/// config no longer has dropped, with a warning for each. A module whose variant
/// changed keeps its logged parameters whole (another variant's keys aren't its).
pub fn tolerant_config(logged: &Value, defaults: Option<&Value>, warnings: &mut Vec<String>) -> Result<Config, String> {
    let err = match Config::from_value(logged) {
        Ok(c) => return Ok(c),
        Err(e) => e,
    };
    let Some(today) = defaults else { return Err(err) };
    let mut w = Vec::new();
    let merged = merge(logged, today, "", 0, &mut w);
    let c = Config::from_value(&merged).map_err(|e| format!("{err}\n(laid over today's defaults, still: {e})"))?;
    warnings.extend(w);
    Ok(c)
}

/// Merges by the config's own shape: the top, `modules`, each module and its `params`
/// (depths 0 to 3). A parameter's value is the log's whole: a map in one
/// (`starting_resources`) is data keyed by content id, not more keys.
fn merge(logged: &Value, today: &Value, path: &str, depth: u32, w: &mut Vec<String>) -> Value {
    let (Value::Object(l), Value::Object(t)) = (logged, today) else { return logged.clone() };
    if depth > 3 {
        return logged.clone();
    }
    if l.contains_key("variant") && l.get("variant") != t.get("variant") {
        return logged.clone();
    }
    let at = |k: &str| if path.is_empty() { k.to_string() } else { format!("{path}.{k}") };
    let mut out = serde_json::Map::new();
    for (k, tv) in t {
        match l.get(k) {
            Some(lv) => {
                out.insert(k.clone(), merge(lv, tv, &at(k), depth + 1, w));
            }
            None => {
                w.push(format!("config {}: not in the log; today's default {tv} used", at(k)));
                out.insert(k.clone(), tv.clone());
            }
        }
    }
    for (k, lv) in l {
        if !t.contains_key(k) {
            w.push(format!("config {}: no longer a key; the log's {lv} dropped", at(k)));
        }
    }
    Value::Object(out)
}

/// The page's fastest speed but a debug one (hh-core's `programs::GAME_SPEEDS`, the view's
/// `game_speeds`): a log that played faster used a debug speed, an accelerator.
pub const MAX_SPEED: u32 = {
    let s = hh_core::modules::programs::GAME_SPEEDS;
    s[s.len() - 1]
};

/// An accelerator's action (`hh_core::cheat::accelerates`).
pub fn is_accelerator(a: &Action) -> bool {
    matches!(a, Action::Cheat { cheat } if hh_core::cheat::accelerates(cheat))
}

/// The accelerators' cheat kinds as logged (`/action/cheat/kind`), for an action this
/// build can't read: it still counts by its kind. Matches [`is_accelerator`] (a test).
const ACCELERATOR_KINDS: &[&str] =
    &["boost", "autopilot", "cheat_building", "complete_research", "complete_quest", "warships", "to_arrival"];

fn accelerator_kind(v: &Value) -> bool {
    v.pointer("/action/cheat/kind").and_then(Value::as_str).is_some_and(|k| ACCELERATOR_KINDS.contains(&k))
}

fn field<'a>(v: &'a Value, k: &str, line: usize) -> Result<&'a Value, String> {
    v.get(k).ok_or_else(|| format!("line {line}: no {k:?}"))
}

fn as_u64(v: &Value, k: &str, line: usize) -> Result<u64, String> {
    field(v, k, line)?.as_u64().ok_or_else(|| format!("line {line}: {k:?} is not a whole number"))
}

impl Log {
    /// The first tick of the human's own play: 0, or the tick after the live autoplayer's
    /// last (158). `vs-human` reads the human from here.
    pub fn human_from(&self) -> u64 {
        self.autoplayed_to.map_or(0, |t| t + 1)
    }

    /// A log read strictly: its config as logged, or an error.
    pub fn parse(text: &str) -> Result<Log, String> {
        Log::parse_with(text, None)
    }

    /// A log read tolerantly against today's config (`defaults`, [`tolerant_config`]).
    pub fn parse_with(text: &str, defaults: Option<&Value>) -> Result<Log, String> {
        let mut lines = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty());
        let (_, first) = lines.next().ok_or("empty log")?;
        let h: Value = serde_json::from_str(first).map_err(|e| format!("line 1: {e}"))?;
        if h.get("kind").and_then(Value::as_str) != Some("header")
            || h.get("format").and_then(Value::as_str) != Some(FORMAT)
        {
            return Err(format!("line 1: not a {FORMAT} header"));
        }
        let mut warnings = Vec::new();
        let config = tolerant_config(field(&h, "config", 1)?, defaults, &mut warnings)
            .map_err(|e| format!("header config: {e}"))?;
        let seed = field(&h, "seed", 1)?
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or("header: seed is not a decimal string")?;
        let scenario: Option<Scenario> = match h.get("scenario") {
            None | Some(Value::Null) => None,
            Some(s) => Some(serde_json::from_value(s.clone()).map_err(|e| format!("header scenario: {e}"))?),
        };
        // One element at a time, as the action lines are (165: one stale prior action, from
        // a checkpoint's log on another build, refused the whole log): an unreadable one is
        // listed with them, an accelerator still counted by its kind.
        let mut actions: Vec<Stamped> = Vec::new();
        let mut prior_unreadable: Vec<(u64, String)> = Vec::new();
        let mut prior_accelerated = false;
        match h.get("prior_actions") {
            None | Some(Value::Null) => {}
            Some(Value::Array(list)) => {
                for (i, a) in list.iter().enumerate() {
                    match serde_json::from_value::<Stamped>(a.clone()) {
                        Ok(s) => actions.push(s),
                        Err(e) => {
                            let tick = a.get("tick").and_then(Value::as_u64).unwrap_or(0);
                            prior_unreadable.push((tick, format!("header prior_actions[{i}]: {e}")));
                            prior_accelerated |= accelerator_kind(a);
                        }
                    }
                }
            }
            Some(_) => return Err("header prior_actions: not a list".to_string()),
        }
        let text_of = |k: &str| h.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let mut log = Log {
            career: text_of("career"),
            rules_revision: h.get("rules_revision").and_then(Value::as_u64).unwrap_or(0) as u32,
            config_hash: text_of("config_hash"),
            commit: text_of("commit"),
            config,
            seed,
            scenario,
            actions: Vec::new(),
            last_tick: 0,
            last_fingerprint: None,
            points: Vec::new(),
            kinds: BTreeMap::new(),
            rejected: BTreeMap::new(),
            panels: BTreeMap::new(),
            duplicates: 0,
            accelerated: prior_accelerated || actions.iter().any(|a| is_accelerator(&a.action)),
            warnings,
            unreadable: prior_unreadable,
            record: None,
            // A checkpoint's log: its record starts fresh at that tick, so the first tick's
            // observation lists every goal met before it, the autoplayer's too.
            autoplayed_to: h.get("human_from_tick").and_then(Value::as_u64).map(|t| t + 1),
            rebased: None,
            ended: Vec::new(),
        };
        let mut record = PlayRecord::default();
        let mut has_record = false;
        // In tick, then wall-clock, order: a page's closing beacon can land
        // before a send still in flight, so file order may swap neighbors (ticks
        // never fall within a career; the clock could step back).
        let mut parsed: Vec<(usize, u64, f64, Value)> = Vec::new();
        // The first `rebased` line carries no tick: the next line that has one places it.
        let mut rebased: Option<Rebased> = None;
        let mut print: Option<(u64, String)> = None;
        // A line can reach the file twice (a send the page saw fail but the
        // server took): the second copy of an `id` is dropped.
        let mut seen = std::collections::BTreeSet::new();
        // The header too: a resent first batch repeats it.
        if let Some(id) = h.get("id").and_then(Value::as_str) {
            seen.insert(id.to_string());
        }
        for (i, l) in lines {
            let n = i + 1;
            let v: Value = serde_json::from_str(l).map_err(|e| format!("line {n}: {e}"))?;
            if let Some(id) = v.get("id").and_then(Value::as_str) {
                if !seen.insert(id.to_string()) {
                    log.duplicates += 1;
                    continue;
                }
            }
            if v.get("kind").and_then(Value::as_str) == Some("header") {
                log.duplicates += 1;
                continue;
            }
            let kind = field(&v, "kind", n)?.as_str().ok_or(format!("line {n}: kind"))?.to_string();
            *log.kinds.entry(kind).or_default() += 1;
            // Written at a later visit (a discarded save's career_end): no place in time.
            if v.get("offline").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            let t = field(&v, "t", n)?.as_f64().ok_or(format!("line {n}: t"))?;
            let tick = as_u64(&v, "tick", n)?;
            if rebased.is_none() && v.get("kind").and_then(Value::as_str) == Some("rebased") {
                let revision = v.get("revision").and_then(Value::as_u64).unwrap_or(0);
                rebased = Some(Rebased { tick: 0, revision, before: print.take() });
            } else if let Some(r) = rebased.as_mut().filter(|r| r.tick == 0) {
                r.tick = tick;
            } else if let Some(f) = v.get("fingerprint").and_then(Value::as_str) {
                print = Some((tick, f.to_string()));
            }
            parsed.push((n, tick, t, v));
        }
        parsed.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)));
        log.rebased = rebased;
        let mut held = Value::Null;
        let mut hidden = false;
        for (n, tick, t, v) in parsed {
            let kind = field(&v, "kind", n)?.as_str().ok_or(format!("line {n}: kind"))?.to_string();
            // The autoplayer's moves (`by`) and its switch-off (158).
            let by_autoplayer = v.get("by").and_then(Value::as_str) == Some("autoplayer");
            if by_autoplayer || (kind == "autoplay" && v.get("on").and_then(Value::as_bool) == Some(false)) {
                log.autoplayed_to = Some(log.autoplayed_to.map_or(tick, |t| t.max(tick)));
            }
            match kind.as_str() {
                "record_start" | "snapshot" | "landmark" | "event" | "run_end" => {
                    has_record = true;
                    record.read(&v);
                    if kind == "run_end" {
                        log.ended.push(runs::Logged::new(&v, &held));
                    } else if kind == "snapshot" {
                        held = v.clone();
                    }
                }
                "action" => {
                    let a: Action = match serde_json::from_value(field(&v, "action", n)?.clone()) {
                        Ok(a) => a,
                        Err(e) => {
                            log.unreadable.push((tick, format!("line {n}: {e}")));
                            // An accelerator still counts, by its kind, when its shape changed.
                            log.accelerated |= accelerator_kind(&v);
                            continue;
                        }
                    };
                    if is_accelerator(&a) {
                        log.accelerated = true;
                    }
                    actions.push(Stamped { tick, action: a });
                    // A fingerprint at this tick came before this action: stale.
                    if tick == log.last_tick {
                        log.last_fingerprint = None;
                    }
                }
                "rejected" => {
                    let t = v.pointer("/action/type").and_then(Value::as_str).unwrap_or("?");
                    *log.rejected.entry(t.to_string()).or_default() += 1;
                }
                "panel" => {
                    let p = v.get("panel").and_then(Value::as_str).unwrap_or("?");
                    *log.panels.entry(p.to_string()).or_default() += 1;
                }
                "hidden" => hidden = true,
                "visible" | "session_start" => hidden = false,
                _ => {}
            }
            // The fingerprint checks the replay only if logged at the last tick.
            if tick > log.last_tick {
                log.last_tick = tick;
                log.last_fingerprint = None;
            }
            if tick == log.last_tick {
                if let Some(f) = v.get("fingerprint").and_then(Value::as_str) {
                    log.last_fingerprint = Some(f.to_string());
                }
            }
            let speed = v.get("speed").and_then(Value::as_u64).unwrap_or(0) as u32;
            if speed > MAX_SPEED {
                log.accelerated = true;
            }
            // A jump ahead's or an autopilot's action starts the ticks its `jump_end` closes.
            let cheat = v.pointer("/action/cheat/kind").and_then(Value::as_str);
            let kind = if kind == "action" && matches!(cheat, Some("jump_ahead" | "autopilot")) {
                "jump_start".to_string()
            } else {
                kind
            };
            log.points.push(Point { t, tick, speed, kind, hidden });
        }
        log.actions = actions;
        log.record = has_record.then_some(record);
        Ok(log)
    }

    /// Active play seconds at each point: wall time from the first point,
    /// leaving out the closed time before each `session_start`.
    fn active_s(&self) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.points.len());
        let mut s = 0.0;
        for (i, p) in self.points.iter().enumerate() {
            if i > 0 && p.kind != "session_start" {
                s += ((p.t - self.points[i - 1].t) / 1000.0).max(0.0);
            }
            out.push(s);
        }
        out
    }
}

/// Where the human's real time went.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TimeUse {
    pub sessions: u64,
    pub active_s: f64,
    /// Seconds with the page closed between sessions (not play time).
    pub closed_s: f64,
    pub hidden_s: f64,
    /// Real seconds and ticks at each speed (0 is paused).
    pub at_speed_s: BTreeMap<u32, f64>,
    pub ticks_at_speed: BTreeMap<u32, u64>,
    /// Times the game was paused by the player (not by a run summary).
    pub pauses: u64,
    /// Ticks passed by the debug menu's jump ahead (not counted at any speed).
    pub jumped_ticks: u64,
}

fn time_use(log: &Log) -> TimeUse {
    let mut u = TimeUse::default();
    // Between a jump's action and its `jump_end` (a forced retirement's lines may come
    // between): every tick is jumped.
    let mut jumping = false;
    for (i, p) in log.points.iter().enumerate() {
        if p.kind == "jump_start" {
            jumping = true;
        } else if matches!(p.kind.as_str(), "jump_end" | "speed" | "continue" | "session_start" | "session_end") {
            // (A log from before `jump_end` existed never closes its jump: the player's
            // next move does.)
            jumping = false;
        }
        if p.kind == "session_start" {
            u.sessions += 1;
        }
        if p.kind == "speed" && p.speed == 0 {
            u.pauses += 1;
        }
        let Some(next) = log.points.get(i + 1) else { continue };
        let dt = ((next.t - p.t) / 1000.0).max(0.0);
        if next.kind == "session_start" {
            u.closed_s += dt;
            continue;
        }
        u.active_s += dt;
        if p.hidden {
            u.hidden_s += dt;
        }
        *u.at_speed_s.entry(p.speed).or_default() += dt;
        let ticks = next.tick.saturating_sub(p.tick);
        if jumping || next.kind == "jump_end" {
            u.jumped_ticks += ticks;
        } else {
            *u.ticks_at_speed.entry(p.speed).or_default() += ticks;
        }
    }
    u
}

/// The replayed career: its measures, how it ended, and the time use.
pub struct Replayed {
    pub game: GameResult,
    pub time: TimeUse,
    pub fingerprint: String,
    /// The log's last fingerprint matched the replay's at the last tick.
    pub matches: Option<bool>,
    /// The replayed state's career log (quests, research, projects, retirements),
    /// as `trace` prints a sim player's.
    pub career_log: String,
    /// A row a run ([`runs`]).
    pub runs: Vec<runs::RunRow>,
}

/// Replays the log tick by tick under a [`Meter`]; the career's real clock
/// comes from the log's wall clock (time at a tick before the next tick runs,
/// a pause included, counts toward that next tick). A decision is a tick
/// where the human applied actions.
pub fn replay(log: &Log, milestones: &Milestones) -> Result<Replayed, String> {
    if let Some((tick, e)) = log.unreadable.first() {
        return Err(format!(
            "{} action lines this build can't read (first at tick {tick}, {e}): replay it on its own revision (scripts/baseline.py), or best-effort (--today)",
            log.unreadable.len()
        ));
    }
    // Exact replay plays the log's own config: one patched from today's defaults is
    // another game (the tolerant load is for the record and --today).
    if let Some(w) = log.warnings.first() {
        return Err(format!(
            "the log's config needed today's defaults ({w}{}): the log is rules revision {}, this build {RULES_REVISION}: replay it on a build of that revision (scripts/baseline.py), best-effort on today's rules (playlog --today), or read its record (vs-human --skilled)",
            if log.warnings.len() > 1 { format!(", and {} more", log.warnings.len() - 1) } else { String::new() },
            log.rules_revision
        ));
    }
    let wall = std::time::Instant::now();
    let mut s = Session::new(&log.config, log.seed, log.scenario.as_ref())?;
    let mut meter = Meter::new(&s, milestones, &[]);
    let mut watch = runs::RunWatch::new(&s);
    let active = log.active_s();
    // The real seconds at which the career reached tick k: between the last
    // point before k and the first point at or after it, in proportion.
    let mut j = 0usize;
    let mut reached = |k: u64| -> f64 {
        while j + 1 < log.points.len() && log.points[j + 1].tick < k {
            j += 1;
        }
        let a = j;
        let b = (a..log.points.len()).find(|&x| log.points[x].tick >= k);
        match b {
            Some(b) if log.points[a].tick < k && log.points[b].tick > log.points[a].tick => {
                let (pa, pb) = (&log.points[a], &log.points[b]);
                active[a] + (active[b] - active[a]) * (k - pa.tick) as f64 / (pb.tick - pa.tick) as f64
            }
            Some(b) => active[b],
            None => active.last().copied().unwrap_or(0.0),
        }
    };
    let start = s.state.tick;
    let mut clock = Clock { points: vec![(start, 0.0)] };
    let mut i = 0usize;
    // Each run's events as last seen before it ended (`run.events` is cleared at
    // a retirement, forced in a tick or chosen by an action): (run, id -> the day
    // it fired). Seen after each tick and each tick's actions.
    let mut run_events: (u32, BTreeMap<String, u64>) = (s.state.career.run_number, s.state.run.events.clone());
    let mut ended_events: Vec<(u32, BTreeMap<String, u64>)> = Vec::new();
    // A log whose page changed rules is checked where it did.
    let before = log.rebased.as_ref().and_then(|x| x.before.as_ref());
    let mut held = false;
    let mut check = |s: &Session| {
        held |= before.is_some_and(|(tick, f)| *tick == s.state.tick && !held && s.state.fingerprint() == *f);
    };
    check(&s);
    let mut see = |s: &Session, run_events: &mut (u32, BTreeMap<String, u64>)| {
        if s.state.career.run_number != run_events.0 {
            let next = (s.state.career.run_number, s.state.run.events.clone());
            ended_events.push(std::mem::replace(run_events, next));
        } else if s.state.run.events.len() != run_events.1.len() {
            run_events.1 = s.state.run.events.clone();
        }
    };
    loop {
        // Every action stamped at this tick, then a look.
        let mut acted = 0u32;
        while i < log.actions.len() && log.actions[i].tick == s.state.tick {
            s.apply(&log.actions[i].action).map_err(|e| format!("action {i} at tick {}: {e}", s.state.tick))?;
            watch.see(&s);
            check(&s);
            i += 1;
            acted += 1;
        }
        if acted > 0 {
            meter.look(&s, acted);
            see(&s, &mut run_events);
        }
        if i < log.actions.len() && log.actions[i].tick < s.state.tick {
            return Err(format!("action {i}: tick {} is before tick {}", log.actions[i].tick, s.state.tick));
        }
        if s.state.tick >= log.last_tick && i >= log.actions.len() {
            break;
        }
        let k = s.state.tick + 1;
        let prev = clock.total();
        clock.points.push((k, reached(k).max(prev)));
        meter.tick(&mut s)?;
        watch.see(&s);
        check(&s);
        see(&s, &mut run_events);
    }
    ended_events.push(run_events);
    // Time at the last tick (deciding, paused) is played too.
    let end = active.last().copied().unwrap_or(0.0);
    if end > clock.total() {
        clock.points.push((s.state.tick, end));
    }
    let fingerprint = s.state.fingerprint();
    let matches = match &log.rebased {
        Some(_) => before.map(|_| held),
        None => log.last_fingerprint.as_ref().map(|f| *f == fingerprint),
    };
    let mut game = meter.finish(&s, log.seed, "human", Vec::new(), wall.elapsed().as_secs_f64());
    game.real_s = Some(clock.total());
    game.own_clock = Some(clock);
    let mut career_log = crate::objectives::career_log(&s.state);
    career_log.push_str("events by run (day fired):\n");
    for (run, events) in &ended_events {
        let mut by_day: Vec<(&u64, &String)> = events.iter().map(|(id, d)| (d, id)).collect();
        by_day.sort();
        let line = by_day.iter().map(|(d, id)| format!("{id}@{d}")).collect::<Vec<_>>().join(", ");
        let _ = writeln!(career_log, "  run {run}: {line}");
    }
    let p = &s.state.career.projects;
    let _ = writeln!(career_log, "projects at the end: done {:?}, progress {:?}", p.completions, p.progress);
    Ok(Replayed {
        game,
        time: time_use(log),
        fingerprint,
        matches,
        career_log,
        runs: runs::with_logged(watch.finish(), log),
    })
}

/// One line on the log's play record: what it holds, or that the log has none.
pub fn record_line(log: &Log) -> String {
    match &log.record {
        None => "play record: none".to_string(),
        Some(r) => format!(
            "play record: {} snapshots, {} milestones, {} landmarks, {} events, {} runs ended{}",
            r.snapshots,
            r.milestones.len(),
            r.landmarks.len(),
            r.events.len(),
            r.runs.len(),
            match r.start {
                Some((_, run, day, true)) =>
                    format!("; begun mid-career at run {run} day {day} (a game loaded without its record)"),
                _ => String::new(),
            }
        ),
    }
}

fn mins(s: f64) -> String {
    format!("{:.1}", s / 60.0)
}

/// The report: the log's stamp, whether the replay reproduces it, the
/// ladder's tables for this one career, and the time use.
pub fn report(path: &str, log: &Log, r: &Replayed, milestones: Milestones, humans: Humans) -> String {
    let mut t = String::new();
    let _ = writeln!(
        t,
        "{path}: career {}, seed {}, rules revision {}{}, config {}, commit {}",
        log.career,
        log.seed,
        log.rules_revision,
        if log.rules_revision != RULES_REVISION {
            format!(" (this engine plays {RULES_REVISION})")
        } else {
            String::new()
        },
        log.config_hash,
        if log.commit.is_empty() { "unknown" } else { &log.commit }
    );
    let _ = writeln!(
        t,
        "replayed {} actions to tick {} (run {}, {} retirements): fingerprint {} {}",
        log.actions.len(),
        log.last_tick,
        r.game.runs.len() + 1,
        r.game.retirements,
        r.fingerprint,
        match r.matches {
            _ if log.rebased.is_some() => "(not the log's: see below)".to_string(),
            Some(true) => "= the log's: final state reproduced".to_string(),
            Some(false) => format!("!= the log's {}: MISMATCH", log.last_fingerprint.as_deref().unwrap_or("")),
            None => "(the log has no fingerprint at its last tick to check)".to_string(),
        }
    );
    if let Some(x) = &log.rebased {
        let _ = writeln!(
            t,
            "REBASED: the page was reloaded onto rules revision {} at tick {}: only the runs that ended by then are this log's; {}",
            x.revision,
            x.tick,
            match (r.matches, &x.before) {
                (Some(true), Some((tick, _))) => format!("the state at tick {tick} is reproduced"),
                (_, Some((tick, f))) => format!("the state at tick {tick} is not the log's {f}: MISMATCH"),
                _ => "no fingerprint before it to check".to_string(),
            }
        );
    }
    if log.accelerated {
        let _ =
            writeln!(t, "ACCELERATED: an accelerator (boost, autopilot or debug speed) was used: not a human's pace");
    }
    if let Some(to) = log.autoplayed_to {
        let _ = writeln!(t, "AUTOPLAYER: the live autoplayer played to tick {to}; the human's play is from there");
    }
    for w in &log.warnings {
        let _ = writeln!(t, "warning: {w}");
    }
    let _ = writeln!(t, "{}", record_line(log));
    let cell = Cell::new(&log.config.name, "human", "human");
    let sum = experiment::summarize(&cell, std::slice::from_ref(&r.game), &milestones, &[("log".into(), None)]);
    let spec = Spec {
        name: "playlog".into(),
        note: String::new(),
        configs: Vec::new(),
        variants: Vec::new(),
        agents: Vec::new(),
        humans: vec!["log".into()],
        seeds: 1,
        first_seed: log.seed,
        retirements: r.game.retirements,
        max_ticks: log.last_tick,
        scenario: None,
        objectives: None,
    };
    let loaded = Loaded { spec, humans, milestones, objectives: Vec::new() };
    t.push('\n');
    t.push_str(&experiment::tables(&[sum], &loaded));
    t.push('\n');
    t.push_str(&runs::table(&r.runs, log.human_from()));
    let u = &r.time;
    let _ = writeln!(t, "\n## Where the real time went\n");
    let _ = writeln!(
        t,
        "{} sessions, {} min played ({} min of it hidden), {} min closed between sessions; {} pauses{}",
        u.sessions,
        mins(u.active_s),
        mins(u.hidden_s),
        mins(u.closed_s),
        u.pauses,
        if u.jumped_ticks > 0 { format!("; {} ticks jumped (cheat)", u.jumped_ticks) } else { String::new() }
    );
    let _ = writeln!(t, "\n| Speed | Real min | Share | Ticks |\n|---|---|---|---|");
    for (sp, secs) in &u.at_speed_s {
        let label = if *sp == 0 { "paused".to_string() } else { format!("{sp}x") };
        let _ = writeln!(
            t,
            "| {label} | {} | {:.0}% | {} |",
            mins(*secs),
            100.0 * secs / u.active_s.max(1e-9),
            u.ticks_at_speed.get(sp).copied().unwrap_or(0)
        );
    }
    let count = |m: &BTreeMap<String, u64>| -> String {
        if m.is_empty() {
            "-".into()
        } else {
            m.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
        }
    };
    let _ = writeln!(t, "\nActions applied: {}; refused by the engine: {}", log.actions.len(), count(&log.rejected));
    let _ = writeln!(t, "Panels opened: {}", count(&log.panels));
    let _ = writeln!(
        t,
        "Log lines by kind: {}{}",
        count(&log.kinds),
        if log.duplicates > 0 { format!(" ({} repeated lines dropped)", log.duplicates) } else { String::new() }
    );
    t.push('\n');
    t.push_str(&r.career_log);
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log_with(header_extra: Value, lines: &[Value]) -> Log {
        let c = crate::test_config();
        let mut h = serde_json::json!({
            "kind": "header", "format": FORMAT, "career": "t", "rules_revision": RULES_REVISION,
            "config_hash": c.hash(), "config": c, "seed": "1", "scenario": null, "prior_actions": [],
        });
        for (k, v) in header_extra.as_object().unwrap() {
            h[k] = v.clone();
        }
        let text: String = std::iter::once(&h).chain(lines).map(|l| format!("{l}\n")).collect();
        Log::parse(&text).unwrap()
    }

    fn line(kind: &str, tick: u64, extra: Value) -> Value {
        let mut l =
            serde_json::json!({"t": tick as f64, "kind": kind, "tick": tick, "run": 1, "day": tick, "speed": 1});
        for (k, v) in extra.as_object().unwrap() {
            l[k] = v.clone();
        }
        l
    }

    /// The logged kinds count as accelerators exactly as the engine's own list does.
    #[test]
    fn accelerator_kinds_match_the_engines_list() {
        let kinds = [
            serde_json::json!({"kind": "grant", "resource": "credits", "amount": "1"}),
            serde_json::json!({"kind": "set_boredom", "amount": "1"}),
            serde_json::json!({"kind": "jump_ahead", "days": 1}),
            serde_json::json!({"kind": "boost", "production": "2", "research": "2", "boredom": "1"}),
            serde_json::json!({"kind": "autopilot", "target": "end"}),
            serde_json::json!({"kind": "cheat_building"}),
            serde_json::json!({"kind": "complete_research"}),
            serde_json::json!({"kind": "complete_quest"}),
            serde_json::json!({"kind": "project_costs", "project": "starting_science", "costs": {}}),
            serde_json::json!({"kind": "warships", "count": 1}),
            serde_json::json!({"kind": "to_arrival"}),
            serde_json::json!({"kind": "earth_tech_row", "upgrade": "x"}),
            serde_json::json!({"kind": "programming_unlocks"}),
            serde_json::json!({"kind": "kept_research", "research": "programming"}),
            serde_json::json!({"kind": "sandbox", "on": true}),
        ];
        let mut found = 0;
        for cheat in kinds {
            let line = serde_json::json!({"action": {"type": "cheat", "cheat": cheat}});
            let a: Action = serde_json::from_value(line["action"].clone()).unwrap();
            assert_eq!(is_accelerator(&a), accelerator_kind(&line), "{line}");
            found += usize::from(is_accelerator(&a));
        }
        assert_eq!(found, ACCELERATOR_KINDS.len(), "every kind listed is a cheat");
    }

    /// The live autoplayer's moves and switch-off set where the human's play starts (158);
    /// a log without them is all human, and a checkpoint log's header carries it.
    #[test]
    fn autoplayer_moves_mark_where_the_human_takes_over() {
        let buy = serde_json::json!({"type": "buy", "building": "solar_panel"});
        let human = log_with(serde_json::json!({}), &[line("action", 5, serde_json::json!({"action": buy}))]);
        assert_eq!((human.autoplayed_to, human.human_from()), (None, 0));
        let mixed = log_with(
            serde_json::json!({}),
            &[
                line("autoplay", 0, serde_json::json!({"on": true})),
                line("action", 40, serde_json::json!({"action": buy, "by": "autoplayer"})),
                line("autoplay", 90, serde_json::json!({"on": false})),
                line("action", 120, serde_json::json!({"action": buy})),
            ],
        );
        assert_eq!(mixed.human_from(), 91);
        assert!(!mixed.accelerated, "the autoplayer is no accelerator");
        assert_eq!(mixed.actions.len(), 2, "its moves replay with the rest");
        let resumed = log_with(serde_json::json!({"human_from_tick": 300}), &[]);
        assert_eq!(resumed.human_from(), 302, "the record's catch-up tick is the autoplayer's");
    }

    /// A checkpoint log's prior action this build can't read is listed as unreadable, as an
    /// action line's is; the log still loads (165: the whole log was refused).
    #[test]
    fn an_unreadable_prior_action_is_listed_not_fatal() {
        let prior = serde_json::json!([
            {"tick": 3, "action": {"type": "buy", "building": "solar_panel"}},
            {"tick": 7, "action": {"type": "frobnicate"}},
            {"tick": 9, "action": {"type": "cheat", "cheat": {"kind": "boost", "shape": "old"}}},
        ]);
        let log = log_with(serde_json::json!({"prior_actions": prior}), &[]);
        assert_eq!(log.actions.len(), 1);
        assert_eq!(log.unreadable.iter().map(|u| u.0).collect::<Vec<_>>(), vec![7, 9]);
        assert!(log.accelerated, "an unreadable boost still counts by its kind");
    }
}
