//! The debug autopilot (an accelerator: docs/simulator-measuring.md, *Accelerators*): a
//! sim player plays a career on from its current state, honestly, until a
//! target is reached: the next milestone, the next main-quest step, or every
//! milestone and main-quest step there is. Targets come from the data (the
//! milestones file, the `story` events in `content/events.json` and their
//! sub-objectives), so new acts need no code here unless they add a new kind
//! of condition. Nothing is faked: the player only acts through the view and
//! actions, and the engine ticks. The web debug menu drives it through
//! `hh-wasm`; `hh-sim accelerate` drives it natively. No clock: it runs in
//! wasm, where `Instant` panics.
//!
//! The sim agents, the ladder, the judge and the reports never build one.

use std::collections::BTreeSet;

use hh_core::content::{content, Condition};
use hh_core::modules::events::sub_key;
use hh_core::{Action, Boost, Cheat, GameState, Session, Stamped};
use serde::Serialize;

use crate::agents;
use crate::live::Seat;
use crate::milestones::{Milestones, Tracker};

/// The default drivers, `|`-separated: the autopilot plays the first and moves
/// to the next (round the list) once [`STALL`] ticks pass with no step met.
/// First the side-content driver (206, `agents/side.rs`): the expert committed to the
/// Nationalist on its stored strategies, with the layer that goes after open side quests and
/// milestones (since 200 nothing else plays side content). Then the same expert without that
/// layer (489: it was first until Act 1's launches paid Act 2's prices; under the boost it
/// then saved for Friends in High Places at one processor and met no step until the stall moved on).
/// Then the author uncommitted, kept on in a run while it lasts and dreaming from
/// the first boredom (the boost's slow boredom never reaches its usual threshold),
/// shipping every good made (`diversify`); then the expert committed to each other
/// axis in turn on its stored strategies (203: the uncommitted author stalls before
/// the Telescope; the committed ones finish the main quests and, in turn, rank on
/// each axis). Every driver plays past Act 1 (`acts=9`, 203): since the plain
/// author's removal (200) the author is the planner, whose later-act hand
/// (`agents/arc.rs`) is off unless `acts` names a later act. They stay the expert's
/// (221): they chase side content and later acts the generalist does not play.
pub const DEFAULT_AGENT: &str = "side:econ=1,cond=0,commit=1,fund_procs=3,plan=econ_arc,strat=career,acts=9|author:econ=1,cond=0,commit=1,fund_procs=3,plan=econ_arc,strat=career,acts=9|author:stale_days=4000,dream_at=1,diversify=1,acts=9|author:econ=1,cond=0,commit=2,fund_procs=3,plan=econ_arc,strat=career_humanist,acts=9|author:econ=1,cond=0,commit=3,fund_procs=3,plan=econ_arc,strat=career_rationalist,acts=9";

/// Ticks with no step met before the autopilot changes driver (4,000 cut
/// a global project short on one seed in six; 8,000 met every step on six).
pub const STALL: u64 = 8000;

/// One thing to reach: a milestone, a main-quest sub-objective or a main quest.
#[derive(Debug, Clone, Serialize)]
pub struct Step {
    /// `milestone:M5`, `quest:qtrade`, `quest:qa_voice`.
    pub id: String,
    pub name: String,
}

/// Every step there is, milestones first (file order), then every quest, main and
/// side, in content order, each quest's sub-objectives before it. A quest that can
/// never complete (condition `never`: the next act's hook) is left out.
pub fn steps(ms: &Milestones) -> Vec<Step> {
    let mut v: Vec<Step> = ms
        .milestones
        .iter()
        .map(|m| Step { id: format!("milestone:{}", m.id), name: format!("{} {}", m.id, m.name) })
        .collect();
    // Side quests (2.a, 2.b ...) are steps too, in file order.
    for e in content().events.iter().filter(|e| !e.is_one_off()) {
        match &e.condition {
            Condition::Never => continue,
            Condition::AllOf { sub_objectives } => {
                for s in sub_objectives {
                    v.push(Step {
                        id: format!("quest:{}", sub_key(&e.id, &s.id)),
                        name: format!("{}: {}", e.title, s.label),
                    });
                }
            }
            _ => {}
        }
        v.push(Step { id: format!("quest:{}", e.id), name: e.title.clone() });
    }
    v
}

