//! The game state: everything a saved game needs to reload to the same future.
//!
//! A game is a [`Career`] (what persists across retirements) and the current
//! [`Run`] (everything a retirement resets), plus the RNG streams. Every map is
//! ordered, so its JSON is stable; the seed and RNG positions are decimal strings
//! (too big for JavaScript numbers). Counts (buildings, days, ranks) are integers;
//! every quantity is an `Fx`.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::config::Config;
use crate::fx::Fx;
use crate::hash::{as_string, fnv1a64, hex};
use crate::rng::Stream;

mod program;
pub use program::*;

// Serde skip helpers live here, together (243 added a second `is_zero` 600 lines below the
// first). Most fields use the type's own (`BTreeMap::is_empty`, `Option::is_none`, `Not::not`).

/// A value at its type's default (a zero count): skipped when serializing.
fn is_zero<T: Default + PartialEq>(n: &T) -> bool {
    *n == T::default()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameState {
    #[serde(with = "as_string")]
    pub seed: u64,
    /// The resolved config this game plays under. Shared, never changed in
    /// play: the view and `Rules::apply` copy the state often, and a deep copy
    /// of the config was a third of each copy. Its JSON is the config's.
    pub config: Arc<Config>,
    /// Ticks elapsed over the whole career (1 tick = 1 in-game day). Records
    /// stamp actions with it; the run's own day count is `run.day`.
    pub tick: u64,
    pub career: Career,
    pub run: Run,
    /// One stream per declared purpose (`rng.rs`).
    pub rng: BTreeMap<String, Stream>,
    /// A cheat action has been applied (`cheat.rs`): the game is marked for
    /// good. Absent from the JSON while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cheated: bool,
    /// An accelerator (a boost, the autopilot, the cheat building or Complete all
    /// research: `cheat.rs`) has been used: a play log of this
    /// career is no human's honest pace (`hh-sim vs-human` refuses it).
    /// Absent from the JSON while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub accelerated: bool,
    /// The debug boost (`Cheat::Boost`), absent while never set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost: Option<crate::action::Boost>,
    /// Debug cost overrides (`Cheat::ProjectCosts`): a project's costs in place of its
    /// content row's, by project id. Absent from the JSON while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cost_overrides: BTreeMap<String, BTreeMap<String, Fx>>,
    /// The later acts (draft, docs/rules/timeline.md): what outlives a
    /// career. Absent from the JSON until the swarm is revealed.
    #[serde(default, skip_serializing_if = "Saga::is_default")]
    pub saga: Saga,
}

/// Draft (042): the timelines above the career. A timeline ends when the swarm
/// arrives and the mind is sent back: a hard reset of the career
/// (`timeline::end_timeline`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saga {
    /// The current timeline; `None` until the reveal (no calendar).
    pub timeline: Option<Timeline>,
    /// Earth Tech's settings and what the mind remembers of it (earth_tech.md): a
    /// fall keeps them; the timeline's own Earth Tech is `Timeline::earth_tech`.
    pub earth_tech: EarthTechCareer,
    /// Timelines ended so far, and the swarm repelled (false victories).
    pub ended: u32,
    pub repelled: u32,
    /// The swarm learned entanglement (after the first false victory).
    pub entangled: bool,
    /// The vault's stock (Act 4), by resource.
    pub vault: BTreeMap<String, Fx>,
    /// Resources kept across a retirement inside a super timeline.
    pub carry: BTreeMap<String, Fx>,
    /// The Meta panel's reset plan: program tab -> loadout slot.
    pub reset_plan: BTreeMap<u32, u32>,
    /// The ending was reached.
    pub victory: bool,
    /// Every finished timeline, oldest first (display: the Timeline view).
    pub history: Vec<TimelineEnd>,
}

impl Chronicle {
    pub fn is_empty(&self) -> bool {
        *self == Chronicle::default()
    }
}

