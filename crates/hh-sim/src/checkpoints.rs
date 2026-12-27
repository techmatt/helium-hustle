//! `hh-sim checkpoints`: debug checkpoints (Matt, 2026-12-01; 193; docs/checkpoints.md).
//! A checkpoint is a saved game the web Menu loads instead of playing
//! there: `make` plays one career of the skilled player, the generalist (Matt 2026-12-03),
//! with its growth in Act 2 off ([`checkpoint_player`]), on one seed and writes a save at the
//! moment each Act 1 quest becomes current and Act 2's first (2.1, the career's last
//! moment: 234), and one for each named checkpoint in
//! `configs/sim/checkpoints.json` (a moment in the same career, with debug overrides: cheat
//! actions applied to the save, so they hold only in games started from it; the career plays
//! on into Act 2 for one at a later timeline, 372). Each file
//! carries the rules revision, config hash and player it was made with, the seed and the
//! career's actions to that moment, so a play log begun from it replays from the seed.
//! [`stale`] says when those no longer match today's; the full lane rebuilds them then
//! (`tests/checkpoints.rs`), under the lock [`current`] takes, which a test reading them takes too.
//!
//! `vs` plays the skilled player on from a checkpoint (the same state, so the same seed
//! and overrides) and sets it beside a play log begun from that checkpoint: what each has
//! paid of a project's costs and the credits each earned, by day, both read from play
//! record snapshots ([`crate::playrecord`]), the log's with no replay. `--dump FILE`
//! writes the sim side's play (record lines, actions, notes) as JSON lines.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use hh_core::modules::{events, ideology, projects};
use hh_core::{content, Action, Cheat, GameState, Record, Session, Stamped, RULES_REVISION};
use serde::{Deserialize, Serialize};

use crate::agents::{self, Player};
use crate::career::{drive, past_act_1, Watch};
use crate::milestones::Milestones;
use crate::playrecord::{Line, Recorder};
use crate::{read, usage, Fail, BASELINE, MILESTONES};

pub const FORMAT: &str = "hh-checkpoint/1";
/// The seed and the named checkpoints.
pub const SPEC: &str = "configs/sim/checkpoints.json";
/// The seeds past the spec's own a rebuild tries when that one no longer fits (512; about one in
/// four fits).
const SEARCH: u64 = 30;
/// The checkpoint the slow tests play the expert on from (`live::expert_past_act_1`).
const EXPERT_FROM: &str = "qdeep_space_telescope";
/// Where the web client reads them (served as `checkpoints/`).
pub const DIR: &str = "web/public/checkpoints";

/// `configs/sim/checkpoints.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    /// The one career's seed.
    seed: u64,
    /// The career gives up after this many days (a seed whose arc never completes).
    max_ticks: u64,
    named: Vec<Named>,
}

/// A named checkpoint: a moment in the career, and the cheats laid over its save.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Named {
    id: String,
    name: String,
    when: When,
    overrides: Vec<Cheat>,
    /// A developer's checkpoint (372): the page lists it under New game from… only behind its
    /// developer switch (`?dev`), kept for the tools that read it.
    #[serde(default)]
    dev: bool,
}

/// The first moment in run `run` or a later one; with `project_unfunded`, the first at
/// which that project is open with nothing paid. With `finishes` (255, P1), the first
/// moment that project is open, not yet done, in the run that completes it, whichever run
/// that is (the career's earlier runs that open it and don't finish it don't count). With
/// `timeline` (372), the first moment of that timeline, due only if the career has not yet
/// destroyed the mothership (no timeline won before it), and (501) the main quest then is
/// `quest` and no quest of `open` is done, where those are given: a seed where any of that
/// fails doesn't fit.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct When {
    #[serde(default)]
    run: u32,
    #[serde(default)]
    project_unfunded: Option<String>,
    #[serde(default)]
    finishes: Option<String>,
    #[serde(default)]
    timeline: Option<u32>,
    #[serde(default)]
    quest: Option<String>,
    #[serde(default)]
    open: Vec<String>,
}

impl When {
    /// Why the career at this timeline's start is not what a `timeline` checkpoint asks for.
    fn misfit(&self, g: &GameState) -> Option<String> {
        if g.saga.history.iter().any(|h| h.outcome == "won") {
            return Some("the mothership is destroyed already".into());
        }
        let now = events::active_quest(g).map(|q| q.id.as_str());
        if self.quest.is_some() && self.quest.as_deref() != now {
            return Some(format!("the main quest is {}", now.unwrap_or("none")));
        }
        let done: Vec<&str> =
            self.open.iter().filter(|q| g.career.completed_quests.contains(*q)).map(String::as_str).collect();
        (!done.is_empty()).then(|| format!("done already: {}", done.join(", ")))
    }
}

/// A checkpoint file. `state` is the engine's state JSON, as a string.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub format: String,
    pub id: String,
    pub name: String,
    /// The main quest current at it (a quest checkpoint's own; a named one's too).
    pub quest: Option<String>,
    /// Whether Set current quest loads it for `quest` (a named one is its own entry).
    pub named: bool,
    /// A named one listed only behind the page's developer switch ([`Named::dev`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dev: bool,
    pub rules_revision: u32,
    pub config_hash: String,
    #[serde(with = "seed_string")]
    pub seed: u64,
    pub tick: u64,
    pub run: u32,
    pub day: u64,
    /// The player that played the career to here.
    pub player: String,
    /// The player's code it was made with ([`player_code`]).
    pub player_code: String,
    /// The content it was made with, less its prose ([`content_code`]).
    pub content_code: String,
    pub overrides: Vec<Cheat>,
    pub actions: Vec<Stamped>,
    pub state: String,
}

mod seed_string {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(v)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        String::deserialize(d)?.parse().map_err(D::Error::custom)
    }
}

/// The career's watch: takes each checkpoint the moment it is due.
struct Maker<'a> {
    spec: &'a Spec,
    player: &'a str,
    taken: BTreeSet<String>,
    out: Vec<Checkpoint>,
    /// A `finishes` checkpoint's candidate (its run's first moment with the project open),
    /// kept once the project completes in that run.
    pending: BTreeMap<String, (u32, Checkpoint)>,
    /// The career's first rank 5, as (axis, run, day).
    rank5: Option<(String, u32, u64)>,
    /// A quest checkpoint taken for Act 2's first quest (the only Act 2 one).
    act2_quest: bool,
    /// Why each `timeline` checkpoint passed over didn't fit, by id.
    misfits: BTreeMap<String, String>,
    failed: Option<String>,
}

