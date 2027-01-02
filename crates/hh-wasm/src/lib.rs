//! Thin wasm-bindgen layer over `hh-core` and `hh-sim`'s players in the page (the debug
//! autopilot, the live autoplayer, the play record). No rules live here.
//!
//! Configs, states, actions, views and records cross the boundary as JSON
//! strings; seeds are decimal strings (any `u64`). Errors (bad JSON, a bad
//! seed, an invalid config, an illegal action) are thrown as JavaScript
//! strings. A state carries its config, so calls after `new_game` take only it.

use std::cell::RefCell;

use hh_core::said::Said;
use hh_core::{Action, Config, GameState, Record, Rules, Scenario};
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn to_json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).expect("engine types serialize")
}

fn err(e: String) -> JsValue {
    JsValue::from_str(&e)
}

fn parse_seed(seed: &str) -> Result<u64, JsValue> {
    seed.trim().parse().map_err(|_| err(format!("bad seed {seed:?}: expected a decimal u64 string")))
}

fn config(json: &str) -> Result<Config, JsValue> {
    Config::from_json(json).map_err(err)
}

/// `json` read as a `T`, `what` naming it in the error thrown.
fn parse<T: serde::de::DeserializeOwned>(json: &str, what: &str) -> Result<T, JsValue> {
    serde_json::from_str(json).map_err(|e| err(format!("bad {what} JSON: {e}")))
}

// Two caches, so a page wake (advance_run, then view on the state it returned) neither
// rebuilds the rules nor parses the state twice (094: about a third of a wake's engine
// time). Neither changes a result: the rules are rebuilt from an equal config, and a
// state's JSON parses back to an equal state (`cached_state_matches_a_fresh_parse`).
thread_local! {
    /// What the last panic said, until read ([`last_panic`]).
    static PANIC: RefCell<String> = const { RefCell::new(String::new()) };
    /// The rules last built, reused while states carry an equal config.
    static RULES: RefCell<Option<Rules>> = const { RefCell::new(None) };
    /// The last state handed out as JSON, with that JSON: a call on the same string
    /// takes a copy instead of parsing it, with the day's marks no JSON holds (`Today`'s `serde(skip)`). Only
    /// the game in play goes here: a probe or another save's state would lose the marks.
    static LAST: RefCell<Option<(String, GameState)>> = const { RefCell::new(None) };
}

/// Keeps what a panic says for [`last_panic`]: the page itself sees only wasm's "unreachable".
#[wasm_bindgen(start)]
pub fn keep_panics() {
    std::panic::set_hook(Box::new(|info| {
        let said = info.to_string();
        PANIC.with(|p| {
            if let Ok(mut p) = p.try_borrow_mut() {
                *p = said;
            }
        });
    }));
}

/// (612) What the last panic said, once; empty when there was none.
#[wasm_bindgen]
pub fn last_panic() -> String {
    PANIC.take()
}

/// The rules for a state's config, built once per config.
fn rules_for(g: &GameState) -> Result<Rules, JsValue> {
    RULES.with_borrow_mut(|cached| {
        if let Some(r) = cached.as_ref().filter(|r| *r.config == *g.config) {
            return Ok(r.clone());
        }
        let r = Rules::for_state(g).map_err(err)?;
        *cached = Some(r.clone());
        Ok(r)
    })
}

/// A state's JSON, kept with the state for the next call on that string.
fn hand_out(g: GameState) -> String {
    let json = g.to_json();
    LAST.with_borrow_mut(|last| *last = Some((json.clone(), g)));
    json
}

/// A state and the rules it plays under, checked to fit.
fn load(state_json: &str) -> Result<(Rules, GameState), JsValue> {
    let cached = LAST.with_borrow(|last| last.as_ref().filter(|(j, _)| j == state_json).map(|(_, g)| g.clone()));
    let g = match cached {
        Some(g) => g,
        None => GameState::from_json(state_json).map_err(err)?,
    };
    let r = rules_for(&g)?;
    r.check_state(&g).map_err(err)?;
    Ok((r, g))
}

#[wasm_bindgen]
pub fn version() -> String {
    hh_core::VERSION.to_string()
}

/// `hh_core::RULES_REVISION`: the revision a save is tagged with; one from another is tried
/// as it is on the current config (docs/rulings/engine.md, *Saves*).
#[wasm_bindgen]
pub fn rules_revision() -> u32 {
    hh_core::RULES_REVISION
}

#[wasm_bindgen]
pub fn content_hash() -> String {
    hh_core::content_hash()
}