/// Whether a step is a main quest's (a chain quest or one of its sub-objectives); the
/// rest, milestones and side quests, are side steps.
pub fn is_main(step: &str) -> bool {
    let Some(q) = step.strip_prefix("quest:") else { return false };
    let id = q.split(':').next().unwrap_or(q);
    content().events.iter().any(|e| e.is_chain() && e.id == id)
}

/// What to play toward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The first milestone not met yet.
    Milestone,
    /// The first main-quest step not met yet.
    Quest,
    /// Every step.
    End,
    /// Every main quest before this one (a chain quest's id), so that it is the active
    /// main quest: the debug "Set current quest". It gives up early, after [`STALL`]
    /// ticks with none of them met, at the furthest point the player got to.
    Current(&'static str),
}

impl Target {
    pub fn parse(s: &str) -> Result<Target, String> {
        match s {
            "milestone" => Ok(Target::Milestone),
            "quest" => Ok(Target::Quest),
            "end" => Ok(Target::End),
            _ => match s.strip_prefix("current:") {
                Some(q) => match content().events.iter().find(|e| e.is_chain() && e.id == q) {
                    Some(e) => Ok(Target::Current(e.id.as_str())),
                    None => Err(format!("autopilot: {q:?} is no main quest")),
                },
                None => Err(format!("autopilot: unknown target {s:?} (milestone, quest, end, current:<quest>)")),
            },
        }
    }
}

/// A step met while the autopilot played.
#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub id: String,
    pub name: String,
    pub tick: u64,
    pub run: u32,
    /// The driver playing when it was met (its index in the driver list, from 0).
    pub driver: usize,
}

/// Where a run stands after a [`Autopilot::step`].
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    /// The steps aimed at (one, or every step left for `end`), by id.
    pub aim: Vec<String>,
    /// Every aimed step met.
    pub reached: bool,
    /// The tick budget ran out first.
    pub gave_up: bool,
    pub ticks_played: u64,
    /// The driver playing now.
    pub driver: String,
    pub tick: u64,
    pub run: u32,
    /// Steps first met during this autopilot run, in order.
    pub hits: Vec<Hit>,
    /// Steps still unmet (any target), by display name.
    pub left: Vec<String>,
}

pub struct Autopilot {
    s: Session,
    /// The driver at the game (`crate::live::Seat`, the live autoplayer's seat too).
    seat: Seat,
    /// The driver specs, and which one plays.
    specs: Vec<String>,
    driver: usize,
    /// `played` when the last step was met or the driver changed.
    since: u64,
    ms: Milestones,
    tracker: Tracker,
    steps: Vec<Step>,
    met: BTreeSet<String>,
    aim: Vec<String>,
    hits: Vec<Hit>,
    played: u64,
    budget: u64,
    /// `Target::Current`: give up after [`STALL`] ticks with no aimed step met.
    stall_stop: bool,
    /// `played` when an aimed step was last met.
    aim_since: u64,
}

/// What [`Autopilot::step_watched`] tells its watcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Watched {
    /// After the player's look (its actions applied, if any).
    Look,
    BeforeTick,
    AfterTick,
}