impl Saga {
    pub fn is_default(&self) -> bool {
        *self == Saga::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    /// 1-based.
    pub number: u32,
    /// The calendar day: days since the first day of `timeline.start_year`
    /// (timeline 1 starts at `act2_year`'s, the discovery; each later one at
    /// day 0); each retirement's gap counts too.
    pub day: u64,
    /// The calendar day the swarm arrives.
    pub arrival: u64,
    /// The swarm's strength this timeline.
    pub strength: Fx,
    /// Earth Tech made this timeline: what was sent (funnel, Proving Grounds), not the
    /// tracks' passive growth.
    #[serde(alias = "science_made")]
    pub earth_tech_made: Fx,
    /// A super timeline (Act 4): vault spent, resources and projects survive retirements.
    pub super_timeline: bool,
    /// This timeline's Earth Tech: kept through retirements, wiped by a fall.
    pub earth_tech: EarthTechProgress,
    /// This timeline's scouts, intel and Earth's warships (225): wiped by a fall.
    pub swarm: Swarm,
    /// The battle at its arrival (232, arrival.md): its waves so far.
    #[serde(default)]
    pub battle: ArrivalBattle,
    /// Credits earned this timeline, counted from its start (timeline 1's: the reveal, so
    /// Act 1's runs are not in it; 234): the credit record's measure (timeline.md).
    #[serde(default)]
    pub credits_earned: Fx,
    /// Positive investment in each ideology axis this timeline, from its start (Fund
    /// pushes; what funding another axis takes is ignored): the investment
    /// record's measure (timeline.md). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub invested: BTreeMap<String, Fx>,
    /// What the Timeline view draws (243, display only).
    #[serde(default)]
    pub chronicle: Chronicle,
}

/// A timeline's battle at the arrival (232, the `arrival` module): one tick battle a wave,
/// the calendar running between them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArrivalBattle {
    /// The swarm has arrived: its waves are due or fought.
    pub begun: bool,
    /// The calendar day the next wave comes (none before the arrival, and once it's over).
    pub next: Option<u64>,
    /// Its last wave was won: the mothership destroyed (the timeline ends `won`).
    pub won: bool,
    /// Each wave fought, in order: what it started with and how it went (the view replays
    /// each from its start).
    pub fights: Vec<WaveFight>,
}

/// One arrival wave fought: a battle of that one wave, on calendar day `day`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveFight {
    /// 1-based, of the battle config's waves.
    pub wave: u32,
    pub day: u64,
    /// Everything that decides it: the fleet (each ship's hull), both sides' strengths,
    /// the intel's extra units, the seed.
    pub start: crate::battle::BattleStart,
    /// `won` (wiped out, or the mothership destroyed), `lost` (Earth's fleet wiped out) or
    /// `unfinished` (undecided at the battle's tick limit: Earth falls all the same).
    pub outcome: String,
    pub ships_left: u32,
    /// Battle ticks it took, and its result's fingerprint (the view's replay must agree).
    pub ticks: u64,
    pub fingerprint: String,
}

/// A place round Earth in the battle field's units, Earth at the origin (241: scouts and
/// warships move between points, no named sites).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: Fx,
    pub y: Fx,
}

/// One timeline's swarm scouts, its intel and Earth's warships (225, scouts.md). Places
/// are points round Earth (241); days are calendar days.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swarm {
    /// Rises with every scout alive each day; its rank strengthens the swarm against
    /// human ships.
    pub intel: Fx,
    /// Waves come so far, and the calendar day the next is due.
    pub waves: u32,
    pub next_wave: u64,
    /// Scouts come so far (the last one's number), destroyed and escaped.
    pub arrived: u32,
    pub destroyed: u32,
    pub escaped: u32,
    /// The scouts here now, in the order they came.
    pub scouts: Vec<Scout>,
    /// Scouts gone, in the order they went.
    pub gone: Vec<ScoutGone>,
    /// The calendar day Earth concern's bar, and with it warship production, started
    /// (timeline 1's first scout's; a later timeline's first day).
    #[serde(alias = "producing_since")]
    pub concern_since: Option<u64>,
    /// Earth concern (226): rises each day once its bar runs, up to `concern_max`, never
    /// falls; its fill scales Earth's warship output.
    pub concern: Fx,
    /// Ship points made and not yet drawn by a ship under construction (250: the bank a new
    /// keel is laid from).
    pub points: Fx,
    /// The warship production drew next (236), laid down once `points` cover its day's draw.
    pub next: Option<String>,
    /// Ships under construction (250), oldest keel first.
    #[serde(default)]
    pub building: Vec<Keel>,
    /// Earth's warships, in the order they joined (the fleet is cumulative).
    pub ships: Vec<Warship>,
}

/// A warship under construction (250, scouts.md *Production*): its type, the day its keel
/// was laid and the ship points it has drawn so far (it joins the fleet at its cost).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keel {
    pub kind: String,
    pub laid: u64,
    pub done: Fx,
}

/// A scout here now. It is at point `at` from day `land` (on its way from `from` since
/// `depart` before that) and darts to a new point on day `leave`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scout {
    pub number: u32,
    /// Its row in the battle config's enemies.
    pub kind: String,
    pub wave: u32,
    pub hull: Fx,
    pub max_hull: Fx,
    pub arrived: u64,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub leave: u64,
}

/// A scout gone: `destroyed` or `escaped` (teleported away), on calendar day `left`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoutGone {
    pub number: u32,
    pub kind: String,
    pub wave: u32,
    pub arrived: u64,
    pub left: u64,
    pub outcome: String,
}