/// Checks a config. Returns `{"config": <resolved>, "hash": "<16 hex>"}`.
#[wasm_bindgen]
pub fn resolve_config(config_json: &str) -> Result<String, JsValue> {
    let c = config(config_json)?;
    Ok(to_json(&serde_json::json!({ "hash": c.hash(), "config": c })))
}

/// The act scenes, texts filled in (`hh_core::content::SceneView`; display only).
#[wasm_bindgen]
pub fn scenes() -> String {
    to_json(&hh_core::content().scenes_view())
}

/// Every panel's intro and help line (`content/panels.json`; display only):
/// `[{id, place, text, vars?}]`.
#[wasm_bindgen]
pub fn panel_texts() -> String {
    to_json(hh_core::content::panel_texts())
}

/// The embedded scenarios: `[{name, description, start}]`.
#[wasm_bindgen]
pub fn scenarios() -> String {
    to_json(hh_core::scenarios())
}

/// A new game at tick 0, or from an embedded scenario when `scenario` is
/// non-empty.
#[wasm_bindgen]
pub fn new_game(config_json: &str, seed: &str, scenario: &str) -> Result<String, JsValue> {
    let r = Rules::new(&config(config_json)?).map_err(err)?;
    let s: Option<&Scenario> = if scenario.is_empty() { None } else { Some(hh_core::scenario(scenario).map_err(err)?) };
    Ok(hand_out(r.start(parse_seed(seed)?, s)))
}

/// Runs `ticks` ticks; returns the new state.
#[wasm_bindgen]
pub fn advance(state_json: &str, ticks: u32) -> Result<String, JsValue> {
    let (r, mut g) = load(state_json)?;
    r.advance(&mut g, ticks as u64);
    Ok(hand_out(g))
}

/// Runs up to `ticks` ticks, stopping after a tick that retired the run
/// (forced), changed the active quest, ended the timeline or fought an arrival wave
/// (232), so the client can show the retirement, the story modal or the battle before
/// playing on; and after a tick on which a `set speed` line ran (359: `speed`, 0 for
/// `pause`), so the client's clock takes the new speed from that day; and, with `watch` set
/// (416: `""` watches nothing, else a [`Watch`] as JSON), after a tick on which a pointer
/// passed a `breakpoint` line (`break_at`, the first) or, with `loads`, a `load` line failed
/// (`load_failed`: the first not among the `[program, line]` pairs already broken on, with
/// why) or (441) was held back by its tab's unsaved edits (`load_held`, likewise against
/// `held`), all, `speed` too (446), also kept on a tick that stopped it for another reason.
/// Returns `{"state": <the new state's
/// JSON, as a string>, "lines": <the program lines run over the ticks,
/// hh_core::view::LinesRun>, "stopped": <it stopped early>, "ran": <the ticks
/// run>}`, with, when there is one, `beat` (it stopped at a big beat), the four named above
/// and `replaced` (446: the programs loaded over that day): a client
/// drawing once per several days colors each line by the whole span, not by
/// its last day. The ticks run are the state's `tick` minus the old one.
#[wasm_bindgen]
pub fn advance_run(state_json: &str, ticks: u32, watch: &str) -> Result<String, JsValue> {
    advance_run_with(state_json, ticks, watch, None)
}

/// (416) What a page's [`advance_run`] stops for besides its usual stops: every `breakpoint` line
/// passed, and with `loads` (Settings' break on load failure) a failed `load` line not among
/// those pairs (`[program, line]`, the lines broken on already), or (441) one held back by
/// unsaved edits not among `held`'s pairs.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Watch {
    loads: Option<Vec<(u32, u32)>>,
    held: Vec<(u32, u32)>,
}

/// (416) A watched `load` line that failed: where, and why (`programs::load_failed_why`).
#[derive(Serialize)]
struct LoadFailed {
    program: u32,
    line: u32,
    why: Said,
}

/// (441) A watched `load` line held back: where, the tab whose unsaved edits held it, and why
/// (`programs::load_held_why`).
#[derive(Serialize)]
struct LoadHeld {
    program: u32,
    line: u32,
    tab: u32,
    why: Said,
}