impl Autopilot {
    /// Takes over `state`: applies the boost (when given) and the autopilot's
    /// marker, both cheats (so the game is marked accelerated), then aims at
    /// `target`. `budget` caps the ticks it plays before it gives up. `known`:
    /// step ids met earlier in the career (a run-scoped milestone, such as a
    /// building count, may not hold in the state now), counted as met.
    pub fn new(
        state: GameState,
        ms: Milestones,
        agent_spec: &str,
        target: Target,
        boost: Option<Boost>,
        budget: u64,
        known: &[String],
    ) -> Result<Autopilot, String> {
        let s = Session::resume(state)?;
        let specs: Vec<String> =
            agent_spec.split('|').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
        if specs.is_empty() {
            return Err("autopilot: no driver".into());
        }
        for spec in &specs {
            agents::build(spec, s.state.seed)?;
        }
        let agent = agents::build(&specs[0], s.state.seed)?;
        let steps = steps(&ms);
        let mut tracker = Tracker::new(&ms);
        tracker.before(&s);
        tracker.after(&s);
        let mut ap = Autopilot {
            seat: Seat::new(agent),
            s,
            specs,
            driver: 0,
            since: 0,
            ms,
            tracker,
            steps,
            met: BTreeSet::new(),
            aim: Vec::new(),
            hits: Vec::new(),
            played: 0,
            budget,
            stall_stop: matches!(target, Target::Current(_)),
            aim_since: 0,
        };
        ap.met = ap.met_now();
        ap.met.extend(known.iter().filter(|k| ap.steps.iter().any(|x| x.id == **k)).cloned());
        let open: Vec<&Step> = ap.steps.iter().filter(|x| !ap.met.contains(&x.id)).collect();
        ap.aim = match target {
            Target::Milestone => open.iter().find(|x| x.id.starts_with("milestone:")).map(|x| vec![x.id.clone()]),
            Target::Quest => open.iter().find(|x| x.id.starts_with("quest:")).map(|x| vec![x.id.clone()]),
            Target::End => Some(open.iter().map(|x| x.id.clone()).collect()),
            Target::Current(q) => Some(
                content()
                    .events
                    .iter()
                    .filter(|e| e.is_chain())
                    .take_while(|e| e.id != q)
                    .map(|e| format!("quest:{}", e.id))
                    .collect(),
            ),
        }
        .unwrap_or_default();
        if let Some(b) = boost {
            let a = Cheat::Boost { production: b.production, research: b.research, boredom: b.boredom };
            ap.s.apply(&Action::Cheat { cheat: a })?;
        }
        let name = match target {
            Target::Milestone => "milestone".to_string(),
            Target::Quest => "quest".to_string(),
            Target::End => "end".to_string(),
            Target::Current(q) => format!("current:{q}"),
        };
        ap.s.apply(&Action::Cheat { cheat: Cheat::Autopilot { target: name } })?;
        Ok(ap)
    }

    /// Steps met in the state now (milestones under this run's tracker).
    fn met_now(&self) -> BTreeSet<String> {
        let g = &self.s.state;
        let mut met = BTreeSet::new();
        for m in &self.ms.milestones {
            if self.tracker.met(&m.when, &self.s) {
                met.insert(format!("milestone:{}", m.id));
            }
        }
        for q in &g.career.completed_quests {
            met.insert(format!("quest:{q}"));
        }
        for q in &g.career.completed_sub_objectives {
            met.insert(format!("quest:{q}"));
        }
        met
    }

    fn note_hits(&mut self) {
        for id in self.met_now() {
            if self.met.insert(id.clone()) {
                if let Some(st) = self.steps.iter().find(|x| x.id == id) {
                    self.since = self.played;
                    if self.aim.contains(&id) {
                        self.aim_since = self.played;
                    }
                    self.hits.push(Hit {
                        id,
                        name: st.name.clone(),
                        tick: self.s.state.tick,
                        run: self.s.state.career.run_number,
                        driver: self.driver,
                    });
                }
            }
        }
    }

    pub fn reached(&self) -> bool {
        self.aim.iter().all(|a| self.met.contains(a))
    }

    /// The budget is spent, or (`Target::Current`) the aimed steps stalled.
    fn out_of_time(&self) -> bool {
        self.played >= self.budget || (self.stall_stop && self.played - self.aim_since >= STALL)
    }

    /// Plays up to `ticks` more ticks (looks included), stopping early once the
    /// target is reached or the budget is spent.
    pub fn step(&mut self, ticks: u64) -> Status {
        self.step_watched(ticks, |_, _| {})
    }