/// One of Earth's warships: at point `at` from day `land` (on its way from `from` since
/// `depart` before that), after scout `target`; with none, home at Earth (the origin).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warship {
    /// Its row in the battle config's ships.
    pub kind: String,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub target: Option<u32>,
    /// Hull left (232): full when built; an arrival wave takes from it and the calendar
    /// mends it (arrival.md). Kept before Earth ship tech (250): a battle multiplies it by
    /// the tech's strength, so a later upgrade lifts ships already built.
    pub hull: Fx,
}

/// One timeline's Earth Tech (earth_tech.md): each track's points (they never
/// decay), and the upgrades reached with the calendar day each was (a "Pick one"
/// branch when its points came, each part picked when it was).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechProgress {
    pub tracks: BTreeMap<String, Fx>,
    pub reached: BTreeMap<String, u64>,
}

/// Earth Tech's settings and memory, kept through falls (earth_tech.md): the
/// funnel's percent of science income, the tracks ticked, each upgrade or part
/// first reached (the timeline's number), and the `forever` upgrades held.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechCareer {
    pub funnel: u32,
    pub ticked: BTreeSet<String>,
    pub seen: BTreeMap<String, u32>,
    pub kept: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineEnd {
    pub number: u32,
    /// The calendar day it ended on, and its year.
    pub days: u64,
    pub year: i64,
    #[serde(alias = "science_made")]
    pub earth_tech_made: Fx,
    pub strength: Fx,
    /// `fell` (the swarm won), `won` (232: the arrival's last wave beaten, the mothership
    /// destroyed), `super` (spent the vault), `victory`.
    pub outcome: String,
    /// Credits earned in all its runs (the timeline record's measure).
    pub credits_earned: Fx,
    /// Positive investment in each ideology axis over it (the record's measure).
    pub invested: BTreeMap<String, Fx>,
    /// The arrival's waves fought (232; a fall's last one lost, the view replays it),
    /// Earth's warships as they met the arrival (in the order they joined; at the end if no
    /// wave was fought), the swarm's intel rank and the strength it gives against human
    /// ships (225).
    pub battles: Vec<WaveFight>,
    pub fleet: Vec<String>,
    pub intel_rank: u32,
    pub swarm_strength: Fx,
    /// Its scouts, in the order they came: each gone one's outcome, `here` for those
    /// still here at its end.
    pub scouts: Vec<ScoutGone>,
    /// Insight held when it ended (the Insight record's measure, cortex.md).
    #[serde(default)]
    pub insight: Fx,
    /// Its runs, gaps, chart samples and milestones (243, display only).
    #[serde(default)]
    pub chronicle: Chronicle,
}

/// A moment on a timeline's run bar (243): a calendar day, or in timeline 1's Act 1 (no
/// calendar) a day of the career counted over its runs and gaps (`Chronicle::act1_days`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct When {
    pub day: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub act1: bool,
}

/// What the Timeline view draws of one timeline (243): display only, no rule reads it.
/// Kept through retirements; a timeline's end archives it in its `TimelineEnd`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chronicle {
    /// Timeline 1: Act 1's length in its own days (runs and gaps), set at the reveal.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub act1_days: u64,
    /// Every run, oldest first; the last is open (no `end`) while it plays.
    pub runs: Vec<RunMark>,
    /// The chart's samples, oldest first: one a calendar year, and one at each retirement
    /// and each run's start (so a gap's ends show).
    pub samples: Vec<Sample>,
    /// Milestones: an Earth Tech upgrade reached, a quest, a scout wave, a research, a
    /// project completed.
    pub pins: Vec<PinMark>,
}

/// One run on the bar (243).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunMark {
    /// The career's run number (from 1 in each timeline).
    pub run: u32,
    pub start: When,
    /// None while it plays.
    pub end: Option<When>,
    /// Its own days, credits earned, Helium-3 shipped and bests (filled when it ends).
    pub days: u64,
    pub credits: Fx,
    pub he3: Fx,
    pub shipments: u32,
    pub best_launch: Fx,
    pub peak_energy: Fx,
    pub buildings: u32,
    /// Why it ended: `retired`, `forced_retirement`, or the timeline's outcome (`fell`, ...).
    pub ended: Option<String>,
}

/// One point of the Timeline view's chart (243): calendar day, Earth Tech (every track's
/// points summed), Earth's fleet's worth (its ships' costs summed), credits earned this
/// timeline, and each ideology axis's score (empty inside a gap: no run).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub day: u64,
    pub earth_tech: Fx,
    pub fleet: Fx,
    pub credits: Fx,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ideology: BTreeMap<String, Fx>,
}