/// [`advance_run`], with a [`Recorder`] watching each tick: its new record lines come
/// back as `record` (a JSON array of `hh_sim::playrecord::Line`).
fn advance_run_with(
    state_json: &str,
    ticks: u32,
    watch: &str,
    mut rec: Option<&mut Recorder>,
) -> Result<String, JsValue> {
    let watch: Option<Watch> = if watch.is_empty() { None } else { Some(parse(watch, "watch")?) };
    let loads = watch.as_ref().and_then(|w| w.loads.as_ref().map(|loads| (loads, &w.held)));
    let (r, mut g) = load(state_json)?;
    let run = g.career.run_number;
    let quest = active_quest_id(&g);
    // A fall starts a new timeline at run 1: a fall in run 1 changes neither above.
    let ended = g.saga.ended;
    let waves = |g: &hh_core::GameState| g.saga.timeline.as_ref().map_or(0, |t| t.battle.fights.len());
    let fought = waves(&g);
    // A big beat's occasion (any scene trigger) stops the chunk, its slides shown on its day
    // (234: a jump or a background tab's catch-up showed First Contact only years on).
    let beats_met = hh_core::modules::timeline::beats_met;
    let beats = beats_met(&r, &g);
    let mut lines = hh_core::view::LinesRun::starting(&g);
    let mut stopped = false;
    let mut beat = false;
    let mut speed = None;
    let mut load_failed = None;
    let mut load_held = None;
    let mut break_at = None;
    let mut ran = 0u32;
    let mut record = Vec::new();
    for _ in 0..ticks {
        if let Some(rec) = rec.as_deref_mut() {
            rec.rec.before(&g);
        }
        r.advance(&mut g, 1);
        ran += 1;
        lines.note(&g);
        if let Some(rec) = rec.as_deref_mut() {
            record.extend(rec.rec.observe(&rec.ms, &r, &g, true));
        }
        // 416: a `breakpoint` passed or a watched `load` failed (441: or held back) this tick, kept even when the tick
        // stops the chunk for another reason (a quest change, a wave).
        if watch.is_some() {
            break_at = g.run.today.breakpoints.0.first().copied();
        }
        if let Some((skip, skip_held)) = loads {
            load_failed = hh_core::modules::programs::loads_failed_today(&g)
                .into_iter()
                .find(|l| !skip.contains(l))
                .map(|(program, line)| LoadFailed {
                    program,
                    line,
                    why: hh_core::modules::programs::load_failed_why(&g, program, line),
                });
            load_held = hh_core::modules::programs::loads_held_today(&g)
                .into_iter()
                .find(|&(program, line, _)| !skip_held.contains(&(program, line)))
                .map(|(program, line, tab)| LoadHeld {
                    program,
                    line,
                    tab,
                    why: hh_core::modules::programs::load_held_why(tab),
                });
        }
        // 359: kept on a tick that stops for another reason too (446), as a break is.
        speed = hh_core::modules::programs::speed_asked(&g);
        beat = beats_met(&r, &g) != beats;
        if beat
            || g.career.run_number != run
            || active_quest_id(&g) != quest
            || g.saga.ended != ended
            || waves(&g) != fought
        {
            stopped = true;
            break;
        }
        if speed.is_some() || load_failed.is_some() || load_held.is_some() || break_at.is_some() {
            break;
        }
    }
    #[derive(Serialize)]
    struct Advanced {
        state: String,
        lines: hh_core::view::LinesRun,
        stopped: bool,
        /// It stopped at a big beat's moment (any scene trigger's, `timeline::beats_met`): a
        /// jump stops there too.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        beat: bool,
        ran: u32,
        /// (359) The game speed a `set speed` line asked for on the last tick run (0:
        /// `pause`); the chunk stopped there.
        #[serde(skip_serializing_if = "Option::is_none")]
        speed: Option<u32>,
        /// (416) A watched `load` line that failed on the last tick run, and why; the chunk
        /// stopped there.
        #[serde(skip_serializing_if = "Option::is_none")]
        load_failed: Option<LoadFailed>,
        /// (441) A watched `load` line held back by unsaved edits on the last tick run; the
        /// chunk stopped there.
        #[serde(skip_serializing_if = "Option::is_none")]
        load_held: Option<LoadHeld>,
        /// (416) With a watch, the first `breakpoint` line a pointer passed on the last tick run,
        /// `[program, line]`; the chunk stopped there.
        #[serde(skip_serializing_if = "Option::is_none")]
        break_at: Option<(u32, u32)>,
        /// (446) The programs loaded over that day after one of those lines ran: the line's
        /// number names another line now.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        replaced: Vec<u32>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        record: Vec<hh_sim::playrecord::Line>,
    }
    let replaced = g.run.today.replaced.0.clone();
    let state = hand_out(g);
    Ok(to_json(&Advanced {
        state,
        lines,
        stopped,
        beat,
        ran,
        speed,
        load_failed,
        load_held,
        break_at,
        replaced,
        record,
    }))
}

/// The play record a career's log keeps as it plays (`hh_sim::playrecord`; Matt,
/// 2026-11-27): the page feeds it every state it reaches, and logs the lines it returns.
/// Observation only: it never changes a game.
#[wasm_bindgen]
pub struct Recorder {
    rec: hh_sim::playrecord::Recorder,
    ms: hh_sim::milestones::Milestones,
    /// A new record's first lines, until `take_start`.
    start: Vec<hh_sim::playrecord::Line>,
}