impl Maker<'_> {
    fn see(&mut self, s: &Session) {
        let g = &s.state;
        let quest = events::active_quest(g);
        if self.rank5.is_none() {
            if let Some(a) =
                content::AXES.iter().find(|a| ideology::rank(&s.rules, g, a) >= crate::career::LANDMARK_RANK)
            {
                self.rank5 = Some((a.to_string(), g.career.run_number, g.run.day));
            }
        }
        // Act 1's quests, and Act 2's first (2.1, 234); the career plays on past it only for
        // a named checkpoint later in Act 2 (372), whose quests take none.
        let act = quest.and_then(|q| content().act_of(&q.id));
        let first_of_act2 = act == Some(2) && !self.act2_quest;
        if let Some(q) = quest.filter(|_| act == Some(1) || first_of_act2) {
            self.act2_quest |= first_of_act2;
            if self.taken.insert(q.id.clone()) {
                if let Some(c) = self.take(s, &q.id, &q.title, false, false, &[]) {
                    self.out.push(c);
                }
            }
        }
        let run = g.career.run_number;
        for n in &self.spec.named {
            if self.taken.contains(&n.id) || run < n.when.run {
                continue;
            }
            if let Some(want) = n.when.timeline {
                let now = g.saga.timeline.as_ref().map(|t| t.number);
                // Its timeline's first moment alone: a misfit then is never due.
                if now == Some(want) && !self.misfits.contains_key(&n.id) {
                    if let Some(why) = n.when.misfit(g) {
                        self.misfits.insert(n.id.clone(), why);
                        continue;
                    }
                    self.taken.insert(n.id.clone());
                    if let Some(c) = self.take(s, &n.id, &n.name, true, n.dev, &n.overrides) {
                        self.out.push(c);
                    }
                }
                continue;
            }
            if let Some(id) = &n.when.finishes {
                let Some(p) = content().project(id) else { continue };
                if projects::completions(g, p) > 0 {
                    // Done: the candidate of this run is the checkpoint (none if it opened
                    // and finished between two looks). The Telescope ends Act 1's run the
                    // tick it completes (288): then it was the run just closed.
                    let act1_end = g.career.last_run.as_ref().is_some_and(|l| l.act1_end);
                    let finished_in = |r: u32| r == run || (act1_end && r + 1 == run);
                    if let Some((_, c)) = self.pending.remove(&n.id).filter(|(r, _)| finished_in(*r)) {
                        self.out.push(c);
                        self.taken.insert(n.id.clone());
                    }
                } else if projects::unlocked(&s.rules, g, p) && self.pending.get(&n.id).is_none_or(|(r, _)| *r < run) {
                    if let Some(c) = self.take(s, &n.id, &n.name, true, n.dev, &n.overrides) {
                        self.pending.insert(n.id.clone(), (run, c));
                    }
                }
                continue;
            }
            let open = n.when.project_unfunded.as_ref().is_none_or(|id| {
                content().project(id).is_some_and(|p| {
                    projects::unlocked(&s.rules, g, p)
                        && projects::progress(g, p).is_none_or(|m| m.values().all(|v| *v == hh_core::Fx::ZERO))
                })
            });
            if open && self.taken.insert(n.id.clone()) {
                if let Some(c) = self.take(s, &n.id, &n.name, true, n.dev, &n.overrides) {
                    self.out.push(c);
                }
            }
        }
    }

    /// The checkpoint now (None, with `failed` set, if an override doesn't apply).
    fn take(
        &mut self,
        s: &Session,
        id: &str,
        name: &str,
        named: bool,
        dev: bool,
        overrides: &[Cheat],
    ) -> Option<Checkpoint> {
        let mut actions = s.record().actions;
        let mut state = s.state.clone();
        if !overrides.is_empty() {
            let laid = Session::resume(state).and_then(|mut t| {
                for c in overrides {
                    t.apply(&Action::Cheat { cheat: c.clone() })?;
                }
                Ok(t)
            });
            match laid {
                Ok(t) => {
                    actions.extend(t.actions().iter().cloned());
                    state = t.state;
                }
                Err(e) => {
                    self.failed = Some(format!("{id}: {e}"));
                    return None;
                }
            }
        }
        Some(Checkpoint {
            format: FORMAT.into(),
            id: id.into(),
            name: name.into(),
            quest: events::active_quest(&state).map(|q| q.id.clone()),
            named,
            dev,
            rules_revision: RULES_REVISION,
            config_hash: state.config.hash(),
            seed: state.seed,
            tick: state.tick,
            run: state.career.run_number,
            day: state.run.day,
            player: self.player.into(),
            player_code: player_code(),
            content_code: content_code(),
            overrides: overrides.to_vec(),
            actions,
            state: state.to_json(),
        })
    }
}

impl Watch for Maker<'_> {
    fn acted(&mut self, p: &mut Player, _agent: &dyn agents::Agent) {
        self.see(p.session());
    }
    fn looked(&mut self, s: &Session, _applied: u32) {
        self.see(s);
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        s.advance(1);
        self.see(s);
        Ok(())
    }
    /// The arc is complete once the main quest current is past Act 1; the career plays on
    /// until each `timeline` checkpoint is taken or can no longer come due (its timeline
    /// passed, or the mothership fallen).
    fn done(&self, s: &Session) -> bool {
        let g = &s.state;
        let now = g.saga.timeline.as_ref().map_or(0, |t| t.number);
        let won = g.saga.history.iter().any(|h| h.outcome == "won");
        let settled = |n: &Named| {
            let over = self.taken.contains(&n.id) || self.misfits.contains_key(&n.id);
            n.when.timeline.is_none_or(|want| over || won || now > want)
        };
        self.failed.is_some() || (past_act_1(g) && self.spec.named.iter().all(settled))
    }
}

/// A career played for its checkpoints.
struct Played {
    checkpoints: Vec<Checkpoint>,
    /// The first rank 5, as (axis, run, day).
    rank5: Option<(String, u32, u64)>,
    /// The arc completed: the main quest moved past Act 1.
    complete: bool,
    /// The career day it stopped.
    end: u64,
    /// The career's end in a line: why a `timeline` checkpoint didn't fit, each timeline's
    /// outcome with the waves it beat, and the side quests done.
    story: String,
}

/// The player whose career the checkpoints are: skilled's, with `grow=0`, so its Act 2 is played as
/// Act 1 is (484). Skilled itself destroys the mothership in timeline 2, and "Mid-Act 2 (Timeline 4)" is
/// a career that hasn't yet (Matt, 372). Act 1, and so its checkpoints, plays the same either way.
fn checkpoint_player() -> String {
    format!("{},grow=0", crate::vs::skilled_player())
}