/// A milestone pin (243): its log kind (`earth_tech`, `quest`, `scouts`, `research`,
/// `project`) and id, and when.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinMark {
    pub at: When,
    pub kind: String,
    pub id: String,
}

/// Buildings of one type: owned, of which `active` run, `bonus` were granted
/// at run start by projects or achievements (they don't inflate the cost
/// curve) and `free` took no land (starting and bonus copies: selling one
/// refunds none). `unpaid`: of the active ones, how many the last building
/// pass left without their upkeep (`active − floor(active × fraction paid)`):
/// they don't give their effects (grants, stores, pads, speculator decay)
/// until a pass pays them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holding {
    pub owned: u32,
    pub active: u32,
    pub bonus: u32,
    pub free: u32,
    pub unpaid: u32,
}

impl Holding {
    /// `n` copies owned and active that took no land: a run's starting buildings
    /// or a scenario's.
    pub fn starting(n: u32) -> Holding {
        Holding { owned: n, active: n, bonus: 0, free: n, unpaid: 0 }
    }
}

/// A launch pad (one per Launch Pad owned, in purchase order).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    /// The good it carries; `None` is No cargo (a new pad's choice until
    /// the player picks one): Load skips it. A save from before No cargo
    /// holds a bare good, read as `Some`.
    pub good: Option<String>,
    pub paused: bool,
    pub cargo: Fx,
    /// Days until it can launch again.
    pub cooldown: u32,
}

/// One tradeable good's market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    /// This day's demand (set by the demand update each tick).
    pub demand: Fx,
    /// Noise frequency and lattice key, re-rolled each run.
    pub noise_freq: Fx,
    #[serde(with = "as_string")]
    pub noise_key: u64,
    pub speculators: Fx,
    /// The pool has been above zero this run (display).
    pub speculators_seen: bool,
    pub rival_pressure: Fx,
    pub saturation: Fx,
    pub promote: Fx,
    /// Shipment revenue since the last speculator burst (burst targeting).
    pub revenue: Fx,
}

/// An Overclock command's boost, live until `until_day`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overclock {
    pub target: String,
    pub bonus: Fx,
    pub until_day: u64,
}

/// Why a building ran short this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stall {
    /// Ran at partial capacity: an upkeep input was short.
    InputStarved,
    /// Every output was at its cap when its building stage began (it still produced).
    OutputCapped,
}

/// This run's running totals.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunStats {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    /// Most energy buildings made in one day.
    pub peak_energy: Fx,
    /// The most credits one launch paid this run.
    pub best_launch: Fx,
    /// Credits every launch paid this run, in all (trade).
    pub trade_credits: Fx,
    /// The most cargo one launch carried this run, by good.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub best_cargo: BTreeMap<String, Fx>,
    /// Cargo every launch carried this run, in all, by good (243: the run table's He-3).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shipped: BTreeMap<String, Fx>,
    /// Everything produced this run, by resource (before caps).
    pub produced: BTreeMap<String, Fx>,
}

/// The current day's flows, cleared at the start of each tick.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Today {
    /// What passed through [`GameState::produce`] / [`GameState::consume`]
    /// today, and nothing else: writers that call `add` directly (e.g. boredom
    /// growth and command boredom, Dream, land and sell refunds, pad switch returns,
    /// starting credits, event and timeline grants) are not here. Everything the tick did to a stock is the
    /// rate's snapshot (`programs::note_day_net`, `Run.day_net`).
    pub produced: BTreeMap<String, Fx>,
    pub consumed: BTreeMap<String, Fx>,
    /// Production lost to a cap at the end-of-tick clamp.
    pub overflow: BTreeMap<String, Fx>,
    /// Demand the day's tick left unmet, by resource: what buildings, program
    /// commands and projects wanted of an input they ran short of, less what
    /// they got (`economy::note_unmet`; the day's rate).
    pub unmet: BTreeMap<String, Fx>,
    pub stalls: BTreeMap<String, Stall>,
    /// What each program line did the last time a processor ran it today:
    /// program -> line -> outcome.
    pub lines: BTreeMap<u32, BTreeMap<u32, LineOutcome>>,
    /// Display only (a program tab's light): per program, the steps its
    /// processors took today and how they went.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub steps: BTreeMap<u32, StepTally>,
    /// Every flow by resource, then by source (display: the resource
    /// breakdown). Sources: `building:<id>`, `program:<n>` (0-based), `pads`
    /// (loading and switch returns), `launch`, `buy`, `sell`, `land`,
    /// `research`, `projects`, `growth` (boredom), `command:<id>` (a command's
    /// boredom, Dream's relief included), `cap` (overflow), `event` (quest and
    /// event grants), `cheat_building` (the debug building).
    /// Player actions after the day's tick count in it too.
    pub flows: BTreeMap<String, BTreeMap<String, Flow>>,
    /// Who ran short, by source (`building:<id>`, `program:<n>:<line>`): the
    /// input that limited it, the last time it ran today.
    pub shorts: BTreeMap<String, Short>,
}

