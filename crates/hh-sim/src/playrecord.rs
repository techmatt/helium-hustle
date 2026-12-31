//! The play record (Matt, 2026-11-27): what a career did, written into its play log as
//! it plays (web/PLAYLOGS.md), so a log stays readable after the rules
//! change. Nothing in it is recomputed later: `hh-sim vs-human --skilled` reads it
//! instead of replaying ([`PlayRecord`]).
//!
//! Five kinds of line, each with the career `tick` and the `run` and `day` it is about:
//! - `record_start`: the record's format, and whether it began mid-career (`resumed`, a
//!   game loaded without its record, so its first milestones read late);
//! - `snapshot`, about every [`SNAPSHOT_DAYS`] run days and on each run's first look:
//!   resources and buildings owned (whole numbers, zeros left out), ideology ranks,
//!   boredom, credits earned this run, and what each part-paid project has been paid;
//! - `landmark`: `milestone:<id>`, `project:<id>` (a project's first completion),
//!   `rank5:<axis>` (the first this-run rank 5 on that axis), each once a career;
//! - `event` (147): one happening, `<what>:<id>` (the list: [`Seen`]);
//! - `run_end`: a run's days, credits earned and credits a day, and (147) why it ended
//!   (`forced` or `chosen`, with its [`RunSummary`]; or the outcome of the timeline whose end cut it
//!   short, `fell` or a win's: 618).
//!
//! The milestones and landmarks are the sim's own measure ([`Marks`]), so the human's
//! record and a sim player's career read alike.

use std::collections::BTreeMap;

use hh_core::modules::{adversaries, economy, events, ideology, projects};
use hh_core::{content, Fx, GameState, Rules};
use serde::{Deserialize, Serialize};

use crate::milestones::{last_retirement, Hit, Marks, Milestones};

pub const FORMAT: &str = "hh-playrecord/1";

/// The career log's kind of a timeline's end (`timeline::end_timeline`).
const TIMELINE_END: &str = "timeline_end";

/// Run days between snapshots: a log format choice (about 10 days, Matt), not a rule.
pub const SNAPSHOT_DAYS: u64 = 10;

/// A record line, tagged by `kind` (the play log's own field).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Line {
    RecordStart {
        format: String,
        tick: u64,
        run: u32,
        day: u64,
        resumed: bool,
    },
    Snapshot {
        tick: u64,
        run: u32,
        day: u64,
        resources: BTreeMap<String, i64>,
        buildings: BTreeMap<String, u32>,
        ranks: BTreeMap<String, i64>,
        boredom: i64,
        /// Credits earned this run so far.
        earned: i64,
        /// What each project under way has been paid toward its next completion, by
        /// resource (193; absent while nothing is part-paid).
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        funding: BTreeMap<String, BTreeMap<String, i64>>,
    },
    Landmark {
        tick: u64,
        run: u32,
        day: u64,
        landmark: String,
    },
    Event {
        tick: u64,
        run: u32,
        day: u64,
        event: String,
    },
    RunEnd {
        tick: u64,
        run: u32,
        day: u64,
        earned: i64,
        per_day: f64,
        /// `forced`, `chosen` or a timeline's outcome (none in a play log from before 147, which the sim still
        /// reads).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        summary: Option<RunSummary>,
    },
}

/// A finished run in a few counts: the engine's own run stats, and the project
/// completions the record saw in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    pub buildings_built: u32,
    pub research: u32,
    pub projects_done: u32,
    pub shipments: u32,
}

fn whole(x: Fx) -> i64 {
    x.floor_int()
}