    /// [`Autopilot::step`], with `watch` told of each look (`Watched::Look`),
    /// and before and after each tick: the web's play record ([`crate::playrecord`])
    /// follows an autopilot's days as it follows the page's own.
    pub fn step_watched(&mut self, ticks: u64, mut watch: impl FnMut(Watched, &Session)) -> Status {
        let mut left = ticks;
        while left > 0 && !self.reached() && !self.out_of_time() {
            // Stalled: the next driver takes over at once (a fresh player, as a
            // new seat at the same game).
            if self.specs.len() > 1 && self.played - self.since >= STALL {
                self.driver = (self.driver + 1) % self.specs.len();
                let spec = &self.specs[self.driver];
                self.seat.replace(agents::build(spec, self.s.state.seed).expect("checked in new"));
                self.since = self.played;
            }
            if self.seat.gap == 0 {
                self.seat.look(&mut self.s, |s| watch(Watched::Look, s));
                self.tracker.after(&self.s);
                self.note_hits();
                if self.reached() {
                    break;
                }
            }
            let run = self.s.state.career.run_number;
            watch(Watched::BeforeTick, &self.s);
            self.tracker.before(&self.s);
            self.s.advance(1);
            self.tracker.after(&self.s);
            watch(Watched::AfterTick, &self.s);
            self.note_hits();
            self.played += 1;
            left -= 1;
            self.seat.gap -= 1;
            // A forced retirement wakes the player.
            if self.s.state.career.run_number != run {
                self.seat.gap = 0;
            }
        }
        self.status()
    }