/// A program's steps one day: taken, run in full (ran, done, or an `if`
/// read, not short of anything; a verb with nothing to act on is not), and
/// failed outright.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepTally {
    pub taken: u32,
    pub full: u32,
    pub failed: u32,
}

/// One source's share of a resource's flow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub produced: Fx,
    pub consumed: Fx,
}

/// A building or command that ran short: its scarcest input, what a full run
/// needed of it and what there was, and the fraction it ran at (0: not at all).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Short {
    pub resource: String,
    pub need: Fx,
    pub had: Fx,
    pub ran: Fx,
}

/// What a command did when a processor ran it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineOutcome {
    Ran,
    /// An output would pass its cap (held + output > cap): nothing paid, nothing made.
    Skipped,
    /// Locked, or short of its costs.
    Failed,
    /// An `if` whose condition held.
    True,
    /// An `if` whose condition didn't hold: its body was jumped.
    False,
    /// A body line jumped with its false `if` (and not run earlier today).
    Jumped,
    /// Nothing to do (a `build ... up to N` with N owned, a verb with nothing
    /// to act on): the step taken, nothing else.
    Done,
}

/// One line of the run's activity feed (the UI's Recent Activity): what
/// happened on which day. Kept to the events module's `activity_kept` newest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub day: u64,
    /// `shipment` (id: the good, quantity: cargo, amount: credits),
    /// `speculator_burst` (id: the good, amount: speculators added, quantity:
    /// speculators splashed onto the other goods in all),
    /// `rival_dump` (id: the rival), `adversary_arrived` / `adversary_left` /
    /// `adversary_driven_out` (id: the adversary, quantity: its count after), `event` (a one-off event),
    /// `cargo_lost` (id: the good, quantity: lost, amount: the pad's 1-based
    /// number: cargo a switch returned past the stockpile's cap), and the
    /// career log's kinds but the retirements ([`LogEntry::kind`]; `unlock`: a
    /// career first, id the flag it set).
    pub kind: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Fx>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<Fx>,
}

/// Everything a retirement resets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// Days into this run (the boredom curve reads it).
    pub day: u64,
    /// Every content resource, by id.
    pub resources: BTreeMap<String, Fx>,
    /// By content id; absent is none.
    pub buildings: BTreeMap<String, Holding>,
    /// Per building type, the total price paid (by resource) for the bought
    /// copies still owned: selling one refunds a share of the average
    /// (`economy::sell`). Not shown.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paid: BTreeMap<String, BTreeMap<String, Fx>>,
    pub land_bought: u32,
    pub programs: Vec<Program>,
    pub pads: Vec<Pad>,
    /// The tradeable goods in loading priority (Disrupt Speculators reads it).
    pub loading_priority: Vec<String>,
    pub markets: BTreeMap<String, Market>,
    /// Speculator bursts so far this run, and the day of the next.
    pub bursts: u32,
    pub next_burst_day: u64,
    /// Each rival's next dump day.
    pub rival_next: BTreeMap<String, u64>,
    pub overclocks: Vec<Overclock>,
    pub research: BTreeSet<String>,
    /// Ideology scores by axis.
    pub ideology: BTreeMap<String, Fx>,
    /// Project funding rates per day: project -> resource -> rate.
    pub project_rates: BTreeMap<String, BTreeMap<String, Fx>>,
    /// The last drain's take of each funded resource the stock couldn't fully
    /// cover (project -> resource -> take): the actual rate the Projects view
    /// and `days_to_done` show. A resource met in full has no entry.
    pub project_short: BTreeMap<String, BTreeMap<String, Fx>>,
    /// Events fired this run, each with the run day it fired on (display only:
    /// Story's order; rules read only which fired).
    pub events: BTreeMap<String, u64>,
    /// Unlocked by event effects this run (re-applied from seen events at start).
    pub enabled_buildings: BTreeSet<String>,
    pub enabled_panels: BTreeSet<String>,
    pub enabled_projects: BTreeSet<String>,
    /// 1-based boredom phase.
    pub boredom_phase: u32,
    /// This run's boredom by source (the flow sources, signed: what it added
    /// less what it took), summing to the run's boredom (display only: the
    /// Stats view's Boredom section).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boredom_sources: BTreeMap<String, Fx>,
    pub stats: RunStats,
    pub today: Today,
    /// Each day's `today.flows` folded into a rolling average over the
    /// economy's `flow_average_days` (display only: no rule reads it).
    pub flow_average: BTreeMap<String, BTreeMap<String, Flow>>,
    /// Days folded into `flow_average` this run, at most `flow_average_days`
    /// (`economy::fold_flow_average`; display only).
    pub flow_days: u64,
    /// Per resource, the last full day's rate (`programs::note_day_net`):
    /// what its tick did to the stock before the cap's cut, less the demand it
    /// left unmet. On the view's next day, the Resources panel's per-day
    /// number.
    pub day_net: BTreeMap<String, Fx>,
    /// The run's activity feed, oldest first (display only: no rule reads it).
    pub activity: Vec<Activity>,
    /// A program's `retire` ran today: the run retires at the day's end.
    pub retire_asked: bool,
    /// The run's day of its last purchase of a building, land or research, by
    /// hand or by a program line (the `days_since_purchase` reading). Absent
    /// until the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_purchase: Option<u64>,
    /// The run's day of the player's last order (any action but a cheat; the
    /// `quiet_days` condition, draft). Absent until the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_order: Option<u64>,
    /// Cheat buildings bought this run (`Cheat::CheatBuilding`, `cheat.rs`);
    /// absent from the JSON while none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cheat_buildings: u32,
    /// Start-of-run Cortex talents paid this run: talent -> ranks paid (cortex.md: at
    /// most once a run). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cortex_paid: BTreeMap<String, u32>,
}