/// What the record last saw, so `event` lines are the differences (147). Each `event`
/// names `<what>:<id>`:
/// - `quest_start:<id>` (the main quest now active), `quest_done:<id>` (any quest
///   completed, main or side);
/// - `research:<id>`, bought this run;
/// - `first:<building>`, the first copy owned this run (bought, built or granted after the
///   run began: a run's starting buildings don't count);
/// - `fund_start:<project>` and `fund_end:<project>` (its funding rates go from all zero
///   to any nonzero, and back), `project_done:<project>` (each completion);
/// - `adversary:<id>` and `adversary_gone:<id>` (speculators: once a wave has landed this run;
///   ATLAS: once met);
/// - `fired:<event>`, a one-off event firing this run (`speculators_arrive`,
///   `running_on_fumes`; quests are `quest_*`);
/// - `rank:<axis>:<n>`, an axis's ideology rank changing;
/// - `log:<kind>:<id>`, a career log entry the others don't cover (achievements,
///   unlocks, the timeline's: timeline, earth tech, timeline end).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Seen {
    quest: Option<String>,
    quests: std::collections::BTreeSet<String>,
    research: std::collections::BTreeSet<String>,
    built: std::collections::BTreeSet<String>,
    funded: std::collections::BTreeSet<String>,
    done: BTreeMap<String, u32>,
    present: std::collections::BTreeSet<String>,
    fired: std::collections::BTreeSet<String>,
    ranks: BTreeMap<String, i64>,
    log: usize,
    /// Project completions this run (the run summary's).
    run_projects: u32,
}

impl Seen {
    fn now(r: &Rules, g: &GameState) -> Seen {
        let c = content();
        Seen {
            quest: events::active_quest(g).map(|e| e.id.clone()),
            quests: g.career.completed_quests.clone(),
            research: g.run.research.clone(),
            built: g.run.buildings.iter().filter(|(_, h)| h.owned > 0).map(|(k, _)| k.clone()).collect(),
            funded: funded(g),
            done: c.projects.iter().map(|p| (p.id.clone(), projects::completions(g, p))).collect(),
            present: adversaries::ADVERSARIES
                .iter()
                .filter(|a| adversaries::present(g, a))
                .map(|a| a.to_string())
                .collect(),
            fired: g.run.events.keys().filter(|id| c.event(id).is_none_or(|e| e.is_one_off())).cloned().collect(),
            ranks: content::AXES.iter().map(|a| (a.to_string(), ideology::rank(r, g, a))).collect(),
            log: g.career.log.len(),
            run_projects: 0,
        }
    }

    /// The happenings from what was seen to `now`, as `event` names; `new_run`: a run began
    /// since (its research, buildings and fired events start over, silently but for the
    /// events).
    fn diff(&mut self, now: Seen, g: &GameState, new_run: bool) -> Vec<String> {
        let mut out = Vec::new();
        if now.quest != self.quest {
            if let Some(q) = &now.quest {
                out.push(format!("quest_start:{q}"));
            }
        }
        out.extend(now.quests.difference(&self.quests).map(|q| format!("quest_done:{q}")));
        if new_run {
            self.run_projects = 0;
            self.fired.clear();
        } else {
            out.extend(now.research.difference(&self.research).map(|x| format!("research:{x}")));
            out.extend(now.built.difference(&self.built).map(|x| format!("first:{x}")));
        }
        out.extend(now.funded.difference(&self.funded).map(|x| format!("fund_start:{x}")));
        out.extend(self.funded.difference(&now.funded).map(|x| format!("fund_end:{x}")));
        for (id, n) in &now.done {
            if *n > self.done.get(id).copied().unwrap_or(0) {
                out.push(format!("project_done:{id}"));
                self.run_projects += u32::from(!new_run);
            }
        }
        out.extend(now.present.difference(&self.present).map(|x| format!("adversary:{x}")));
        out.extend(self.present.difference(&now.present).map(|x| format!("adversary_gone:{x}")));
        out.extend(now.fired.difference(&self.fired).map(|x| format!("fired:{x}")));
        for (axis, n) in &now.ranks {
            if self.ranks.get(axis) != Some(n) {
                out.push(format!("rank:{axis}:{n}"));
            }
        }
        for e in g.career.log.iter().skip(self.log.min(now.log)) {
            if !matches!(e.kind.as_str(), "quest" | "research" | "project")
                && !crate::milestones::is_retirement(&e.kind)
            {
                out.push(format!("log:{}:{}", e.kind, e.id));
            }
        }
        let run_projects = self.run_projects;
        *self = Seen { run_projects, ..now };
        out
    }
}

fn funded(g: &GameState) -> std::collections::BTreeSet<String> {
    g.run
        .project_rates
        .iter()
        .filter(|(_, rates)| rates.values().any(|v| *v != Fx::ZERO))
        .map(|(k, _)| k.clone())
        .collect()
}