#[wasm_bindgen]
impl Recorder {
    /// A record from the state now (`resumed`: the career began before it); its first
    /// lines are `take_start`'s.
    #[wasm_bindgen(constructor)]
    pub fn new(state_json: &str, resumed: bool) -> Result<Recorder, JsValue> {
        let (r, g) = load(state_json)?;
        let ms = milestones()?;
        let (rec, start) = hh_sim::playrecord::Recorder::new(&ms, &r, &g, resumed);
        Ok(Recorder { rec, ms, start })
    }

    /// A record saved with `to_json`, resumed.
    pub fn restore(json: &str) -> Result<Recorder, JsValue> {
        let rec = parse(json, "recorder")?;
        Ok(Recorder { rec, ms: milestones()?, start: Vec::new() })
    }

    /// The lines a new record starts with (once).
    pub fn take_start(&mut self) -> String {
        to_json(&std::mem::take(&mut self.start))
    }

    pub fn to_json(&self) -> String {
        to_json(&self.rec)
    }

    /// The lines the state now (after actions, or a jump) adds to the record.
    pub fn observe(&mut self, state_json: &str) -> Result<String, JsValue> {
        let (r, g) = load(state_json)?;
        Ok(to_json(&self.rec.observe(&self.ms, &r, &g, false)))
    }

    /// [`advance_run`], recorded tick by tick.
    pub fn advance_run(&mut self, state_json: &str, ticks: u32, watch: &str) -> Result<String, JsValue> {
        advance_run_with(state_json, ticks, watch, Some(self))
    }
}

/// The active quest's id: a change is a main-story transition, whose modal pauses the
/// game on the day it happened (a fast speed's wake would otherwise play on past it).
fn active_quest_id(g: &GameState) -> Option<&'static str> {
    hh_core::modules::events::active_quest(g).map(|e| e.id.as_str())
}

/// Applies an action (`{"type": "buy", "building": "solar_panel"}`) between
/// ticks; returns the new state or throws why it can't.
#[wasm_bindgen]
pub fn apply(state_json: &str, action_json: &str) -> Result<String, JsValue> {
    let (r, mut g) = load(state_json)?;
    let a: Action = parse(action_json, "action")?;
    r.apply(&mut g, &a).map_err(err)?;
    Ok(hand_out(g))
}

/// Whether the state takes an action, tried on a copy: [`apply`] with nothing kept, so the state last handed
/// out still has its day's unsaved marks (`Today`'s `serde(skip)`, a broken `load` line among them).
#[wasm_bindgen]
pub fn takes(state_json: &str, action_json: &str) -> Result<bool, JsValue> {
    let (r, mut g) = load(state_json)?;
    let a: Action = parse(action_json, "action")?;
    Ok(r.apply(&mut g, &a).is_ok())
}

/// A program's lines (a JSON entries array) as the text editor's text
/// (`hh_core::program_text::to_text`).
#[wasm_bindgen]
pub fn program_text(entries_json: &str) -> Result<String, JsValue> {
    let entries: Vec<hh_core::state::Entry> = parse(entries_json, "entries")?;
    Ok(hh_core::program_text::to_text(&entries))
}

/// Reads the text editor's text, a draft of program `program`, for the state's run:
/// `{"entries": [...], "lines": [{"entry", "status", "reason", "requires", "warning"}]}`, one `lines`
/// item per text line (`hh_core::program_text::parse_draft`).
#[wasm_bindgen]
pub fn parse_program_text(state_json: &str, text: &str, program: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&hh_core::program_text::parse_draft(&r, &g, text, program)))
}

/// (663) A number as a program line reads it, plain or short (`1.5k`), written plain (`1500`); nothing when it is none.
#[wasm_bindgen]
pub fn read_number(text: &str) -> Option<String> {
    hh_core::program_text::numeral(text).ok().map(hh_core::program_text::number)
}

/// (663) A whole number from 0 as a program line counts with it, plain or short; nothing when it is none, or too large.
#[wasm_bindgen]
pub fn read_count(text: &str) -> Option<u32> {
    hh_core::program_text::whole_number(text).ok()
}

/// (663) A number as a program line writes it (`1000000` is `1M`); `text` back when it is none.
#[wasm_bindgen]
pub fn written_number(text: &str) -> String {
    hh_core::program_text::numeral(text).map_or_else(|_| text.to_string(), hh_core::program_text::written)
}

/// (387) The Text mode's colors: each line of `text` as its colored spans,
/// `[[{"from", "to", "kind", "resource"?}]]` (`hh_core::program_highlight::tokens`).
#[wasm_bindgen]
pub fn program_tokens(text: &str) -> String {
    to_json(&hh_core::program_highlight::tokens(text))
}