/// One career of [`checkpoint_player`] on `seed`.
fn career(spec: &Spec, seed: u64, root: &Path) -> Result<Played, String> {
    let config = baseline(root)?;
    let player = checkpoint_player();
    let agent_spec = agents::named(&player).1;
    let mut s = Session::new(&config, seed, None)?;
    let mut agent = agents::build(agent_spec, seed)?;
    let mut w = Maker {
        spec,
        player: agent_spec,
        taken: BTreeSet::new(),
        out: Vec::new(),
        pending: BTreeMap::new(),
        rank5: None,
        act2_quest: false,
        misfits: BTreeMap::new(),
        failed: None,
    };
    w.see(&s);
    drive(&mut s, agent.as_mut(), spec.max_ticks, &mut w)?;
    if let Some(e) = w.failed {
        return Err(e);
    }
    let g = &s.state;
    let waves = |h: &hh_core::state::TimelineEnd| h.battles.iter().filter(|f| f.won()).count();
    let past: Vec<String> = g.saga.history.iter().map(|h| format!("{} {}", h.outcome, waves(h))).collect();
    let side = content().events.iter().filter(|e| e.is_side() && g.career.completed_quests.contains(&e.id));
    let side: Vec<&str> = side.map(|e| e.beat.as_deref().unwrap_or(&e.id)).collect();
    let story = format!("timelines (waves won) {past:?}, side quests {side:?}, misfits {:?}", w.misfits);
    let complete = past_act_1(g);
    Ok(Played { checkpoints: w.out, rank5: w.rank5, complete, end: g.tick, story })
}

/// Why a career's checkpoints won't do, if so: its arc never completed, a named one never came
/// due, or (512) the expert played on from its 1.7 does no Act 2 quest, which the slow tests ask.
fn misfit(spec: &Spec, p: &Played, root: &Path) -> Result<Option<String>, String> {
    if !p.complete {
        return Ok(Some(format!("the arc not complete by day {}", p.end)));
    }
    let due = |n: &&Named| !p.checkpoints.iter().any(|c| c.id == n.id);
    let missing: Vec<&str> = spec.named.iter().filter(due).map(|n| n.id.as_str()).collect();
    if !missing.is_empty() {
        return Ok(Some(format!("named checkpoints never due {missing:?}")));
    }
    let Some(c) = p.checkpoints.iter().find(|c| c.id == EXPERT_FROM) else {
        return Ok(Some(format!("no {EXPERT_FROM} checkpoint")));
    };
    let r = hh_core::Rules::new(&baseline(root)?)?;
    // A fault in the play (an action refused, the copies parted) is an error, never a misfit: the
    // search would move on to a seed that hides it.
    let done = crate::live::expert_past_act_1(&r, &GameState::from_json(&c.state)?)?;
    Ok(done.is_empty().then(|| format!("the expert, from {EXPERT_FROM}, does no Act 2 quest")))
}

/// (512) The first of the `n` seeds from `first` on that `fits`, with what it gives (none: no such
/// seed). Read `threads` at a time; the first in seed order, whatever the thread count.
fn first_fit<T: Send>(first: u64, n: u64, threads: usize, fits: impl Fn(u64) -> Option<T> + Sync) -> Option<(u64, T)> {
    let step = threads.max(1) as u64;
    (0..n).step_by(step as usize).find_map(|k| {
        let batch = crate::pool::par_map(step.min(n - k) as usize, threads, |i| fits(first + k + i as u64));
        batch.into_iter().enumerate().find_map(|(i, t)| Some((first + k + i as u64, t?)))
    })
}

/// The spec's text with its seed `from` set to `to`, the rest as written.
fn with_seed(text: &str, from: u64, to: u64) -> Option<String> {
    let old = format!("\"seed\": {from},");
    (text.matches(&old).count() == 1).then(|| text.replace(&old, &format!("\"seed\": {to},")))
}

/// `rel` under `root`, as a string.
fn at(root: &Path, rel: &str) -> String {
    root.join(rel).to_string_lossy().into_owned()
}

/// The baseline config under `root`: what checkpoints are made, checked and replayed on.
fn baseline(root: &Path) -> Result<hh_core::Config, String> {
    hh_core::Config::from_json(&crate::files::read(&at(root, BASELINE))?)
}

/// The sources that decide the skilled player's (the generalist's) play, compiled in (273):
/// the generalist and its tables, the agents' shared seat and helpers it calls (`buy`,
/// `roles`, the planner model's fuel constant), and the look loop (`career::drive`). A
/// change to any of them, a comment too, makes the checkpoints stale.
const PLAYER_SOURCES: &[&str] = &[
    include_str!("agents/generalist.rs"),
    include_str!("agents/generalist/boredom.rs"),
    include_str!("agents/generalist/cases.rs"),
    include_str!("agents/generalist/counters.rs"),
    include_str!("agents/generalist/earth.rs"),
    include_str!("agents/generalist/fund.rs"),
    include_str!("agents/generalist/growth.rs"),
    include_str!("agents/generalist/knobs.rs"),
    include_str!("agents/generalist/pick.rs"),
    include_str!("agents/generalist/programs.rs"),
    include_str!("agents/generalist/research.rs"),
    include_str!("agents/generalist/ships.rs"),
    include_str!("agents/generalist/view.rs"),
    include_str!("agents/mod.rs"),
    include_str!("agents/buy.rs"),
    // `buys_research` and `NEVER_BUY`, re-exported by `agents/mod.rs`.
    include_str!("agents/builder.rs"),
    include_str!("agents/roles.rs"),
    include_str!("agents/planner/model.rs"),
    include_str!("career.rs"),
];

/// The player's code version: a hash over [`PLAYER_SOURCES`] (carriage returns skipped, so
/// a CRLF checkout hashes as LF), as 16 hex digits.
pub fn player_code() -> String {
    let mut bytes = Vec::new();
    for s in PLAYER_SOURCES {
        bytes.extend(s.bytes().filter(|&b| b != b'\r'));
        bytes.push(0);
    }
    hh_core::hash::hex(hh_core::hash::fnv1a64(&bytes))
}

/// The keys whose strings are only shown to the player: an edit to one leaves the
/// checkpoints current. A prose key missing here costs a needless rebuild, never a stale file.
const PROSE_KEYS: &[&str] =
    &["body", "description", "goal", "payoff", "reward", "reward_description", "story", "summary", "text"];

/// The content's version as the checkpoints see it (457): a hash over the embedded content and
/// battle config less the strings under [`PROSE_KEYS`], as 16 hex digits. A content edit under
/// the same `RULES_REVISION` (one made while an item is still being written) moves it.
pub fn content_code() -> String {
    let files = hh_core::content::file_names().into_iter().filter_map(|n| Some((n, hh_core::content::embedded(n)?)));
    code_of(files.chain([("battle.json", hh_core::battle::SHIPPED_JSON)]))
}