/// Keeps the record as a career plays: [`Recorder::before`] before each tick,
/// [`Recorder::observe`] after each tick and each round of actions. Serializable: the web
/// client saves it with the game, so a reload keeps the record whole.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recorder {
    marks: Marks,
    run: u32,
    /// The run's credits earned at the last observation (a retirement's `run_end`).
    earned: Fx,
    /// The run and day of the last snapshot.
    snapshot: Option<(u32, u64)>,
    /// What the `event` lines are the differences from.
    seen: Seen,
}

impl Recorder {
    /// A record from the state now; `resumed`: the career began before it.
    pub fn new(ms: &Milestones, r: &Rules, g: &GameState, resumed: bool) -> (Recorder, Vec<Line>) {
        let rec = Recorder {
            marks: Marks::new(ms, g),
            run: g.career.run_number,
            earned: g.run.stats.credits_earned,
            snapshot: None,
            seen: Seen::now(r, g),
        };
        let start = Line::RecordStart {
            format: FORMAT.into(),
            tick: g.tick,
            run: g.career.run_number,
            day: g.run.day,
            resumed,
        };
        (rec, vec![start])
    }

    pub fn before(&mut self, g: &GameState) {
        self.marks.tracker.before_state(g);
    }

    /// The lines the state now adds to the record: after a tick (`ticked`), or after a
    /// round of actions. Long goals are read after ticks only, as the sim's
    /// [`crate::career::Meter`] reads them (milestones after both).
    pub fn observe(&mut self, ms: &Milestones, r: &Rules, g: &GameState, ticked: bool) -> Vec<Line> {
        let mut out = Vec::new();
        let mut ended = None;
        // A timeline's end starts its next at run 1 again, and logs no retirement.
        let cut_short = g.career.log.iter().skip(self.seen.log).any(|e| e.kind == TIMELINE_END);
        let new_run = cut_short || g.career.run_number != self.run;
        let now = Seen::now(r, g);
        if new_run {
            let mark = g.saga.history.last().and_then(|t| t.chronicle.runs.last()).filter(|_| cut_short);
            if let Some(m) = mark {
                let earned = m.credits;
                let per_day = if m.days > 0 { earned.to_f64() / m.days as f64 } else { 0.0 };
                out.push(Line::RunEnd {
                    tick: g.tick,
                    run: m.run,
                    day: m.days,
                    earned: whole(earned),
                    per_day,
                    reason: m.ended.clone(),
                    summary: None,
                });
                ended = Some((m.run, m.days));
            } else if let Some(e) = last_retirement(g) {
                let per_day = if e.day > 0 { self.earned.to_f64() / e.day as f64 } else { 0.0 };
                let reason = Some(if e.kind == "retired" { "chosen" } else { "forced" }.to_string());
                // What completed on the run's last day is the ended run's.
                let last = now.done.iter().filter(|(id, n)| **n > self.seen.done.get(*id).copied().unwrap_or(0));
                let projects_done = self.seen.run_projects + last.count() as u32;
                let summary = g.career.last_run.as_ref().map(|l| RunSummary {
                    buildings_built: l.stats.buildings_built,
                    research: l.stats.research_completed,
                    projects_done,
                    shipments: l.stats.shipments,
                });
                out.push(Line::RunEnd {
                    tick: g.tick,
                    run: e.run,
                    day: e.day,
                    earned: whole(self.earned),
                    per_day,
                    reason,
                    summary,
                });
                ended = Some((e.run, e.day));
            }
            self.run = g.career.run_number;
        }
        for event in self.seen.diff(now, g, new_run) {
            out.push(Line::Event { tick: g.tick, run: g.career.run_number, day: g.run.day, event });
        }
        self.marks.tracker.after_state(g);
        let at = |h: &Hit, key: String| Line::Landmark { tick: g.tick, run: h.run, day: h.day, landmark: key };
        for id in self.marks.check(ms, g, ended) {
            out.push(at(&self.marks.hits[&id], format!("milestone:{id}")));
        }
        if ticked {
            for key in self.marks.landmarks(r, g, ended) {
                out.push(at(&self.marks.landmarks[&key], key));
            }
        }
        self.earned = g.run.stats.credits_earned;
        let due = match self.snapshot {
            Some((run, day)) => run != g.career.run_number || g.run.day >= day + SNAPSHOT_DAYS,
            None => true,
        };
        if due {
            self.snapshot = Some((g.career.run_number, g.run.day));
            out.push(snapshot(r, g));
        }
        out
    }
}