/// The text editor's instruction panel for the state's run, `text` a draft of program `program` and
/// `cursor` the text line the caret is on: `[{"name", "items": [{"label", "text", "card", "choices"?, "unavailable"?, "forms"?}]}]` (`forms`: its longer forms, items of the same shape) (lines never unlocked this career left out)
/// (`hh_core::program_text::instructions`).
#[wasm_bindgen]
pub fn program_instructions(state_json: &str, text: &str, cursor: u32, program: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    let g = hh_core::program_text::drafted(&r, &g, text, program);
    Ok(to_json(&hh_core::program_text::instructions(&r, &g, text, cursor as usize)))
}

/// (461) The Text mode's gray completion of text line `line` of a draft of program `program`, the
/// caret at its end:
/// `{"show", "back", "insert"}`, or `null` (`hh_core::program_text::complete_draft`).
#[wasm_bindgen]
pub fn program_complete(state_json: &str, text: &str, line: u32, program: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&hh_core::program_text::complete_draft(&r, &g, text, line as usize, program)))
}

/// (615) The click-to-fix of each red line there is one for, (616) and of each warned one, in `text`, a draft of program `program`:
/// `[{"line", "kind", "at", "text", "select"?}]` (`hh_core::program_text::fixes`).
#[wasm_bindgen]
pub fn program_fixes(state_json: &str, text: &str, program: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&hh_core::program_text::fixes(&r, &g, text, program)))
}

/// (620) A draft's text after the rename `action_json` (`rename_loadout` or `rename_talents`), asked before it
/// is applied, or `null` where it changes nothing (`hh_core::modules::programs::renamed_draft`).
#[wasm_bindgen]
pub fn renamed_draft(state_json: &str, action_json: &str, text: &str) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    let a: Action = parse(action_json, "action")?;
    Ok(to_json(&hh_core::modules::programs::renamed_draft(&r, &g, &a, text)))
}

/// (512) What each word of text line `line` of a draft of program `program` is, or comes to now:
/// `[{"from", "to", "role", "card"?, "main"?, "said": [{"row", "vars"}]}]`
/// (`hh_core::program_hovers::draft_line`).
#[wasm_bindgen]
pub fn draft_line_hovers(state_json: &str, text: &str, line: u32, program: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    let g = hh_core::program_text::drafted(&r, &g, text, program);
    Ok(to_json(&hh_core::program_hovers::draft_line(&r, &g, text, line as usize, program)))
}

/// (512) The same for line `line` of program `program` as it stands, for Blocks
/// (`hh_core::program_hovers::program_line`).
#[wasm_bindgen]
pub fn program_line_hovers(state_json: &str, program: u32, line: u32) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&hh_core::program_hovers::program_line(&r, &g, program, line as usize)))
}

/// (432) One step of the Cortex's planner mode: `plan_json` (a Cortex setup the page holds,
/// no part of any state) after `edit_json` (`hh_core::modules::cortex::PlanEdit`; `""`: no
/// edit), as `{"setup", "view"}` (`hh_core::view::Planned`). A refused edit throws why.
#[wasm_bindgen]
pub fn cortex_plan(plan_json: &str, edit_json: &str) -> Result<String, JsValue> {
    let plan = parse(plan_json, "plan")?;
    let edit: Option<hh_core::modules::cortex::PlanEdit> = match edit_json {
        "" => None,
        j => Some(parse(j, "plan edit")?),
    };
    Ok(to_json(&hh_core::view::cortex_planned(&plan, edit.as_ref()).map_err(err)?))
}

/// (489) Everything the next run starts with if this one retired now, by source, and (650) the years
/// before it (`hh_core::view::next_start`): it plays a retirement on a copy, so the page asks only while
/// the Retirement panel is open.
#[wasm_bindgen]
pub fn next_start(state_json: &str) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&hh_core::view::next_start(&r, &g)))
}

/// Display data (`hh_core::View`, docs/architecture-view.md): everything a
/// client shows and can do.
#[wasm_bindgen]
pub fn view(state_json: &str) -> Result<String, JsValue> {
    let (r, g) = load(state_json)?;
    Ok(to_json(&r.view(&g)))
}

/// The state's fingerprint (16 hex digits).
#[wasm_bindgen]
pub fn fingerprint(state_json: &str) -> Result<String, JsValue> {
    Ok(load(state_json)?.1.fingerprint())
}