fn code_of<'a>(files: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                m.retain(|k, v| !(v.is_string() && PROSE_KEYS.contains(&k.as_str())));
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut bytes = Vec::new();
    for (name, text) in files {
        let mut v: serde_json::Value = serde_json::from_str(text).expect("embedded content is JSON");
        strip(&mut v);
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(v.to_string().as_bytes());
        bytes.push(0);
    }
    hh_core::hash::hex(hh_core::hash::fnv1a64(&bytes))
}

/// (495) The engine's code version: a hash over `hh-core`'s sources but its tests, whole-line
/// comments left out, taken as this binary was built (`build.rs`). A rule edited again under a
/// revision already bumped moves it (493's date fixes left a checkpoint a day off, unseen). Only
/// the index holds it: where play didn't move, a rebuild leaves the game files as they were.
pub fn rules_code() -> &'static str {
    env!("HH_RULES_CODE")
}

/// (512) What a checkpoint's game has done, for a reader of the index alone: its finished quests
/// (their titles, `1.2 — Smelting`), main and side, an override's granted ones too, its achievements, and the
/// waves beaten in each timeline (`{"timeline": 2, "waves": [1, 2]}`; one that beat none too).
fn holds(g: &GameState) -> serde_json::Value {
    let quests = |side: bool| -> Vec<String> {
        let done = content().events.iter().filter(|e| (e.is_side() || e.is_chain()) && e.is_side() == side);
        done.filter(|e| g.career.completed_quests.contains(&e.id)).map(|e| e.title.clone()).collect()
    };
    let earned = content().achievements.iter().filter(|a| g.career.achievements.contains(&a.id));
    let earned: Vec<&str> = earned.map(|a| a.name.as_str()).collect();
    let beaten = |fights: &[hh_core::state::WaveFight]| -> Vec<u32> {
        fights.iter().filter(|f| f.won()).map(|f| f.wave).collect()
    };
    let past = g.saga.history.iter().map(|h| (h.number, beaten(&h.battles)));
    let now = g.saga.timeline.iter().map(|t| (t.number, beaten(&t.battle.fights)));
    let waves: Vec<serde_json::Value> =
        past.chain(now).map(|(n, w)| serde_json::json!({ "timeline": n, "waves": w })).collect();
    serde_json::json!({
        "quests": quests(false),
        "side_quests": quests(true),
        "achievements": earned,
        "waves_beaten": waves,
    })
}

/// Why the checkpoints under `root` are stale, if they are: an index entry made on another
/// rules revision, config, player spec, player code ([`player_code`]), content
/// ([`content_code`]) or engine code ([`rules_code`]) than today's (none: current).
pub fn stale(root: &Path) -> Result<Option<String>, String> {
    let index: Vec<serde_json::Value> =
        serde_json::from_str(&crate::files::read(&at(root, &format!("{DIR}/index.json")))?)
            .map_err(|e| e.to_string())?;
    let hash = baseline(root)?.hash();
    let player = checkpoint_player();
    let player = agents::named(&player).1;
    let code = player_code();
    let made_of = content_code();
    // The spec's seed and named rows (372): one added, or its `dev` or (476) overrides changed,
    // since they were made.
    let spec: Spec = serde_json::from_str(&crate::files::read(&at(root, SPEC))?).map_err(|e| format!("{SPEC}: {e}"))?;
    let seed = spec.seed.to_string();
    if let Some(c) = index.iter().find(|c| c["seed"].as_str() != Some(seed.as_str())) {
        return Ok(Some(format!("{}: made on seed {}; {SPEC} names {seed}", c["id"], c["seed"])));
    }
    for n in &spec.named {
        let entry = index.iter().find(|c| c["id"].as_str() == Some(n.id.as_str()));
        let laid = serde_json::to_value(&n.overrides).expect("overrides serialize");
        if entry.is_none_or(|c| c["dev"].as_bool().unwrap_or(false) != n.dev || c["overrides"] != laid) {
            return Ok(Some(format!("{}: in {SPEC} but not in the index as written", n.id)));
        }
    }
    // 512: an index made before it said what each game holds.
    if let Some(c) = index.iter().find(|c| !c["holds"].is_object()) {
        return Ok(Some(format!("{}: the index doesn't say what it holds", c["id"])));
    }
    for c in &index {
        let (rev, h, p) = (c["rules_revision"].as_u64(), c["config_hash"].as_str(), c["player"].as_str());
        let k = c["player_code"].as_str();
        if rev != Some(u64::from(RULES_REVISION)) || h != Some(hash.as_str()) || p != Some(player) || k != Some(&code) {
            return Ok(Some(format!(
                "{}: made on revision {rev:?}, config {h:?}, player {p:?}, player code {k:?}; today {RULES_REVISION}, {hash}, {player}, {code}",
                c["id"]
            )));
        }
        let k = c["content_code"].as_str();
        if k != Some(&made_of) {
            return Ok(Some(format!("{}: made on content {k:?}; today {made_of}", c["id"])));
        }
        let k = c["rules_code"].as_str();
        if k != Some(rules_code()) {
            return Ok(Some(format!("{}: made on engine code {k:?}; today {}", c["id"], rules_code())));
        }
    }
    Ok(None)
}

/// Makes the checkpoints under `root` current: rebuilds them if [`stale`], under a file lock
/// (`out/hh-sim-tests/checkpoints.lock`) so a test reading them waits for one rebuilding them
/// instead of loading the old files (the full lane runs every test binary side by side). The
/// reason it rebuilt, if it did.
pub fn current(root: &Path) -> Result<Option<String>, String> {
    let dir = root.join("out").join("hh-sim-tests");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let lock = std::fs::File::create(dir.join("checkpoints.lock")).map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    let why = stale(root)?;
    if let Some(why) = &why {
        eprintln!("checkpoints stale ({why}): rebuilding into {DIR}");
        rebuild(root).map_err(|e| format!("{e:?}"))?;
    }
    Ok(why)
}

/// Rebuilds the checkpoints under `root` (`make` there, so on another seed if the spec's no longer
/// fits, 512); its report.
pub fn rebuild(root: &Path) -> Result<String, Fail> {
    make(&["--root".to_string(), root.to_string_lossy().into_owned()])
}