fn snapshot(r: &Rules, g: &GameState) -> Line {
    let c = content();
    let resources = c
        .resources
        .iter()
        .filter(|x| x.id != economy::BOREDOM)
        .map(|x| (x.id.clone(), whole(g.amount(&x.id))))
        .filter(|x| x.1 != 0)
        .collect();
    let buildings = c.buildings.iter().map(|b| (b.id.clone(), g.owned(&b.id))).filter(|x| x.1 > 0).collect();
    let ranks = content::AXES.iter().map(|a| (a.to_string(), ideology::rank(r, g, a))).collect();
    let funding = c
        .projects
        .iter()
        .filter_map(|p| {
            let paid: BTreeMap<String, i64> =
                projects::progress(g, p)?.iter().map(|(k, v)| (k.clone(), whole(*v))).filter(|x| x.1 != 0).collect();
            (!paid.is_empty()).then(|| (p.id.clone(), paid))
        })
        .collect();
    Line::Snapshot {
        funding,
        tick: g.tick,
        run: g.career.run_number,
        day: g.run.day,
        resources,
        buildings,
        ranks,
        boredom: whole(g.amount(economy::BOREDOM)),
        earned: whole(g.run.stats.credits_earned),
    }
}

/// A run's credits a day: finished, or the run under way (`open`) at its last snapshot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunCredits {
    pub run: u32,
    pub days: u64,
    pub per_day: f64,
    pub open: bool,
}

/// The record read back from a log: its first line, the milestones and long goals by
/// when each was first met, and credits a day by run.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PlayRecord {
    pub start: Option<(u64, u32, u64, bool)>,
    pub milestones: BTreeMap<String, Hit>,
    pub landmarks: BTreeMap<String, Hit>,
    pub runs: Vec<RunCredits>,
    pub snapshots: u64,
    /// The last snapshot's tick, run, day and credits earned.
    pub last: Option<(u64, u32, u64, i64)>,
    /// Every `event` line (147; none in an older log), in order.
    pub events: Vec<(String, Hit)>,
    /// Each ended run's reason and summary, by run (147).
    pub run_ends: BTreeMap<u32, (Option<String>, Option<RunSummary>)>,
}

/// The first hit of each `event` line under `prefix` (`quest_done:`), by the rest.
pub fn firsts(events: &[(String, Hit)], prefix: &str) -> BTreeMap<String, Hit> {
    let mut out = BTreeMap::new();
    for (e, h) in events {
        if let Some(id) = e.strip_prefix(prefix) {
            out.entry(id.to_string()).or_insert(*h);
        }
    }
    out
}

/// A career's record from its actions, played again from the start under a recorder to
/// `end_tick` (the skilled player's side of `vs-human --skilled`, read as a log's is).
pub fn record_actions(
    config: &hh_core::Config,
    seed: u64,
    scenario: Option<&hh_core::Scenario>,
    actions: &[hh_core::Stamped],
    end_tick: u64,
    ms: &Milestones,
) -> Result<PlayRecord, String> {
    let mut s = hh_core::Session::new(config, seed, scenario)?;
    let (mut rec, lines) = Recorder::new(ms, &s.rules, &s.state, false);
    let mut record = PlayRecord::default();
    let read = |ls: Vec<Line>, record: &mut PlayRecord| {
        for l in ls {
            record.read(&serde_json::to_value(l).expect("a line serializes"));
        }
    };
    read(lines, &mut record);
    let mut i = 0;
    while s.state.tick < end_tick {
        let mut acted = false;
        while i < actions.len() && actions[i].tick == s.state.tick {
            s.apply(&actions[i].action)?;
            i += 1;
            acted = true;
        }
        if acted {
            read(rec.observe(ms, &s.rules, &s.state, false), &mut record);
        }
        rec.before(&s.state);
        s.advance(1);
        read(rec.observe(ms, &s.rules, &s.state, true), &mut record);
    }
    Ok(record)
}