/// A stored game (a slot's, a checkpoint's) from another rules revision or config, tried on this build's config (290,
/// Matt's *Saves* ruling): the state as it is, `config_json`'s config in place of its own.
/// Throws when the engine can't load the result (the caller says so, or sets the save aside). Not kept as the
/// state last handed out: the page reads other slots and checkpoints this way with a game in play.
#[wasm_bindgen]
pub fn rebase_config(state_json: &str, config_json: &str) -> Result<String, JsValue> {
    let mut g = GameState::from_json(state_json).map_err(err)?;
    g.config = std::sync::Arc::new(config(config_json)?);
    let r = rules_for(&g)?;
    r.check_state(&g).map_err(err)?;
    // This build may read a line the older one kept as red text: the tabs' red lines and variables,
    // read again.
    hh_core::modules::programs::variables::refresh(&r, &mut g);
    Ok(g.to_json())
}

/// The state's config hash (what a save is tagged with).
#[wasm_bindgen]
pub fn config_hash(state_json: &str) -> Result<String, JsValue> {
    Ok(load(state_json)?.0.config_hash)
}

/// Plays the golden game (`hh_core::driver`: the golden seed, length and
/// policy, on `config_json`) in wasm. Returns `{"fingerprint", "config_hash",
/// "record"}`: the parity check compares the fingerprint and config hash with
/// the native pins and replays the record through this API.
#[wasm_bindgen]
pub fn play_golden(config_json: &str) -> Result<String, JsValue> {
    let c = config(config_json)?;
    let s = hh_core::driver::golden_session(&c).map_err(err)?;
    Ok(to_json(&serde_json::json!({
        "fingerprint": s.state.fingerprint(),
        "config_hash": c.hash(),
        "record": s.record(),
    })))
}

/// The debug autopilot (`hh_sim::autopilot`, an accelerator): a sim player
/// plays the client's game on, honestly, toward a target. The client calls
/// [`Autopilot::step`] in chunks (so the page stays live), then takes the state
/// and the stamped actions to append to its record.
#[wasm_bindgen]
pub struct Autopilot {
    ap: hh_sim::autopilot::Autopilot,
    /// Actions already handed out by [`Autopilot::take_actions`].
    taken: usize,
}

#[wasm_bindgen]
impl Autopilot {
    /// `target`: `milestone`, `quest`, `end` or `current:<quest id>`; `agent`: a sim player's spec
    /// (empty: the default); `boost`: `production,research,boredom` (empty: no
    /// boost action); `budget`: ticks before it gives up; `met_json`: the step
    /// ids (`["milestone:M1", ...]`) already met in the career, kept by the
    /// client from earlier runs of the autopilot.
    #[wasm_bindgen(constructor)]
    pub fn new(
        state_json: &str,
        target: &str,
        agent: &str,
        boost: &str,
        budget: u32,
        met_json: &str,
    ) -> Result<Autopilot, JsValue> {
        use hh_sim::autopilot as a;
        let g = GameState::from_json(state_json).map_err(err)?;
        let ms = milestones()?;
        let target = a::Target::parse(target).map_err(err)?;
        let agent = if agent.trim().is_empty() { a::DEFAULT_AGENT } else { agent.trim() };
        let boost = if boost.trim().is_empty() { None } else { Some(a::parse_boost(boost.trim()).map_err(err)?) };
        let met: Vec<String> = parse(met_json, "met")?;
        let ap = a::Autopilot::new(g, ms, agent, target, boost, budget as u64, &met).map_err(err)?;
        Ok(Autopilot { ap, taken: 0 })
    }

    /// Plays up to `ticks` more; returns its status (`hh_sim::autopilot::Status`).
    pub fn step(&mut self, ticks: u32) -> String {
        to_json(&self.ap.step(ticks as u64))
    }

    /// [`Autopilot::step`] with `rec` following each tick and each look: returns
    /// `{"status": <as step's>, "record": [<the record's new lines>]}`.
    pub fn step_recorded(&mut self, ticks: u32, rec: &mut Recorder) -> String {
        use hh_sim::autopilot::Watched;
        let mut record = Vec::new();
        let status = self.ap.step_watched(ticks as u64, |w, s| match w {
            Watched::BeforeTick => rec.rec.before(&s.state),
            Watched::AfterTick => record.extend(rec.rec.observe(&rec.ms, &s.rules, &s.state, true)),
            Watched::Look => record.extend(rec.rec.observe(&rec.ms, &s.rules, &s.state, false)),
        });
        to_json(&serde_json::json!({ "status": status, "record": record }))
    }

    pub fn state(&self) -> String {
        self.ap.state().to_json()
    }

    /// The stamped actions (`[{tick, action}]`) applied since the last call.
    pub fn take_actions(&mut self) -> String {
        let all = self.ap.actions();
        let new = &all[self.taken..];
        self.taken = all.len();
        to_json(new)
    }
}