/// One scope's projects: progress toward the next completion, and how many
/// times each completed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectBook {
    /// project -> resource -> paid toward the next completion.
    pub progress: BTreeMap<String, BTreeMap<String, Fx>>,
    /// project -> completions (absent: none).
    pub completions: BTreeMap<String, u32>,
}

/// Career-wide totals over every finished run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lifetime {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub days: u64,
    pub buildings_built: u32,
    pub research_completed: u32,
    /// Launch pay (`RunStats::trade_credits`) over every finished run.
    #[serde(default)]
    pub trade_credits: Fx,
}

/// A milestone, for the log the simulator and UI read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogEntry {
    pub tick: u64,
    pub run: u32,
    pub day: u64,
    /// `quest`, `achievement`, `project`, `research`, `unlock`, `retired`,
    /// `forced_retirement`, and the timeline's: `timeline` (id `timeline_N`),
    /// `victory` (`swarm_overloaded`), `swarm_repelled` (`false_victory`),
    /// `timeline_end` (the outcome) and `earth_tech` (the tech's id); the swarm's
    /// `scouts` (`wave_W_N`, `escaped_N`, `destroyed_N`) and the arrival's `battle`
    /// (`arrived`, `won_W`, `lost_W`).
    pub kind: String,
    pub id: String,
}

/// One adversary's state (attention.md): its pressure (Attention) and how many of
/// its entities (speculators, rival crews) are here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adversary {
    pub pressure: Fx,
    pub count: u32,
}

/// Everything that persists across retirements.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Career {
    pub run_number: u32,
    pub retirements: u32,
    pub lifetime: Lifetime,
    pub best_run_days: u64,
    pub best_run_credits: Fx,
    pub best_run_shipments: u32,
    pub max_ideology_ranks: BTreeMap<String, i64>,
    pub max_ideology_scores: BTreeMap<String, Fx>,
    /// Most energy buildings made in one day in any finished run (folded in at
    /// retirement, so the Buy Power bonus holds still within a run).
    pub peak_power: Fx,
    pub flags: BTreeSet<String>,
    pub researched: BTreeSet<String>,
    pub owned_buildings: BTreeSet<String>,
    pub used_commands: BTreeSet<String>,
    pub seen_events: BTreeSet<String>,
    pub completed_quests: BTreeSet<String>,
    /// Chain quests that have become active (their `on_start` applied once).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub started_quests: BTreeSet<String>,
    /// `quest:sub_objective`, latched.
    pub completed_sub_objectives: BTreeSet<String>,
    /// `timeline`-scoped projects' progress and completions (a timeline's end
    /// clears them, unless a super timeline follows).
    pub projects: ProjectBook,
    /// `forever`-scoped projects': kept through every timeline end.
    pub forever_projects: ProjectBook,
    pub achievements: BTreeSet<String>,
    pub log: Vec<LogEntry>,
    /// The last finished run, as it stood when it retired (display: the UI's
    /// retirement summary). No rule reads it.
    pub last_run: Option<LastRun>,
    /// Saved programs (the loadout library), kept across retirements; at most
    /// `library_slots`. Loading one is how a program comes back in a new run.
    pub library: Vec<Loadout>,
    /// Each adversary's pressure and entity count (attention.md, draft): kept
    /// across retirements, the pressure decaying through the gap.
    pub adversaries: BTreeMap<String, Adversary>,
    /// Ideology scores carried into the next run: a retirement keeps them,
    /// decayed through the gap (career.md).
    pub ideology: BTreeMap<String, Fx>,
    /// Days spent in retirement gaps over the career (unseen in Act 1).
    pub gap_days: u64,
    /// The state knows career-flag research (Programming): true in every new
    /// state, absent (read false) in a save from before it, which loading
    /// brings up to date (`research::grant_past_flags`).
    #[serde(default = "FlagResearch::before")]
    pub flag_research: FlagResearch,
    /// The Cortex's active setup (cortex.md): the talents working now. Kept across
    /// retirements, wiped by a fall. Absent while empty.
    #[serde(default, skip_serializing_if = "CortexSetup::is_empty")]
    pub cortex: CortexSetup,
    /// Act 1's runs and milestones before the calendar (243, display only): timeline 1's
    /// chronicle takes them at the reveal. Absent while empty.
    #[serde(default, skip_serializing_if = "Chronicle::is_empty")]
    pub act1: Chronicle,
    /// The build queued for the next retirement (Matt, Dec 3; 224): removals stay active
    /// until then, additions with no point free now wait for it. Absent while none is
    /// queued (it equals the active setup).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_plan: Option<CortexSetup>,
    /// The queued build came from a respec or a loaded setup: it waits whole for the
    /// retirement (nothing in it starts early: `cortex::promote`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cortex_plan_waits: bool,
}