fn make(args: &[String]) -> Result<String, Fail> {
    let (mut seed, mut find, mut dir, mut root) = (None::<u64>, None::<(u64, u64)>, None::<String>, PathBuf::from("."));
    let (mut all, mut threads) = (false, crate::THREADS);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        match a.as_str() {
            "--seed" => seed = Some(val()?.parse().map_err(|_| Fail::Usage("bad --seed".into()))?),
            "--find" => {
                let v = val()?;
                let r = v.split_once("..").and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
                find = Some(r.ok_or_else(|| Fail::Usage("--find FIRST..LAST".into()))?);
            }
            "--all" => all = true,
            "--threads" => threads = val()?.parse().map_err(|_| Fail::Usage("bad --threads".into()))?,
            "--dir" => dir = Some(val()?),
            "--root" => root = PathBuf::from(val()?),
            f => return usage(format!("checkpoints make: unknown argument {f:?}")),
        }
    }
    if all && find.is_none() {
        return usage("checkpoints make: --all goes with --find");
    }
    // A scratch run (`--seed`, `--dir`) leaves the spec alone.
    let search = seed.is_none() && dir.is_none();
    let dir = dir.unwrap_or_else(|| at(&root, DIR));
    let spec: Spec = serde_json::from_str(&read(&at(&root, SPEC))?).map_err(|e| Fail::Usage(format!("{SPEC}: {e}")))?;
    let mut t = String::new();
    if let Some((first, last)) = find {
        // A seed search writes nothing: the seed found goes in the spec file by hand.
        let one = |seed: u64| -> Result<(bool, String), String> {
            let p = career(&spec, seed, &root)?;
            let why = misfit(&spec, &p, &root)?;
            let Played { checkpoints: cps, rank5, complete, end, story } = &p;
            let line = format!(
                "seed {seed}: first rank 5 {rank5:?}, arc complete {complete} (day {end}), {} checkpoints, {story}: {}",
                cps.len(),
                why.as_ref().map_or("fits".to_string(), |w| format!("doesn't fit: {w}"))
            );
            eprintln!("{line}");
            Ok((why.is_none(), line))
        };
        if all {
            // Every seed of the range, side by side (511): the lines go to stdout too, in seed order.
            let n = (last + 1).saturating_sub(first) as usize;
            let played = crate::pool::par_map(n, threads, |i| one(first + i as u64));
            let mut fits = 0;
            for r in played {
                let (ok, line) = r.map_err(Fail::Check)?;
                fits += usize::from(ok);
                let _ = writeln!(t, "{line}");
            }
            let _ = writeln!(t, "{fits} of {n} seeds fit");
            return Ok(t);
        }
        for seed in first..=last {
            if one(seed).map_err(Fail::Check)?.0 {
                let _ = writeln!(t, "seed {seed} fits: set it in {SPEC}, then `hh-sim checkpoints make`");
                return Ok(t);
            }
        }
        return Err(Fail::Check(format!("no seed in {first}..{last} fits")));
    }
    // 512: on the spec's own seed, one that no longer fits gives way to the next that does.
    let mut seed = seed.unwrap_or(spec.seed);
    let mut played = career(&spec, seed, &root).map_err(Fail::Check)?;
    let mut why = misfit(&spec, &played, &root).map_err(Fail::Check)?;
    if let Some(old) = why.clone().filter(|_| search) {
        // The first that fits, or that fails to play at all.
        let fits = |s: u64| {
            let p = career(&spec, s, &root).and_then(|p| Ok(misfit(&spec, &p, &root)?.is_none().then_some(p)));
            p.map_err(|e| format!("seed {s}: {e}")).transpose()
        };
        if let Some((s, p)) = first_fit(seed + 1, SEARCH, threads, fits) {
            let p = p.map_err(Fail::Check)?;
            let text = read(&at(&root, SPEC))?;
            let text = with_seed(&text, seed, s).ok_or_else(|| Fail::Usage(format!("{SPEC}: no one seed line")))?;
            std::fs::write(at(&root, SPEC), text).map_err(|e| Fail::Usage(format!("{SPEC}: {e}")))?;
            let line =
                format!("checkpoints: seed {seed} no longer fits ({old}): {SPEC} set to seed {s}, the next that does");
            // Past a test's captured output, so the full lane's log has it.
            let _ = writeln!(std::io::stderr(), "{line}");
            let _ = writeln!(t, "{line}");
            (seed, played, why) = (s, p, None);
        }
    }
    let Played { checkpoints: cps, rank5, complete, end, story } = played;
    let _ = writeln!(
        t,
        "seed {seed}, rules revision {RULES_REVISION}: first rank 5 {}, arc {} (career day {end})",
        rank5.as_ref().map_or("never".to_string(), |(a, r, d)| format!("{a} in run {r} on day {d}")),
        if complete { "complete" } else { "NOT complete" },
    );
    std::fs::create_dir_all(&dir).map_err(|e| Fail::Usage(format!("{dir}: {e}")))?;
    let mut index = Vec::new();
    for c in &cps {
        // The file must replay: the seed and its actions give its state.
        let rec = Record {
            actions: c.actions.clone(),
            ticks: c.tick,
            ..Session::new(&baseline(&root).map_err(Fail::Usage)?, seed, None).map_err(Fail::Usage)?.record()
        };
        let (g, _) = rec.replay().map_err(|e| Fail::Check(format!("{}: replay failed: {e}", c.id)))?;
        if g.to_json() != c.state {
            return Err(Fail::Check(format!("{}: its actions do not replay to its state", c.id)));
        }
        let path = format!("{dir}/{}.json", c.id);
        let body = serde_json::to_string(c).expect("a checkpoint serializes") + "\n";
        std::fs::write(&path, &body).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
        let _ = writeln!(
            t,
            "{path}: {} (run {} day {}, {} actions, {} KB)",
            c.name,
            c.run,
            c.day,
            c.actions.len(),
            body.len() / 1024
        );
        // The index: each file's facts, less its game.
        let mut entry = serde_json::to_value(c).expect("a checkpoint serializes");
        if let Some(m) = entry.as_object_mut() {
            m.remove("actions");
            m.remove("state");
            m.insert("rules_code".into(), rules_code().into());
            m.insert("holds".into(), holds(&g));
        }
        index.push(entry);
    }
    let path = format!("{dir}/index.json");
    let body = serde_json::to_string_pretty(&index).expect("an index serializes") + "\n";
    std::fs::write(&path, body).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    // A file an earlier career wrote and this one did not (a renamed quest, a removed
    // named row): the page ignores it (the index is rewritten), so it is only named here.
    if let Ok(dir_files) = std::fs::read_dir(&dir) {
        for f in dir_files.flatten().filter_map(|f| f.file_name().into_string().ok()) {
            let id = f.strip_suffix(".json").unwrap_or("");
            if !id.is_empty() && id != "index" && !cps.iter().any(|c| c.id == id) {
                let _ = writeln!(t, "{dir}/{f}: left by an earlier career, not in the index: delete it");
            }
        }
    }
    if let Some(why) = why {
        let first = spec.seed + 1 + if search { SEARCH } else { 0 };
        let tried = if search { format!("; nor does any of the next {SEARCH} seeds") } else { String::new() };
        return Err(Fail::Check(format!(
            "{t}{story}\nthe career does not fit: {why}{tried}. Find a seed that fits: target/debug/hh-sim.exe checkpoints make --find {first}..{}",
            first + 29
        )));
    }
    Ok(t)
}