/// The live autoplayer (`hh_sim::live`; Matt, 2026-11-28): a sim player that plays the
/// page's game at the page's speed. The page calls [`Autoplayer::look`] when the ticks
/// it returned last have passed, and applies the actions it returns through its own
/// action path.
#[wasm_bindgen]
pub struct Autoplayer {
    live: hh_sim::live::Live,
}

#[wasm_bindgen]
impl Autoplayer {
    /// `player`: `casual`, `medium`, `skilled`, `strong` or `expert`; `ideology`: `none` or an axis.
    #[wasm_bindgen(constructor)]
    pub fn new(state_json: &str, player: &str, ideology: &str) -> Result<Autoplayer, JsValue> {
        let (_, g) = load(state_json)?;
        Ok(Autoplayer { live: hh_sim::live::Live::new(g, player, ideology).map_err(err)? })
    }

    /// Another player or ideology: a fresh seat, looking at once.
    pub fn set(&mut self, player: &str, ideology: &str) -> Result<(), JsValue> {
        self.live.set(player, ideology).map_err(err)
    }

    /// The agent spec playing now.
    pub fn spec(&self) -> String {
        self.live.spec.clone()
    }

    /// A look at the page's state now: `{"actions": [<Action>...], "next": <ticks to
    /// the next look>}`.
    pub fn look(&mut self, state_json: &str) -> Result<String, JsValue> {
        let (_, g) = load(state_json)?;
        Ok(to_json(&self.live.look(g)))
    }
}

/// The autoplayer's choices: `{"params": [{"id", "label", "options": [{"id", "says"}]}]}`
/// (more parameters join the list).
#[wasm_bindgen]
pub fn autoplayer_info() -> String {
    let players: Vec<_> =
        hh_sim::live::PLAYERS.iter().map(|(id, says)| serde_json::json!({ "id": id, "says": says })).collect();
    let ideologies: Vec<_> = hh_sim::live::ideologies()
        .into_iter()
        .map(|id| serde_json::json!({ "id": id, "says": hh_sim::live::ideology_says(id) }))
        .collect();
    to_json(&serde_json::json!({ "params": [
        { "id": "player", "label": "Player", "options": players },
        { "id": "ideology", "label": "Ideology", "options": ideologies },
    ] }))
}

/// The sim's milestones, embedded from `configs/sim/milestones.json`.
fn milestones() -> Result<hh_sim::milestones::Milestones, JsValue> {
    hh_sim::milestones::Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).map_err(err)
}

/// The autopilot's defaults and every step it knows (milestones, then
/// main-quest steps): `{"agent", "boost", "stall", "steps": [{id, name}]}` (`stall`: the ticks
/// without a new step before it moves to its next driver); and for the debug
/// "Set current quest", the main chain in order (`chain`: `[{id, name}]`, its display
/// name numbered) and the skilled player's spec (`skilled`).
#[wasm_bindgen]
pub fn autopilot_info() -> Result<String, JsValue> {
    let ms = milestones()?;
    let chain: Vec<_> =
        hh_core::content::content().chain().map(|e| serde_json::json!({ "id": e.id, "name": e.title })).collect();
    Ok(to_json(&serde_json::json!({
        "agent": hh_sim::autopilot::DEFAULT_AGENT,
        "boost": hh_sim::autopilot::DEFAULT_BOOST,
        "stall": hh_sim::autopilot::STALL,
        "steps": hh_sim::autopilot::steps(&ms),
        "chain": chain,
        "skilled": hh_sim::live::spec("skilled", "none").map_err(err)?,
    })))
}

/// Replays a record (`hh_core::Record` JSON). Returns
/// `{"state": <state>, "fingerprint": "...", "warnings": [...]}` or throws.
#[wasm_bindgen]
pub fn replay(record_json: &str) -> Result<String, JsValue> {
    let rec = Record::from_json(record_json).map_err(err)?;
    let (g, warnings) = rec.replay().map_err(err)?;
    Ok(to_json(&serde_json::json!({
        "fingerprint": g.fingerprint(),
        "warnings": warnings,
        "state": g,
    })))
}

// ---- the space battle (209: hh-core's `battle`; the arrival's waves and Cheats' mock in the page) ----

fn battle_rules(config_json: &str) -> Result<hh_core::battle::Rules, JsValue> {
    hh_core::battle::Rules::from_json(config_json).map_err(err)
}

/// A battle the page steps a tick at a time, reading a `Frame` after each.
#[wasm_bindgen]
pub struct BattleSession {
    rules: hh_core::battle::Rules,
    battle: hh_core::battle::Battle,
}