    pub fn status(&self) -> Status {
        Status {
            aim: self.aim.clone(),
            reached: self.reached(),
            gave_up: !self.reached() && self.out_of_time(),
            ticks_played: self.played,
            driver: self.specs[self.driver].clone(),
            tick: self.s.state.tick,
            run: self.s.state.career.run_number,
            hits: self.hits.clone(),
            left: self.steps.iter().filter(|x| !self.met.contains(&x.id)).map(|x| x.name.clone()).collect(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.s.state
    }

    /// Every action applied since the autopilot took over (its two cheats first).
    pub fn actions(&self) -> &[Stamped] {
        self.s.actions()
    }
}

/// The default boost (`production,research,boredom`) of the web menu and
/// `hh-sim accelerate`: debug-only, so a number here, not a config.
pub const DEFAULT_BOOST: &str = "10,10,0.1";

pub fn parse_boost(s: &str) -> Result<Boost, String> {
    let v: Vec<&str> = s.split(',').collect();
    let [p, r, b] = v.as_slice() else {
        return Err(format!("boost {s:?}: expected production,research,boredom"));
    };
    let f = |x: &str| hh_core::Fx::parse(x).map_err(|e| format!("boost {s:?}: {e}"));
    Ok(Boost { production: f(p)?, research: f(r)?, boredom: f(b)? })
}

/// `hh-sim accelerate`: a fresh career on the autopilot, every step's tick
/// and the wall time.
pub fn cli(args: &[String]) -> Result<String, crate::Fail> {
    use crate::{usage, Fail};
    let mut config = crate::BASELINE.to_string();
    let mut seed = 0u64;
    let mut agent = DEFAULT_AGENT.to_string();
    let mut boost = Some(DEFAULT_BOOST.to_string());
    let mut target = "end".to_string();
    let mut budget = 1_000_000u64;
    let mut save = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        match a.as_str() {
            "--config" => config = val()?,
            "--seed" => seed = crate::number(a, &val()?)?,
            "--agent" => agent = val()?,
            "--boost" => boost = Some(val()?),
            "--no-boost" => boost = None,
            "--target" => target = val()?,
            "--budget" => budget = crate::number(a, &val()?)?,
            "--save" => save = Some(val()?),
            s => return usage(format!("accelerate: unknown argument {s}")),
        }
    }
    let c = crate::load_config(&config)?;
    let ms = crate::load_milestones(crate::MILESTONES)?;
    let boost = boost.map(|b| parse_boost(&b)).transpose().map_err(Fail::Usage)?;
    let target = Target::parse(&target).map_err(Fail::Usage)?;
    let start = std::time::Instant::now();
    let s = Session::new(&c, seed, None).map_err(Fail::Usage)?;
    let mut ap = Autopilot::new(s.state, ms, &agent, target, boost, budget, &[]).map_err(Fail::Usage)?;
    let st = ap.step(u64::MAX);
    let secs = start.elapsed().as_secs_f64();
    let mut out = String::new();
    use std::fmt::Write as _;
    // Each step met with the driver then playing (`d1` the first) and `side` for a side
    // step (a milestone or side quest: 206).
    for h in &st.hits {
        let _ = writeln!(
            out,
            "t{:>7} r{:<3} d{} {:<4} {}",
            h.tick,
            h.run,
            h.driver + 1,
            if is_main(&h.id) { "" } else { "side" },
            h.name
        );
    }
    for (i, spec) in agent.split('|').map(str::trim).filter(|x| !x.is_empty()).enumerate() {
        let _ = writeln!(out, "d{}: {spec}", i + 1);
    }
    let _ = writeln!(
        out,
        "{}: {} ticks in {secs:.1} s ({} actions); left: {}",
        if st.reached { "reached" } else { "NOT reached" },
        st.ticks_played,
        ap.actions().len(),
        if st.left.is_empty() { "none".to_string() } else { st.left.join("; ") }
    );
    if let Some(path) = save {
        let mut rec = s_record(&c, seed, ap.actions(), ap.state());
        rec.fingerprint = Some(ap.state().fingerprint());
        std::fs::write(&path, rec.to_json() + "\n").map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    }
    if st.reached {
        Ok(out)
    } else {
        Err(Fail::Report(out))
    }
}

/// A fresh game's record (no scenario) with `actions`, left at `g`'s tick.
fn s_record(c: &hh_core::Config, seed: u64, actions: &[Stamped], g: &GameState) -> hh_core::Record {
    hh_core::Record {
        format: hh_core::record::RECORD_FORMAT.to_string(),
        rules_revision: hh_core::RULES_REVISION,
        config: c.clone(),
        seed,
        scenario: None,
        actions: actions.to_vec(),
        ticks: g.tick,
        fingerprint: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(seed: u64) -> (hh_core::Config, Milestones, GameState) {
        let c = crate::test_config();
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        let g = Session::new(&c, seed, None).unwrap().state;
        (c, ms, g)
    }

    #[test]
    fn steps_come_from_the_data_and_leave_out_never_quests() {
        let (_, ms, _) = fresh(0);
        let st = steps(&ms);
        assert_eq!(st.iter().filter(|s| s.id.starts_with("milestone:")).count(), ms.milestones.len());
        assert!(st.iter().any(|s| s.id == "quest:qpower_boot_sequence"));
        assert!(st.iter().any(|s| s.id == "quest:qa_voice"));
        assert!(st.iter().any(|s| s.id == "quest:qbig_launch"), "side quests are steps");
        assert!(st.iter().any(|s| s.id == "quest:qoverload"), "the later acts' quests are steps");
        assert!(!st.iter().any(|s| s.id == "quest:qepilogue"), "a `never` quest is no step");
    }

    #[test]
    fn the_next_steps_are_reached_honestly_and_the_record_replays() {
        let (c, ms, g) = fresh(3);
        let boost = Some(parse_boost(DEFAULT_BOOST).unwrap());
        let mut ap = Autopilot::new(g.clone(), ms.clone(), DEFAULT_AGENT, Target::Quest, boost, 5000, &[]).unwrap();
        let st = ap.step(u64::MAX);
        assert!(st.reached, "{st:?}");
        assert_eq!(st.aim, vec!["quest:qpower_boot_sequence".to_string()]);
        assert!(ap.state().accelerated && ap.state().boost.is_some());
        // The next milestone from there, without a boost: the first one not met
        // (M1 met by the first autopilot, M2 told as met before: M3).
        let known: Vec<String> = st.hits.iter().map(|h| h.id.clone()).chain(["milestone:M2".to_string()]).collect();
        assert!(known.contains(&"milestone:M1".to_string()), "{known:?}");
        let mut next =
            Autopilot::new(ap.state().clone(), ms, DEFAULT_AGENT, Target::Milestone, None, 5000, &known).unwrap();
        let st = next.step(u64::MAX);
        assert!(st.reached, "{st:?}");
        assert_eq!(st.aim, vec!["milestone:M3".to_string()]);
        let mut actions = ap.actions().to_vec();
        actions.extend_from_slice(next.actions());
        assert!(matches!(actions[0].action, Action::Cheat { cheat: Cheat::Boost { .. } }));
        let rec = s_record(&c, 3, &actions, next.state());
        let (replayed, _) = rec.replay().unwrap();
        assert_eq!(replayed.fingerprint(), next.state().fingerprint(), "the autopilot's game replays exactly");
    }

    #[test]
    fn current_plays_until_the_quest_is_active() {
        let (_, ms, g) = fresh(5);
        // The medium player: the autopilot's targets are the test, not the player.
        let medium = crate::live::spec("medium", "none").unwrap();
        let target = Target::parse("current:qtrade").unwrap();
        let mut ap = Autopilot::new(g, ms, &medium, target, None, 50_000, &[]).unwrap();
        let st = ap.step(u64::MAX);
        assert!(st.reached, "{st:?}");
        assert_eq!(st.aim.len(), 4, "the four quests before Supply Line (Smelting, 288's P2): {:?}", st.aim);
        assert_eq!(hh_core::modules::events::active_quest(ap.state()).unwrap().id, "qtrade");
        assert_eq!(ap.state().boost, None, "no boost");
        assert!(Target::parse("current:qbig_launch").is_err(), "a side quest is no main quest");
    }

    /// The Epilogue is past anything a sim player reaches: it stops at a stall, long before
    /// the budget. (286: split from the test above, whose qtrade half takes 0.1 s; this
    /// half plays on until a stall. 547: greedy, which stalls in Act 1, not the medium player,
    /// which played ~9,000 ticks more first: the giving up is the test, not the player.)
    #[test]
    #[ignore = "slow lane: a player that stalls in Act 1, STALL ticks on (~2 s)"]
    fn current_gives_up_on_a_stall() {
        let (_, ms, g) = fresh(5);
        let target = Target::parse("current:qepilogue").unwrap();
        let mut ap = Autopilot::new(g, ms, "greedy", target, None, 1_000_000, &[]).unwrap();
        let st = ap.step(u64::MAX);
        assert!(!st.reached && st.gave_up, "{st:?}");
        assert!(st.hits.iter().any(|h| st.aim.contains(&h.id)), "an aimed step was met before the stall: {st:?}");
        assert!((STALL + 1..100_000).contains(&st.ticks_played), "{}", st.ticks_played);
    }

    #[test]
    #[ignore = "slow lane: a career on the autopilot through two falls, ~11,000 ticks (~9 s)"]
    fn a_fresh_career_on_the_autopilot_reaches_every_step() {
        let (c, ms, g) = fresh(2);
        let boost = Some(parse_boost(DEFAULT_BOOST).unwrap());
        // The budget only bounds a failing run: a passing one stops as soon as all it
        // asserts is settled (below, at the second fall).
        // Until 260 it played all of a 200,000-tick budget, ~3 min, though nothing it
        // checks moved after the second fall and no step was met after tick ~4,500.
        let mut ap = Autopilot::new(g, ms.clone(), DEFAULT_AGENT, Target::End, boost, 60_000, &[]).unwrap();
        // The calendar, tick by tick (216): nothing before the Telescope is done; then 2120 to the
        // arrival at 2200 (80 years), each retirement 8 years of it (358); every later
        // timeline's runs over the same years (598), Telescope or not.
        use hh_core::modules::projects::completed;
        use std::collections::BTreeMap;
        let r = hh_core::Rules::new(&c).unwrap();
        // Global projects the drivers fund after the first timeline (below): the later timelines in
        // which one of them stood complete at some tick. (Which one moves with every economy change:
        // the Blueprint Archive until 541, Artificial Cognition until 544, first met in timeline 1 since.)
        let later = ["artificial_cognition", "blueprint_archive", "foundation_grant"];
        struct Seen {
            prev: (Option<hh_core::state::Timeline>, u32),
            first: Option<u64>,
            retire_moves: u64,
            later_retires: u64,
            unbuilt_days: u64,
            funded: BTreeMap<&'static str, BTreeSet<u32>>,
        }
        let mut seen = Seen {
            prev: (ap.state().saga.timeline.clone(), ap.state().career.retirements),
            first: None,
            retire_moves: 0,
            later_retires: 0,
            unbuilt_days: 0,
            funded: BTreeMap::new(),
        };
        // Checked after every tick against the state after the one before (the player's
        // look between them included), as a loop of `step(1)` would, without a status a
        // tick; and once more at the end, for a look that reached the target untimed.
        let check = |seen: &mut Seen, g: &GameState| {
            let (was, retirements) = std::mem::replace(&mut seen.prev, (g.saga.timeline.clone(), g.career.retirements));
            if let Some(t) = g.saga.timeline.as_ref().filter(|t| t.number > 1) {
                for id in later {
                    if completed(g, id) {
                        seen.funded.entry(id).or_default().insert(t.number);
                    }
                }
            }
            if !g.career.completed_quests.contains("qdeep_space_telescope") && g.saga.ended == 0 {
                assert!(g.saga.timeline.is_none(), "no calendar before Deep Space Telescope is done");
            }
            if let Some(b) = &g.saga.timeline {
                if was.is_none() {
                    seen.first = r.view(g).saga.days_left;
                    println!("clock: tick {} discovery: swarm in {:?} days", g.tick, seen.first);
                }
                if was.as_ref().is_some_and(|a| a.number != b.number) {
                    // 0 when the swarm ended the last at the day's end; 1 when
                    // the vault was spent during the day (that day counts).
                    let day = b.day - hh_core::modules::timeline::first_day(&r);
                    assert!(day <= 1, "a new timeline's countdown starts on its first day: {day}");
                    println!(
                        "clock: tick {} timeline {} begins (day {}): swarm in {} days",
                        g.tick,
                        b.number,
                        b.day,
                        b.arrival - b.day
                    );
                }
            }
            if let (Some(a), Some(b)) = (&was, &g.saga.timeline) {
                let same = a.number == b.number && b.arrival == a.arrival && !g.saga.victory;
                if same {
                    let retired = u64::from(g.career.retirements - retirements);
                    // A gap stops on the arrival's eve (216). Its length is the engine's
                    // (`career::gap_len`): 8 years less the talents' cut, × Fringe row 5's.
                    let gap = hh_core::modules::career::gap_len(&r, g);
                    assert!(
                        b.day - a.day == 1 + retired * gap || (retired > 0 && b.day + 1 >= b.arrival),
                        "a day, and a gap ({gap} days) a retirement: {} -> {}",
                        a.day,
                        b.day
                    );
                    if retired > 0 {
                        let left = b.arrival.saturating_sub(b.day);
                        println!(
                            "clock: tick {} timeline {} retirement: swarm in {left} days ({:.1} years)",
                            g.tick,
                            b.number,
                            left as f64 / 365.0
                        );
                    }
                    seen.retire_moves += retired;
                    seen.later_retires += if b.number > 1 { retired } else { 0 };
                    if b.number > 1 && !completed(g, "deep_space_telescope") {
                        seen.unbuilt_days += 1;
                    }
                }
            }
        };
        // Every main-quest step before Busy Skies is met; Busy Skies and all after it are
        // not: the autopilot's fleets reach neither wave 1's strength (281) nor a win over
        // the arrival (232's placeholder sizes; the wall is the first step its fleet can't
        // reach, 258), so the career goes on in later timelines. Side steps missed are printed.
        let main: Vec<Step> = steps(&ms).into_iter().filter(|x| is_main(&x.id)).collect();
        let wall =
            main.iter().position(|x| x.id.starts_with("quest:qearths_armada")).expect("Busy Skies is a main step");
        // Played in chunks, stopping once everything asserted below holds: every main step
        // before the wall met, the clock's checks seen, two falls. Once timeline 2 has shown all
        // that is asked of a later one (a retirement, days with no Telescope, a project funded),
        // its countdown is jumped to the arrival's eve, and the second fall is played from there
        // (547: ~5,000 ticks more of the same runs before).
        // Until 346 a side step not yet met played on to the budget so the printed list
        // missed nothing a longer run meets; with side steps the autopilot never meets, every
        // run played all 60,000 ticks (~31 s), for a printout. The list is now "by the stop".
        let mut looked = false;
        let mut jumped = false;
        let st = loop {
            let st = ap.step_watched(200, |w, s| match w {
                Watched::Look => looked = true,
                Watched::AfterTick => {
                    looked = false;
                    check(&mut seen, &s.state);
                }
                Watched::BeforeTick => {}
            });
            let settled = seen.first.is_some()
                && seen.later_retires > 0
                && seen.unbuilt_days > 0
                && !seen.funded.is_empty()
                && ap.state().career.completed_quests.contains("qartificial_cognition")
                && main[..wall].iter().all(|x| !st.left.contains(&x.name));
            if (settled && ap.state().saga.ended >= 2) || st.reached || st.gave_up {
                break st;
            }
            if settled && !jumped {
                if std::mem::take(&mut looked) {
                    check(&mut seen, ap.state());
                }
                ap.s.apply(&Action::Cheat { cheat: Cheat::ToArrival }).unwrap();
                seen.prev = (ap.state().saga.timeline.clone(), ap.state().career.retirements);
                jumped = true;
            }
        };
        if looked {
            check(&mut seen, ap.state());
        }
        let Seen { first, retire_moves, unbuilt_days, funded, .. } = seen;
        println!("stopped: tick {} after {} ticks played (budget 60,000)", st.tick, st.ticks_played);
        assert!(
            first.is_some_and(|d| (29_000..=29_200).contains(&d)),
            "about 80 years at discovery (2120 to 2200): {first:?}"
        );
        assert!(retire_moves > 0, "retirements moved the countdown");
        println!("clock: {unbuilt_days} later-timeline ticks counted with no Telescope standing");
        assert!(unbuilt_days > 0, "a later timeline counts before its Telescope is rebuilt");
        let main_left: Vec<&str> = main.iter().filter(|x| st.left.contains(&x.name)).map(|x| x.name.as_str()).collect();
        let early: Vec<&str> =
            main[..wall].iter().filter(|x| st.left.contains(&x.name)).map(|x| x.name.as_str()).collect();
        let side_left: Vec<&str> = st.left.iter().map(String::as_str).filter(|n| !main_left.contains(n)).collect();
        println!(
            "side steps not reached by the stop: {}",
            if side_left.is_empty() { "none".to_string() } else { side_left.join("; ") }
        );
        assert!(early.is_empty(), "main-quest steps before Busy Skies left: {early:?}");
        assert!(!ap.state().saga.victory && !st.reached, "no ending: the battle is lost");
        assert!(ap.state().career.completed_quests.contains("qartificial_cognition"), "Artificial Cognition: met");
        // Each fall is a temporal reset; the drivers still fund global projects after it (084).
        assert!(ap.state().saga.ended >= 2, "falls: {}", ap.state().saga.ended);
        println!("funded in later timelines: {funded:?}");
        assert!(!funded.is_empty(), "none of {later:?} funded in a later timeline");
    }
}