/// A point of a side's series: days since the checkpoint, what the project has been paid,
/// credits earned since the checkpoint.
#[derive(Debug, Clone, Default)]
struct Sample {
    days: u64,
    run: u32,
    day: u64,
    paid: BTreeMap<String, i64>,
    earned: i64,
    done: bool,
}

/// A side's series from its record lines (in order) from `from` on.
fn series(lines: &[Line], from: u64, project: &str, costs: &BTreeMap<String, i64>) -> Vec<Sample> {
    let (mut banked, mut base, mut done, mut out) = (0i64, None::<i64>, false, Vec::new());
    for l in lines {
        match l {
            Line::RunEnd { tick, earned, .. } if *tick >= from && base.is_some() => banked += earned,
            Line::Event { tick, event, .. }
                if *tick >= from && event.strip_prefix("project_done:") == Some(project) =>
            {
                done = true
            }
            Line::Snapshot { tick, run, day, earned, funding, .. } if *tick >= from => {
                let b = *base.get_or_insert(*earned);
                let paid = if done { costs.clone() } else { funding.get(project).cloned().unwrap_or_default() };
                out.push(Sample { days: tick - from, run: *run, day: *day, paid, earned: banked + earned - b, done });
            }
            _ => {}
        }
    }
    out
}

/// The sim player's watch: its play record's lines.
struct Sampler<'a> {
    ms: &'a Milestones,
    rec: Recorder,
    lines: Vec<Line>,
    /// `--dump`: the sim side's play as JSON lines, in order: its record lines, each
    /// action it applied (`kind: action`) and its note whenever that changed (`kind: note`).
    dump: Option<Vec<String>>,
    note: String,
}

impl Sampler<'_> {
    fn keep(&mut self, new: Vec<Line>) {
        if let Some(d) = &mut self.dump {
            d.extend(new.iter().map(|l| serde_json::to_string(l).expect("a record line serializes")));
        }
        self.lines.extend(new);
    }
}

impl Watch for Sampler<'_> {
    fn acted(&mut self, p: &mut Player, agent: &dyn agents::Agent) {
        if let Some(d) = &mut self.dump {
            let note = agent.note();
            if note != self.note {
                let g = p.state();
                d.push(serde_json::json!({ "kind": "note", "tick": g.tick, "run": g.career.run_number, "day": g.run.day, "note": note }).to_string());
                self.note = note;
            }
        }
    }
    fn looked(&mut self, s: &Session, applied: u32) {
        if let Some(d) = &mut self.dump {
            let acts = s.actions();
            for a in &acts[acts.len().saturating_sub(applied as usize)..] {
                d.push(serde_json::json!({ "kind": "action", "run": s.state.career.run_number, "day": s.state.run.day, "action": a }).to_string());
            }
        }
        if applied > 0 {
            let new = self.rec.observe(self.ms, &s.rules, &s.state, false);
            self.keep(new);
        }
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        self.rec.before(&s.state);
        s.advance(1);
        let new = self.rec.observe(self.ms, &s.rules, &s.state, true);
        self.keep(new);
        Ok(())
    }
    fn done(&self, _s: &Session) -> bool {
        false
    }
}

/// A play log's header facts and record lines.
struct HumanLog {
    career: String,
    rules_revision: u64,
    checkpoint: Option<serde_json::Value>,
    /// The header's `human_from_tick`.
    human_from: Option<u64>,
    lines: Vec<Line>,
    last_tick: u64,
}

fn human_log(path: &str) -> Result<HumanLog, Fail> {
    let text = read(path)?;
    let mut h = HumanLog {
        career: String::new(),
        rules_revision: 0,
        checkpoint: None,
        human_from: None,
        lines: Vec::new(),
        last_tick: 0,
    };
    let mut ids = BTreeSet::new();
    for (n, raw) in text.lines().enumerate().filter(|x| !x.1.trim().is_empty()) {
        let v: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| Fail::Usage(format!("{path}:{}: {e}", n + 1)))?;
        // A line sent twice (the page's retry) counts once.
        if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
            if !ids.insert(id.to_string()) {
                continue;
            }
        }
        if v.get("kind").and_then(|k| k.as_str()) == Some("header") {
            h.career = v.get("career").and_then(|x| x.as_str()).unwrap_or("").to_string();
            h.rules_revision = v.get("rules_revision").and_then(|x| x.as_u64()).unwrap_or(0);
            h.checkpoint = v.get("checkpoint").filter(|x| !x.is_null()).cloned();
            h.human_from = v.get("human_from_tick").and_then(|x| x.as_u64());
            continue;
        }
        h.last_tick = h.last_tick.max(v.get("tick").and_then(|x| x.as_u64()).unwrap_or(0));
        if let Ok(l) = serde_json::from_value::<Line>(v) {
            h.lines.push(l);
        }
    }
    if h.career.is_empty() {
        return Err(Fail::Usage(format!("{path}: no header line: not a play log")));
    }
    Ok(h)
}

pub fn load(dir: &str, id: &str) -> Result<Checkpoint, Fail> {
    let path = format!("{dir}/{id}.json");
    let c: Checkpoint = serde_json::from_str(&read(&path)?).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    if c.format != FORMAT {
        return Err(Fail::Usage(format!("{path}: format {:?}, not {FORMAT}", c.format)));
    }
    Ok(c)
}