#[wasm_bindgen]
impl BattleSession {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str, start_json: &str) -> Result<BattleSession, JsValue> {
        let rules = battle_rules(config_json)?;
        let start = parse(start_json, "battle start")?;
        let battle = hh_core::battle::new_battle(&rules, &start).map_err(err)?;
        Ok(BattleSession { rules, battle })
    }

    /// Plays one tick; returns its frame.
    pub fn step(&mut self) -> String {
        hh_core::battle::step(&self.rules, &mut self.battle);
        self.frame()
    }

    /// Plays on until the battle ends or reaches tick `limit` (338's Skip: a whole fight in one
    /// call, with no frame serialized on the way); returns the last frame.
    pub fn skip_to(&mut self, limit: u32) -> String {
        while self.battle.outcome.is_none() && self.battle.tick < u64::from(limit) {
            hh_core::battle::step(&self.rules, &mut self.battle);
        }
        self.frame()
    }

    /// The current tick's frame (positions, hits, deaths, the wave's progress).
    pub fn frame(&self) -> String {
        to_json(&self.battle.frame(&self.rules))
    }

    /// The result so far (`outcome` is `unfinished` until it ends).
    pub fn result(&self) -> String {
        to_json(&self.battle.result())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // As hh-core's tests: the Windows allocator, not the code, sets a native test game's pace.
    #[global_allocator]
    static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

    const BASELINE: &str = include_str!("../../../configs/baseline.json");

    /// The state cache's premise: a state's JSON parses back to an equal state, early and late
    /// (a played-out game's: hh-core's `the_golden_games_save_reloads`).
    #[test]
    fn cached_state_matches_a_fresh_parse() {
        let c = Config::from_json(BASELINE).unwrap();
        let r = Rules::new(&c).unwrap();
        let mut states = Vec::new();
        let mut g = r.start(1, None);
        for _ in 0..12 {
            r.advance(&mut g, 50);
            states.push(g.clone());
        }
        let mut late = r.start(1, Some(hh_core::scenario("everything").unwrap()));
        r.advance(&mut late, 60);
        states.push(late);
        for g in states {
            assert_eq!(GameState::from_json(&g.to_json()).unwrap(), g, "tick {}", g.tick);
        }
    }

    /// A broken `load` line (`Today.broke`, never saved) outlives what the page asks of other states meanwhile:
    /// a library's programs tried for an import, a save from an older build read (656).
    #[test]
    fn a_broken_line_outlives_probes_and_other_saves() {
        let other = new_game(BASELINE, "2", "").unwrap();
        let kept = r#"{"type": "cheat", "cheat": {"kind": "kept_research", "research": "metaprogramming"}}"#;
        let s = apply(&new_game(BASELINE, "1", "everything").unwrap(), kept).unwrap();
        let lines: serde_json::Value =
            serde_json::from_str(&parse_program_text(&s, "load \"Nope\" into C", 0).unwrap()).unwrap();
        let set = serde_json::json!({ "type": "set_program", "program": 0, "entries": lines["entries"] });
        let s = apply(&s, &set.to_string()).unwrap();
        let day: serde_json::Value = serde_json::from_str(&advance_run(&s, 1, "").unwrap()).unwrap();
        let s = day["state"].as_str().unwrap();
        let broke = || {
            let v: serde_json::Value = serde_json::from_str(&view(s).unwrap()).unwrap();
            v["programs"][0]["broke"].clone()
        };
        assert_eq!(broke()["line"], 0);
        assert!(takes(s, r#"{"type": "import_library", "library": []}"#).unwrap());
        assert!(!takes(s, r#"{"type": "restart_program", "program": 99}"#).unwrap());
        rebase_config(&other, BASELINE).unwrap();
        assert_eq!(broke()["line"], 0);
    }

    /// A wake through the caches reads as one through fresh parses.
    #[test]
    fn cached_calls_match_uncached_ones() {
        let s = new_game(BASELINE, "1", "everything").unwrap();
        let a = advance_run(&s, 20, "").unwrap();
        let a: serde_json::Value = serde_json::from_str(&a).unwrap();
        let next = a["state"].as_str().unwrap().to_string();
        let ran = a["ran"].as_u64().unwrap();
        let cached = view(&next).unwrap();
        LAST.with_borrow_mut(|l| *l = None);
        RULES.with_borrow_mut(|r| *r = None);
        assert_eq!(view(&next).unwrap(), cached);
        let fresh = {
            let g = GameState::from_json(&s).unwrap();
            let r = Rules::for_state(&g).unwrap();
            let mut g2 = g.clone();
            r.advance(&mut g2, ran);
            g2.to_json()
        };
        assert_eq!(next, fresh);
    }
}