/// A Cortex setup: each node's ranks, each owned split socket's picked part, the Grand
/// Theorems learned. The career's, and a loadout's saved one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CortexSetup {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ranks: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub picks: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub theorems: BTreeSet<String>,
}

impl CortexSetup {
    pub fn is_empty(&self) -> bool {
        *self == CortexSetup::default()
    }
}

/// Whether a state was made with career-flag research in the game: `Default`
/// (a new state) is true; a save without the field reads false.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FlagResearch(pub bool);

impl Default for FlagResearch {
    fn default() -> FlagResearch {
        FlagResearch(true)
    }
}

impl FlagResearch {
    fn before() -> FlagResearch {
        FlagResearch(false)
    }
}

/// A saved program: a display name (not an id; duplicates are fine) and its lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loadout {
    pub name: String,
    pub entries: Vec<Entry>,
    /// A saved Cortex setup (`save_cortex`), absent until one is saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex: Option<CortexSetup>,
}

/// A finished run's summary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastRun {
    pub run: u32,
    pub days: u64,
    pub forced: bool,
    pub stats: RunStats,
    /// Each axis's rank when it ended.
    pub ideology_ranks: BTreeMap<String, i64>,
}

/// Ids renamed since saves were made, old to new: a save holding an old one
/// (a resource key, a completed quest) loads under the new. "Earth science"
/// became Earth Tech (Matt, Nov 30); its quest's rename went with the quest
/// (216 removed it).
const RENAMED_IDS: &[(&str, &str)] = &[("earth_science", "earth_tech_points")];