fn vs(args: &[String]) -> Result<String, Fail> {
    let (mut id, mut log, mut days, mut every, mut project, mut dir, mut agent, mut dump) = (
        None::<String>,
        None::<String>,
        None::<u64>,
        10u64,
        None::<String>,
        DIR.to_string(),
        None::<String>,
        None::<String>,
    );
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        match a.as_str() {
            "--days" => days = Some(val()?.parse().map_err(|_| Fail::Usage("bad --days".into()))?),
            "--every" => {
                every = val()?.parse().ok().filter(|d| *d > 0).ok_or_else(|| Fail::Usage("bad --every".into()))?
            }
            "--project" => project = Some(val()?),
            "--dir" => dir = val()?,
            "--agent" => agent = Some(val()?),
            "--dump" => dump = Some(val()?),
            f if f.starts_with("--") => return usage(format!("checkpoints vs: unknown option {f:?}")),
            f if id.is_none() => id = Some(f.to_string()),
            f if log.is_none() => log = Some(f.to_string()),
            f => return usage(format!("checkpoints vs: one log at a time (also given {f:?})")),
        }
    }
    let Some(id) = id else { return usage("checkpoints vs: give a checkpoint id") };
    let cp = load(&dir, &id)?;
    let ms = crate::load_milestones(MILESTONES)?;
    let state = GameState::from_json(&cp.state).map_err(|e| {
        Fail::Check(format!("{id}: made on rules revision {}, and this build ({RULES_REVISION}) can't load it: {e}\nregenerate: hh-sim checkpoints make", cp.rules_revision))
    })?;
    let project = project
        .or_else(|| {
            cp.overrides.iter().find_map(|c| {
                if let Cheat::ProjectCosts { project, .. } = c {
                    Some(project.clone())
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| crate::agents::author::CAPSTONES[0].0.to_string());
    let Some(p) = content().project(&project) else {
        return usage(format!("checkpoints vs: unknown project {project:?}"));
    };
    // The project priced by the rules the side plays: the checkpoint's own config.
    let mut s = Session::resume(state).map_err(Fail::Check)?;
    let costs: BTreeMap<String, i64> =
        projects::costs(&s.rules, &s.state, p).iter().map(|(k, v)| (k.clone(), v.floor_int())).collect();
    let human = log.as_deref().map(human_log).transpose()?;
    let span = days.or(human.as_ref().map(|h| h.last_tick.saturating_sub(cp.tick))).unwrap_or(500).max(1);

    // The skilled player, the generalist (221), unless `--agent` names another.
    let player = agent.unwrap_or_else(crate::vs::skilled_player);
    let mut a = agents::build(agents::named(&player).1, cp.seed).map_err(Fail::Usage)?;
    let (rec, lines) = Recorder::new(&ms, &s.rules, &s.state, true);
    let mut w =
        Sampler { ms: &ms, rec, lines: Vec::new(), dump: dump.as_ref().map(|_| Vec::new()), note: String::new() };
    w.keep(lines);
    let first = w.rec.observe(&ms, &s.rules, &s.state, false);
    w.keep(first);
    drive(&mut s, a.as_mut(), span, &mut w).map_err(Fail::Check)?;
    if let (Some(path), Some(d)) = (&dump, &w.dump) {
        std::fs::write(path, d.join("\n") + "\n").map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    }
    let sim = series(&w.lines, cp.tick, &project, &costs);

    let mut t = format!(
        "checkpoint {id} ({}): seed {}, run {} day {}, made on rules revision {}{}\n",
        cp.name,
        cp.seed,
        cp.run,
        cp.day,
        cp.rules_revision,
        if cp.rules_revision != RULES_REVISION {
            format!(" (STALE: this engine plays {RULES_REVISION})")
        } else {
            String::new()
        },
    );
    for c in &cp.overrides {
        let _ = writeln!(t, "override: {}", serde_json::to_string(c).expect("a cheat serializes"));
    }
    let cost_line: Vec<String> = costs.iter().map(|(k, v)| format!("{k} {v}")).collect();
    let _ = writeln!(t, "{}: costs {}", p.name, cost_line.join(", "));
    let _ = writeln!(t, "player: {player}, {span} days on from the checkpoint");
    let mut human_series = None;
    if let (Some(h), Some(path)) = (&human, &log) {
        let named = h.checkpoint.as_ref().and_then(|c| c.get("id")).and_then(|x| x.as_str());
        let made = h.checkpoint.as_ref().and_then(|c| c.get("rules_revision")).and_then(|x| x.as_u64());
        let _ = writeln!(
            t,
            "human: {path} (career {}), rules revision {}, from checkpoint {} made on revision {}",
            h.career,
            h.rules_revision,
            named.unwrap_or("NONE NAMED"),
            made.map_or("?".to_string(), |r| r.to_string()),
        );
        if named != Some(id.as_str()) {
            let _ = writeln!(t, "warning: the log does not name checkpoint {id}: the two sides may not share a start");
        }
        if made.is_some_and(|r| r != u64::from(cp.rules_revision)) || h.rules_revision != u64::from(RULES_REVISION) {
            let _ = writeln!(t, "warning: the log, the checkpoint file and this engine are not all on one rules revision: the skilled side plays today's rules from today's file");
        }
        if let Some(from) = h.human_from.filter(|f| *f != cp.tick) {
            let _ = writeln!(t, "warning: the log's human play starts at tick {from}, not the checkpoint's {}: the days between were the live autoplayer's, counted here as the human's", cp.tick);
        }
        let sr = series(&h.lines, cp.tick, &project, &costs);
        if sr.is_empty() {
            let _ = writeln!(t, "warning: the log has no record snapshots from tick {} on", cp.tick);
        }
        human_series = Some(sr);
    }
    let res: Vec<&String> = costs.keys().collect();
    let at = |sr: &[Sample], d: u64| sr.iter().rev().find(|x| x.days <= d).cloned();
    let cells = |x: Option<Sample>| -> String {
        match x {
            None => res.iter().map(|_| "- | ").collect::<String>() + "- | -",
            Some(x) => {
                let paid: String = res.iter().map(|r| format!("{} | ", x.paid.get(*r).copied().unwrap_or(0))).collect();
                format!("{paid}{} | {}/{}{}", x.earned, x.run, x.day, if x.done { " done" } else { "" })
            }
        }
    };
    let head: String = res.iter().map(|r| format!("{r} | ")).collect();
    let sides = if human_series.is_some() { vec!["human", "skilled"] } else { vec!["skilled"] };
    let _ = write!(t, "\n| days |");
    for side in &sides {
        let _ = write!(t, " {side}: {head}earned | run/day |");
    }
    let _ = write!(t, "\n|---|");
    for _ in &sides {
        let _ = write!(t, "{}---|---|", "---|".repeat(res.len()));
    }
    t.push('\n');
    let mut d = 0;
    loop {
        let _ = write!(t, "| {d} |");
        if let Some(h) = &human_series {
            let _ = write!(t, " {} |", cells(at(h, d)));
        }
        let _ = writeln!(t, " {} |", cells(at(&sim, d)));
        if d >= span {
            break;
        }
        d = (d + every).min(span);
    }
    let _ = writeln!(t, "\nPaid: toward the project's next completion, whole units. Earned: credits earned since the checkpoint. Each row is a side's last record snapshot at or before that day (snapshots come about every {} run days).", crate::playrecord::SNAPSHOT_DAYS);
    let filled = |name: &str, sr: &[Sample], t: &mut String| {
        if let Some(x) = sr.last() {
            let parts: Vec<String> = costs
                .iter()
                .map(|(k, c)| {
                    format!("{k} {:.0}%", 100.0 * x.paid.get(k).copied().unwrap_or(0) as f64 / (*c).max(1) as f64)
                })
                .collect();
            let _ = writeln!(t, "{name} after {} days: {}; {} credits earned", x.days, parts.join(", "), x.earned);
        }
    };
    if let Some(h) = &human_series {
        filled("human", h, &mut t);
    }
    filled("skilled", &sim, &mut t);
    Ok(t)
}

/// `hh-sim checkpoints stale`: why the checkpoints are stale, or `current`
/// (`scripts/warning_checks.py`).
fn stale_line(args: &[String]) -> Result<String, Fail> {
    if !args.is_empty() {
        return usage("checkpoints stale takes no arguments");
    }
    let why = stale(Path::new(".")).map_err(Fail::Check)?;
    Ok(why.map_or("current".to_string(), |w| format!("stale: {w}")) + "\n")
}

/// `hh-sim checkpoints make|stale|vs ...`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    match args.split_first() {
        Some((c, rest)) if c == "make" => make(rest),
        Some((c, rest)) if c == "stale" => stale_line(rest),
        Some((c, rest)) if c == "vs" => vs(rest),
        _ => usage("checkpoints: make, stale or vs"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 484: a module added under `agents/generalist/` is in [`PLAYER_SOURCES`] too.
    #[test]
    fn every_generalist_module_is_a_player_source() {
        // From the crate's folder, where cargo runs a test.
        for e in std::fs::read_dir("src/agents/generalist").unwrap() {
            let path = e.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(PLAYER_SOURCES.contains(&text.as_str()), "{} is not in PLAYER_SOURCES", path.display());
        }
    }

    /// 457: a cost edit moves the content's code, a description edit doesn't.
    #[test]
    fn the_content_code_moves_with_play_not_prose() {
        let code = |text: &str| code_of([("research.json", text)].into_iter());
        let base = code(r#"[{"id":"a","cost":"500","description":"One."}]"#);
        assert_eq!(base, code(r#"[{"id":"a","cost":"500","description":"Two."}]"#));
        assert_ne!(base, code(r#"[{"id":"a","cost":"600","description":"One."}]"#));
        // 511: a quest's reward line is prose; an achievement's `reward` is an object, and play.
        assert_eq!(code(r#"[{"id":"a","reward":"One."}]"#), code(r#"[{"id":"a","reward":"Two."}]"#));
        assert_ne!(code(r#"[{"id":"a","reward":{"n":1}}]"#), code(r#"[{"id":"a","reward":{"n":2}}]"#));
        assert_ne!(base, code(r#"[{"id":"a","cost":"500","visible_when":"never","description":"One."}]"#));
    }

    /// 512: the first seed that fits, in seed order and within the range, and the spec's seed
    /// line alone rewritten.
    #[test]
    fn a_seed_that_no_longer_fits_gives_way_to_the_next() {
        for threads in [1, 6] {
            let on = |s: u64| [109, 111].contains(&s).then_some(s * 2);
            assert_eq!(first_fit(101, 30, threads, on), Some((109, 218)));
            assert_eq!(first_fit(101, 8, threads, on), None);
            assert_eq!(first_fit(101, 9, threads, on), Some((109, 218)));
        }
        let text = include_str!("../../../configs/sim/checkpoints.json");
        let seed = serde_json::from_str::<Spec>(text).unwrap().seed;
        let moved = with_seed(text, seed, 7).unwrap();
        assert_eq!(serde_json::from_str::<Spec>(&moved).unwrap().seed, 7);
        assert_eq!(with_seed(&moved, 7, seed).unwrap(), text);
        assert_eq!(with_seed(text, 7, 8), None);
    }

    /// 512: what the index says each game holds, by the quests' and achievements' names.
    #[test]
    fn the_index_says_what_a_game_holds() {
        let mut g = Session::new(&crate::test_config(), 1, None).unwrap().state;
        assert_eq!(holds(&g)["quests"], serde_json::json!([]));
        assert_eq!(holds(&g)["waves_beaten"], serde_json::json!([]));
        let side = content().events.iter().find(|e| e.is_side()).unwrap();
        let a = &content().achievements[0];
        g.career.completed_quests.extend(["qpower_boot_sequence".to_string(), side.id.clone()]);
        g.career.achievements.insert(a.id.clone());
        let h = holds(&g);
        assert_eq!(h["quests"], serde_json::json!(["1.1 — First Light"]));
        assert_eq!(h["side_quests"], serde_json::json!([side.title]));
        assert_eq!(h["achievements"], serde_json::json!([a.name]));
    }

    /// The committed spec reads, and each named checkpoint's overrides apply to a game.
    #[test]
    fn the_spec_reads_and_its_overrides_apply() {
        let spec: Spec = serde_json::from_str(include_str!("../../../configs/sim/checkpoints.json")).unwrap();
        let config = crate::test_config();
        assert!(!spec.named.is_empty());
        for n in &spec.named {
            let mut s = Session::new(&config, spec.seed, None).unwrap();
            for c in &n.overrides {
                s.apply(&Action::Cheat { cheat: c.clone() }).unwrap_or_else(|e| panic!("{}: {e}", n.id));
            }
            for p in n.when.project_unfunded.iter().chain(&n.when.finishes) {
                assert!(content().project(p).is_some(), "{}: unknown project {p}", n.id);
            }
        }
    }

    /// A side's series: paid from the snapshots' `funding`, credits earned since the first
    /// snapshot across a retirement, the project's costs once it is done.
    #[test]
    fn a_series_reads_funding_and_earnings_from_the_checkpoint_on() {
        let snap = |tick: u64, run: u32, day: u64, earned: i64, paid: i64| Line::Snapshot {
            tick,
            run,
            day,
            resources: BTreeMap::new(),
            buildings: BTreeMap::new(),
            ranks: BTreeMap::new(),
            boredom: 0,
            earned,
            funding: if paid > 0 {
                BTreeMap::from([("p".to_string(), BTreeMap::from([("credits".to_string(), paid)]))])
            } else {
                BTreeMap::new()
            },
        };
        let hit = |tick: u64, event: &str| Line::Event { tick, run: 3, day: 0, event: event.into() };
        let lines = vec![
            snap(90, 3, 90, 999, 5), // before the checkpoint: not read
            snap(100, 3, 100, 40, 0),
            snap(110, 3, 110, 70, 12),
            Line::RunEnd { tick: 115, run: 3, day: 115, earned: 80, per_day: 0.0, reason: None, summary: None },
            snap(116, 4, 0, 0, 12),
            snap(126, 4, 10, 25, 30),
            hit(130, "project_done:p"),
            snap(136, 4, 20, 50, 0),
        ];
        let costs = BTreeMap::from([("credits".to_string(), 100)]);
        let s = series(&lines, 100, "p", &costs);
        let got: Vec<(u64, i64, i64)> =
            s.iter().map(|x| (x.days, x.paid.get("credits").copied().unwrap_or(0), x.earned)).collect();
        assert_eq!(got, vec![(0, 0, 0), (10, 12, 30), (16, 12, 40), (26, 30, 65), (36, 100, 90)]);
        assert!(s.last().unwrap().done);
    }
}