impl PlayRecord {
    /// Reads one line (in tick order); a line of another kind is not the record's.
    pub fn read(&mut self, line: &serde_json::Value) {
        let Ok(l) = serde_json::from_value::<Line>(line.clone()) else { return };
        match l {
            Line::RecordStart { tick, run, day, resumed, .. } => {
                self.start.get_or_insert((tick, run, day, resumed));
            }
            Line::Snapshot { tick, run, day, earned, .. } => {
                self.snapshots += 1;
                self.last = Some((tick, run, day, earned));
            }
            Line::Landmark { tick, run, day, landmark } => {
                let hit = Hit { tick, run, day };
                match landmark.strip_prefix("milestone:") {
                    Some(id) => self.milestones.entry(id.to_string()).or_insert(hit),
                    None => self.landmarks.entry(landmark).or_insert(hit),
                };
            }
            Line::Event { tick, run, day, event } => self.events.push((event, Hit { tick, run, day })),
            Line::RunEnd { run, day, per_day, reason, summary, .. } => {
                if !self.runs.iter().any(|r| r.run == run) {
                    self.runs.push(RunCredits { run, days: day, per_day, open: false });
                    self.run_ends.insert(run, (reason, summary));
                }
            }
        }
    }

    /// Credits a day by run, the run under way last (from its last snapshot).
    pub fn credits_by_run(&self) -> Vec<RunCredits> {
        let mut v = self.runs.clone();
        if let Some((_, run, day, earned)) = self.last {
            if !v.iter().any(|r| r.run == run) && day > 0 {
                v.push(RunCredits { run, days: day, per_day: earned as f64 / day as f64, open: true });
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hh_core::Session;

    /// The record a career writes as it plays reads back as the sim's own measure: the
    /// same milestones and landmarks a [`crate::career::Meter`] finds on that career.
    #[test]
    fn a_record_reads_back_as_the_meter_measures() {
        let config = crate::test_config();
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        // A scripted career's actions, played again under a meter and a recorder.
        let mut played = Session::new(&config, 7, None).unwrap();
        hh_core::driver::play(&mut played, 900, hh_core::driver::Policy::Script);
        let actions = played.record().actions;
        let mut s = Session::new(&config, 7, None).unwrap();
        let mut meter = crate::career::Meter::new(&s, &ms, &[]);
        let (mut rec, mut lines) = Recorder::new(&ms, &s.rules, &s.state, false);
        let mut record = PlayRecord::default();
        let mut snaps = 0;
        let mut i = 0;
        for _ in 0..900u64 {
            let mut acted = 0;
            while i < actions.len() && actions[i].tick == s.state.tick {
                s.apply(&actions[i].action).unwrap();
                i += 1;
                acted += 1;
            }
            if acted > 0 {
                meter.look(&s, acted);
                lines.extend(rec.observe(&ms, &s.rules, &s.state, false));
            }
            rec.before(&s.state);
            meter.tick(&mut s).unwrap();
            lines.extend(rec.observe(&ms, &s.rules, &s.state, true));
        }
        for l in &lines {
            if matches!(l, Line::Snapshot { .. }) {
                snaps += 1;
            }
            record.read(&serde_json::to_value(l).unwrap());
        }
        let g = meter.finish(&s, 7, "test", Vec::new(), 0.0);
        assert!(!g.milestones.is_empty(), "the test career meets a milestone");
        assert_eq!(record.milestones, g.milestones);
        assert_eq!(record.landmarks.keys().collect::<Vec<_>>(), g.landmarks.keys().collect::<Vec<_>>());
        for (k, h) in &record.landmarks {
            assert_eq!((h.run, h.day), (g.landmarks[k].run, g.landmarks[k].day), "{k}");
        }
        assert_eq!(record.snapshots, snaps);
        assert!((900 / SNAPSHOT_DAYS - 1..=900 / SNAPSHOT_DAYS + 2).contains(&snaps), "{snaps} snapshots");
        // A recorder survives a save: the same lines after a round trip.
        let back: Recorder = serde_json::from_str(&serde_json::to_string(&rec).unwrap()).unwrap();
        let (mut a, mut b) = (rec, back);
        a.before(&s.state);
        b.before(&s.state);
        s.advance(1);
        assert_eq!(a.observe(&ms, &s.rules, &s.state, true), b.observe(&ms, &s.rules, &s.state, true));
    }

    /// The record's `event` lines and a `run_end`'s reason and summary (147), on a scripted
    /// career that retires.
    #[test]
    fn a_record_keeps_quests_research_first_builds_and_why_runs_end() {
        let config = crate::test_config();
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        let mut played = Session::new(&config, 7, None).unwrap();
        hh_core::driver::play(&mut played, 2000, hh_core::driver::Policy::Script);
        // Act 1 is one run (288): the chain completed by cheat through the Telescope
        // retires it.
        while hh_core::modules::career::act1(&played.state) {
            let cheat = hh_core::Action::Cheat { cheat: hh_core::Cheat::CompleteQuest };
            played.apply(&cheat).unwrap();
        }
        played.advance(1);
        assert!(played.state.career.retirements > 0, "the career retires");
        let rec = record_actions(&config, 7, None, &played.record().actions, played.state.tick, &ms).unwrap();
        let has = |p: &str| rec.events.iter().any(|(e, _)| e.starts_with(p));
        for p in ["quest_start:", "quest_done:", "research:", "first:", "fired:", "adversary:"] {
            assert!(has(p), "{p}: {:?}", rec.events);
        }
        // A quest done is the career's, once; its day is in its run.
        let done = firsts(&rec.events, "quest_done:");
        assert_eq!(done.keys().collect::<Vec<_>>(), played.state.career.completed_quests.iter().collect::<Vec<_>>());
        let (reason, summary) = &rec.run_ends[&1];
        assert!(matches!(reason.as_deref(), Some("forced" | "chosen")), "{reason:?}");
        assert!(summary.as_ref().is_some_and(|s| s.buildings_built > 0), "{summary:?}");
    }

    /// A project that ends its run (the Deep Space Telescope) counts for that run, not the next.
    #[test]
    fn a_run_counts_the_project_that_ends_it() {
        use hh_core::content::content;
        use hh_core::modules::{events, projects};
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        let mut s = Session::new(&crate::test_config(), 7, None).unwrap();
        while events::active_quest(&s.state).is_some_and(|e| e.id != "qdeep_space_telescope") {
            s.apply(&hh_core::Action::Cheat { cheat: hh_core::Cheat::CompleteQuest }).unwrap();
        }
        let p = content().project("deep_space_telescope").unwrap();
        for res in p.costs.keys() {
            let paid = projects::cost(&s.rules, &s.state, p, res);
            s.state.career.projects.progress.entry(p.id.clone()).or_default().insert(res.clone(), paid);
        }
        s.state.run.project_rates.insert(p.id.clone(), [("credits".to_string(), Fx::ONE)].into());
        let (mut rec, _) = Recorder::new(&ms, &s.rules, &s.state, false);
        rec.before(&s.state);
        s.advance(1);
        assert_eq!(s.state.career.run_number, 2, "the Telescope retired the run");
        let lines = rec.observe(&ms, &s.rules, &s.state, true);
        let done = lines.iter().find_map(|l| match l {
            Line::RunEnd { summary, .. } => summary.as_ref().map(|x| x.projects_done),
            _ => None,
        });
        assert_eq!((done, rec.seen.run_projects), (Some(1), 0));
    }

    /// (618) The run a fall cuts short has its own `run_end`, once, though the next timeline's first run may
    /// have its number.
    #[test]
    fn a_run_a_fall_ends_is_recorded_as_itself() {
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        let cp = crate::checkpoints::load(&format!("../../{}", crate::checkpoints::DIR), "act2_start").unwrap();
        let mut s = Session::resume(GameState::from_json(&cp.state).unwrap()).unwrap();
        s.apply(&hh_core::Action::Cheat { cheat: hh_core::Cheat::ToArrival }).unwrap();
        let (mut rec, _) = Recorder::new(&ms, &s.rules, &s.state, true);
        let ended = s.state.saga.ended;
        let mut ends = Vec::new();
        for _ in 0..2_000 {
            let (run, day) = (s.state.career.run_number, s.state.run.day);
            rec.before(&s.state);
            s.advance(1);
            let lines = rec.observe(&ms, &s.rules, &s.state, true);
            ends.extend(lines.into_iter().filter(|l| matches!(l, Line::RunEnd { .. })).map(|l| (l, run, day)));
            if s.state.saga.ended > ended && s.state.run.day > 2 {
                break;
            }
        }
        assert_eq!(s.state.saga.ended, ended + 1, "the timeline fell");
        let [(Line::RunEnd { run, day, reason, .. }, was, on)] = &ends[..] else { panic!("one end: {ends:?}") };
        assert_eq!((run, reason.as_deref()), (was, Some("fell")));
        assert!((*on..=on + 1).contains(day), "day {day} of {on}");
    }
}