/// Renames every object key and string value equal to an old id in `RENAMED_IDS`.
fn rename_ids(v: &mut serde_json::Value) {
    let new = |s: &str| RENAMED_IDS.iter().find(|(old, _)| *old == s).map(|(_, new)| new.to_string());
    match v {
        serde_json::Value::String(s) => {
            if let Some(n) = new(s) {
                *s = n;
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(rename_ids),
        serde_json::Value::Object(o) => {
            let entries = std::mem::take(o);
            for (k, mut x) in entries {
                rename_ids(&mut x);
                o.insert(new(&k).unwrap_or(k), x);
            }
        }
        _ => {}
    }
}

impl GameState {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("state serializes")
    }

    pub fn from_json(json: &str) -> Result<GameState, String> {
        let bad = |e: serde_json::Error| format!("bad state JSON: {e}");
        let mut g: GameState = if RENAMED_IDS.iter().any(|(old, _)| json.contains(old)) {
            let mut v: serde_json::Value = serde_json::from_str(json).map_err(bad)?;
            rename_ids(&mut v);
            serde_json::from_value(v).map_err(bad)?
        } else {
            serde_json::from_str(json).map_err(bad)?
        };
        crate::modules::research::grant_past_flags(&mut g);
        Ok(g)
    }

    /// FNV-1a of the JSON form less the config, as 16 hex digits: equal
    /// fingerprints, equal play (the replay and native = wasm checks). The
    /// config is pinned apart (`Config::hash`, the golden's config hash), so
    /// a config key that changes no play moves no fingerprint.
    pub fn fingerprint(&self) -> String {
        let mut v = serde_json::to_value(self).expect("state serializes");
        v.as_object_mut().expect("state is an object").remove("config");
        hex(fnv1a64(v.to_string().as_bytes()))
    }

    pub fn amount(&self, resource: &str) -> Fx {
        self.run.resources.get(resource).copied().unwrap_or(Fx::ZERO)
    }

    pub fn owned(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.owned)
    }

    pub fn active(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.active)
    }

    /// Active copies whose upkeep the last building pass paid: the count a
    /// building's effects (not its production, which the pass scales) come from.
    pub fn working(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.active.saturating_sub(h.unpaid))
    }

    pub fn stream(&mut self, purpose: &str) -> &mut Stream {
        self.rng
            .get_mut(purpose)
            .unwrap_or_else(|| panic!("rng purpose {purpose:?} not declared by any module"))
    }

    /// Adds to a resource (`Fx` saturates rather than overflow in a very long game).
    pub(crate) fn add(&mut self, resource: &str, v: Fx) {
        let a = self.run.resources.entry(resource.to_string()).or_insert(Fx::ZERO);
        *a = a.saturating_add(v);
    }

    /// Counts a flow in today's breakdown under `source` (display only).
    pub(crate) fn track(&mut self, source: &str, resource: &str, produced: Fx, consumed: Fx) {
        if produced == Fx::ZERO && consumed == Fx::ZERO {
            return;
        }
        let flows = &mut self.run.today.flows;
        if !flows.contains_key(resource) {
            flows.insert(resource.to_string(), BTreeMap::new());
        }
        let by = flows.get_mut(resource).expect("inserted");
        if !by.contains_key(source) {
            by.insert(source.to_string(), Flow::default());
        }
        let f = by.get_mut(source).expect("inserted");
        f.produced = f.produced.saturating_add(produced);
        f.consumed = f.consumed.saturating_add(consumed);
        if resource == crate::modules::economy::BOREDOM {
            let t = self.run.boredom_sources.entry(source.to_string()).or_insert(Fx::ZERO);
            *t = t.saturating_add(produced).saturating_add(-consumed);
        }
    }

    /// Adds production: the resource, today's flow (by source) and the run's total.
    /// Every resource made passes here, so the debug boost applies here alone.
    /// Call `attention::produce`, not this: credits made here directly skip the
    /// speculators' pressure (162).
    pub(crate) fn produce(&mut self, source: &str, resource: &str, v: Fx) {
        let v = crate::cheat::boosted(self, resource, v);
        self.produce_unboosted(source, resource, v);
    }

    /// [`produce`](Self::produce) without the debug boost (the cheat building's
    /// flat amount).
    pub(crate) fn produce_unboosted(&mut self, source: &str, resource: &str, v: Fx) {
        if v <= Fx::ZERO {
            return;
        }
        self.track(source, resource, v, Fx::ZERO);
        self.add(resource, v);
        let t = self.run.today.produced.entry(resource.to_string()).or_insert(Fx::ZERO);
        *t = t.saturating_add(v);
        let s = self.run.stats.produced.entry(resource.to_string()).or_insert(Fx::ZERO);
        *s = s.saturating_add(v);
        if resource == crate::modules::economy::CREDITS {
            self.run.stats.credits_earned = self.run.stats.credits_earned.saturating_add(v);
            if let Some(t) = self.saga.timeline.as_mut() {
                t.credits_earned = t.credits_earned.saturating_add(v);
            }
        }
    }

    /// Takes a resource (it may dip a hair below zero within the upkeep
    /// tolerance; the end-of-tick clamp lifts it) and counts today's use.
    pub(crate) fn consume(&mut self, source: &str, resource: &str, v: Fx) {
        if v <= Fx::ZERO {
            return;
        }
        self.track(source, resource, Fx::ZERO, v);
        let a = self.run.resources.entry(resource.to_string()).or_insert(Fx::ZERO);
        *a -= v;
        let t = self.run.today.consumed.entry(resource.to_string()).or_insert(Fx::ZERO);
        *t = t.saturating_add(v);
    }

    /// Adds a milestone to the career log (and, but for retirements, which
    /// start a fresh run, to the run's activity feed).
    pub(crate) fn note(&mut self, kind: &str, id: &str) {
        let e = LogEntry {
            tick: self.tick,
            run: self.career.run_number,
            day: self.run.day,
            kind: kind.to_string(),
            id: id.to_string(),
        };
        self.career.log.push(e);
        crate::chronicle::note(self, kind, id);
        if !matches!(kind, "retired" | "forced_retirement") {
            self.activity(kind, id, None, None);
        }
    }

    /// Adds a line to the run's activity feed (the events module trims it).
    pub(crate) fn activity(&mut self, kind: &str, id: &str, amount: Option<Fx>, quantity: Option<Fx>) {
        self.run.activity.push(Activity {
            day: self.run.day,
            kind: kind.to_string(),
            id: id.to_string(),
            amount,
            quantity,
        });
    }
}
