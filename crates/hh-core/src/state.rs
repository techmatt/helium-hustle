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
mod saga;
pub use program::*;
pub use saga::*;

// The serde skip helper for a field at its type's default; keep it the one copy. Other fields
// use the type's own (`BTreeMap::is_empty`, `Option::is_none`, `Not::not`).

/// A value at its type's default (a zero count, an empty record): skipped when serializing.
pub fn is_default<T: Default + PartialEq>(n: &T) -> bool {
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
    #[serde(default, skip_serializing_if = "is_default")]
    pub saga: Saga,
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
    /// (306) Active copies ATLAS's Lunar fracking holds off now (at most `active`): they
    /// neither run nor count as active. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fracked: u32,
}

impl Holding {
    /// `n` copies owned and active that took no land: a run's starting buildings
    /// or a scenario's.
    pub fn starting(n: u32) -> Holding {
        Holding { owned: n, active: n, bonus: 0, free: n, unpaid: 0, fracked: 0 }
    }

    /// Copies running: switched on, less those ATLAS's Lunar fracking holds off (306).
    pub fn running(&self) -> u32 {
        self.active.saturating_sub(self.fracked)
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
    /// Days it is still returning from its last launch (403): above 0 it neither loads nor
    /// launches (`shipments::returning`).
    pub cooldown: u32,
}

/// The Mass Driver (271): one launcher however many segments, carrying one good.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Driver {
    /// The good it carries; `None` until the player picks one.
    pub good: Option<String>,
    pub cargo: Fx,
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
    pub saturation: Fx,
    pub promote: Fx,
    /// Shipment revenue since the last speculator burst (burst targeting).
    pub revenue: Fx,
    /// (310) This day's demand with no speculators: no take, Promote unweakened and within
    /// its lift alone. A read (what speculators cost a launch), never a rule's input.
    #[serde(default)]
    pub clean: Fx,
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

/// `map[key]`, put in at its default first if missing: `entry(key.to_string())` without
/// copying the key when it is already there (305: most days' flows, totals and stocks are).
pub(crate) fn slot<'m, V: Default>(map: &'m mut BTreeMap<String, V>, key: &str) -> &'m mut V {
    if !map.contains_key(key) {
        map.insert(key.to_string(), V::default());
    }
    map.get_mut(key).expect("just put in")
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
    /// (310) Credits speculators took from this run's launches: each launch's pay at its
    /// good's demand with no speculators (`Market::clean`) less what it paid. A read only.
    #[serde(default)]
    pub speculator_take: Fx,
    /// (310) Promote commands run this run (a read: what Promote cost).
    #[serde(default)]
    pub promotes: u32,
    /// (310) Credits each command made this run, by command id: their sum fades every
    /// command's credits (`programs::interpreter::sales_factor`).
    #[serde(default)]
    pub command_credits: BTreeMap<String, Fx>,
    /// The most cargo one launch carried this run, by good.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub best_cargo: BTreeMap<String, Fx>,
    /// Cargo every launch carried this run, in all, by good (243: the run table's He-3).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shipped: BTreeMap<String, Fx>,
    /// Everything produced this run, by resource (before caps).
    pub produced: BTreeMap<String, Fx>,
    /// Boredom Dream relieved this run (282: an achievement's count). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dream_relief: Fx,
    /// Cargo the Mass Driver launched this run (282). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub driver_cargo: Fx,
    /// (321) Insight paid to ATLAS this run. Absent while 0. Generous Neighbor counts the
    /// timeline's (`Timeline::atlas_paid`) since 377; `atlas::pay` still adds to this one, which
    /// no rule reads.
    #[serde(default, skip_serializing_if = "is_default")]
    pub atlas_paid: Fx,
    /// (321) The run-year so far (days 1-365, 366-730, ...): credits launches paid in it and
    /// credits speculators took from them, cleared as each run-year ends (an achievement's
    /// count). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub year_pay: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub year_take: Fx,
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
    /// Cargo launched today by good, pads and the Mass Driver (282: an achievement's count;
    /// a launch between days counts toward the day just played).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shipped: BTreeMap<String, Fx>,
    /// What a cap threw away today: the day's production past it and boredom past its cap
    /// (the end-of-tick clamp), and sell refunds past it (`add_upto`).
    pub overflow: BTreeMap<String, Fx>,
    /// Demand the day's tick left unmet, by resource: what buildings, program
    /// commands and projects wanted of an input they ran short of, less what
    /// they got (`economy::note_unmet`; the day's rate).
    pub unmet: BTreeMap<String, Fx>,
    pub stalls: BTreeMap<String, Stall>,
    /// What each program line did the last time a processor ran it today:
    /// program -> line -> outcome.
    pub lines: BTreeMap<u32, BTreeMap<u32, LineOutcome>>,
    /// (416) The `break` lines a pointer passed today (`LinesPassed`): display only, never
    /// saved, equal to any other, so play, saves and fingerprints never see it.
    #[serde(skip)]
    pub breaks: LinesPassed,
    /// (416) The locked `load` lines a pointer passed today (a locked line has no outcome in
    /// `lines`; its 413 result is failed), each with its lock's reason, as `breaks`: display
    /// only, never saved.
    #[serde(skip)]
    pub locked_loads: LinesPassed<(u32, u32, Option<String>)>,
    /// (441) The `load` lines held back today by the unsaved edits of the tab they name (their
    /// outcome is done), each with that tab, as `breaks`: display only, never saved.
    #[serde(skip)]
    pub held_loads: LinesPassed<(u32, u32, u32)>,
    /// (446) The `load` lines that ran and failed today, each with why, as `breaks`: noted as
    /// they fail, since a later line may load over their tab the same day.
    #[serde(skip)]
    pub failed_loads: LinesPassed<(u32, u32, Option<String>)>,
    /// (446) The `set speed` lines that ran today, each with its speed, as `failed_loads`.
    #[serde(skip)]
    pub speeds: LinesPassed<(u32, u32, u32)>,
    /// (446) The programs loaded over today after a line of theirs was noted in `breaks`,
    /// `locked_loads`, `held_loads` or `failed_loads`: the line's number names another line now.
    #[serde(skip)]
    pub replaced: LinesPassed<u32>,
    /// Display only (a program tab's light): per program, the runs its
    /// processors made today (one line a day, a run per processor) and how they went.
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

/// A program's runs one day (430: its line runs once per running processor; an `if`, `while`
/// or `until done:` check counts once): taken, run in full (ran, done, or an `if`
/// read, not short of anything; a verb with nothing to act on is not), and
/// failed outright.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepTally {
    pub taken: u32,
    pub full: u32,
    pub failed: u32,
    /// (311) The last `while` line whose body went round again today (display: the
    /// tab's light shows it is looping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub looped: Option<u32>,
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
    /// to act on): the day taken, nothing else (later runs that day stop; 417: a `buy`
    /// found full is done too, and its runs go on).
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
    /// ATLAS's `atlas_met` (he noticed the player, each timeline: amount, the land owned;
    /// the first in a career brings his story card), `atlas_land_rush`
    /// (amount: the price added, quantity: his extra in all), `atlas_grid_disruption`
    /// (amount: the drain's share added, quantity: its share in all), `atlas_lunar_fracking`
    /// (id: the building, amount: its days, quantity: copies), `adversary_arrived` /
    /// `adversary_left` (id: the adversary, quantity: its count after), `event` (a one-off event),
    /// and the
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
    /// (328) The program variables' current values, shared by every tab: each run starts
    /// from the career's initial values (`Career.variables`); a `SET` line changes them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, Fx>,
    pub pads: Vec<Pad>,
    /// The Mass Driver's good and cargo (271; a run's, like the pads).
    #[serde(default, skip_serializing_if = "is_default")]
    pub driver: Driver,
    /// The tradeable goods in loading priority.
    pub loading_priority: Vec<String>,
    pub markets: BTreeMap<String, Market>,
    /// Speculator bursts so far this run.
    pub bursts: u32,
    /// The burst countdown (306): countdown days run since the last burst (or the run's
    /// start), and the countdown days the next takes.
    pub burst_charge: Fx,
    pub burst_interval: u64,
    pub overclocks: Vec<Overclock>,
    pub research: BTreeSet<String>,
    /// Ideology scores by axis.
    pub ideology: BTreeMap<String, Fx>,
    /// (423) What this run's Fund commands did to each score, by source: axis -> the axis
    /// funded -> the score added (its own funding) or taken (another's, negative). Display
    /// only (the Ideologies panel's columns): no rule reads it. Saved, so a reload keeps the
    /// run's split, and left out of [`GameState::fingerprint`]. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ideology_moves: BTreeMap<String, BTreeMap<String, Fx>>,
    /// Project funding rates per day: project -> resource -> rate.
    pub project_rates: BTreeMap<String, BTreeMap<String, Fx>>,
    /// The last drain's take of each funded resource the stock couldn't fully
    /// cover (project -> resource -> take): the actual rate the Projects view
    /// and `days_to_done` show. A resource met in full has no entry.
    pub project_short: BTreeMap<String, BTreeMap<String, Fx>>,
    /// (299) The last day's excess production each project took (project -> resource ->
    /// take; `projects::fund_excess`): the card's "from excess" line and part of its rate.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_excess: BTreeMap<String, BTreeMap<String, Fx>>,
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
    /// The key of the run's last purchase day, which the removed Days since a purchase
    /// reading read (431): read from an older save so it still loads, dropped on load
    /// (`GameState::from_json`), never set or written.
    #[serde(default, skip_serializing)]
    pub last_purchase: Option<u64>,
    /// The run's day of the player's last order (any action but a cheat; the
    /// `quiet_days` condition, draft). Absent until the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_order: Option<u64>,
    /// Cheat buildings bought this run (`Cheat::CheatBuilding`, `cheat.rs`);
    /// absent from the JSON while none.
    #[serde(default, skip_serializing_if = "is_default")]
    pub cheat_buildings: u32,
    /// Sandbox is on (`Cheat::Sandbox`, `cheat.rs`): boredom and the calendar are
    /// frozen and nothing counts toward records. Absent while off.
    #[serde(default, skip_serializing_if = "is_default")]
    pub sandbox: bool,
    /// Days this run played in Sandbox: boredom's clock leaves them out
    /// (`boredom::clock`), and a run with any sets no career best. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub sandbox_days: u64,
    /// Start-of-run Cortex talents paid this run: talent -> ranks paid (cortex.md: at
    /// most once a run). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cortex_paid: BTreeMap<String, u32>,
    /// The run's programs changed after its first day, or a building, research or land was
    /// bought by hand (282: the fixed program challenge, `achievements::program_fixed`).
    /// Absent while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub program_touched: bool,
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
    /// `quest`, `achievement`, `achievement_row`, `project`, `research`, `unlock`, the
    /// endings (`career::Ending`: `retired`, `forced_retirement`, `act1_end`), and the
    /// timeline's: `timeline` (id `timeline_N`), `victory` (`swarm_overloaded`),
    /// `swarm_repelled` (`false_victory`), `timeline_end` (the outcome), `earth_tech` (the
    /// tech's id), `wave_achievement`, `warships` (`launched_<type>`); the swarm's `scouts`
    /// (`wave_W_N`, `escaped_N`, `destroyed_N`, `cleared_W`) and the arrival's `battle`
    /// (`arrived`, `won_W`, `lost_W`).
    pub kind: String,
    pub id: String,
}

/// One adversary's state (attention.md): its Attention and how many of
/// its entities (speculators) are here (ATLAS: none, his own state is [`Atlas`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adversary {
    pub attention: Fx,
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
    /// (299) Chain quests completed silently by a later quest's skip (`events::skip_to`): their
    /// rewards given, no popup or scene. Display only.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub skipped_quests: BTreeSet<String>,
    /// (299) The player turned "Send excess production to projects" off (on by default; kept
    /// through retirements and falls).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excess_off: bool,
    /// `quest:sub_objective`, latched.
    pub completed_sub_objectives: BTreeSet<String>,
    /// `timeline`-scoped projects' progress and completions (a timeline's end
    /// clears them, unless a super timeline follows).
    pub projects: ProjectBook,
    /// `forever`-scoped projects': kept through every timeline end.
    pub forever_projects: ProjectBook,
    /// Achievement entries earned (282's grid; ids no longer in the content, from an older
    /// save, count for nothing).
    pub achievements: BTreeSet<String>,
    /// Research flagged to complete on its own once science permits (282: the grid's
    /// auto-research reward). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub auto_research: BTreeSet<String>,
    /// Shared, copied only when changed (305).
    pub log: Arc<Vec<LogEntry>>,
    /// The last finished run, as it stood when it retired (display: the UI's
    /// retirement summary). No rule reads it.
    pub last_run: Option<LastRun>,
    /// Saved programs (the loadout library), kept across retirements, as many as the player
    /// saves (360). Loading one is how a program comes back in a new run.
    pub library: Vec<Loadout>,
    /// (360) Saved Cortex talent setups (the Cortex's Talents library), apart from the
    /// programs: kept across retirements and falls, as many as the player saves. Absent
    /// while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub talents: Vec<TalentSetup>,
    /// (328) The program variables' initial values, by name: one table for every tab,
    /// kept across retirements and timelines (the Variables panel's; docs/rules/programs-variables.md).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, Fx>,
    /// The startup program (293, Bootstrap): the library slot that loads into the first
    /// tab at every run's start. Kept across retirements and timelines; absent while none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup: Option<u32>,
    /// Each adversary's Attention and entity count (attention.md, draft): kept
    /// across retirements, the Attention decaying through the gap.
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
    #[serde(default, skip_serializing_if = "is_default")]
    pub cortex: CortexSetup,
    /// Act 1's runs and milestones before the calendar (243, display only): timeline 1's
    /// chronicle takes them at the reveal. Absent while empty.
    #[serde(default, skip_serializing_if = "is_default")]
    pub act1: Chronicle,
    /// The build queued for the next retirement (Matt, Dec 3; 224): removals stay active
    /// until then, additions with no point free now wait for it. Absent while none is
    /// queued (it equals the active setup).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_plan: Option<CortexSetup>,
    /// The queued build came from a respec: it waits whole for the
    /// retirement (nothing in it starts early: `cortex::promote`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cortex_plan_waits: bool,
    /// A loaded talent setup's ordered list (290, `load_talents`): each new talent point or Axiom
    /// goes to its first entry that can be taken (`cortex::fill`). Kept across retirements,
    /// cleared by a fall or a respec; absent while the player places points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_auto: Option<Vec<String>>,
    /// (376) A Cortex draft is open: Cortex edits made while the game is paused (an action's
    /// `draft`) change only the build and work nothing until the next day played commits
    /// them (`cortex::commit_draft`). Holds the build as it stood when the draft opened, so
    /// the view can mark the draft's changes. Absent while no draft is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_draft: Option<CortexSetup>,
    /// (376) Everything unlocked at any point this career: the Programs editor lists these
    /// (`career::note_unlocked`). Kept through retirements and falls. Display only: no rule
    /// reads it.
    #[serde(default, skip_serializing_if = "is_default")]
    pub unlocked: Unlocked,
    /// ATLAS, Act 2's rival AI (306, attention.md): his countdown, next action, effects and
    /// the player's Insight rate. Kept across retirements, cleared by a fall. Absent while
    /// untouched.
    #[serde(default, skip_serializing_if = "is_default")]
    pub atlas: Atlas,
}

/// (376) What has been unlocked at any point this career, by kind (content ids), noted each
/// day and at each retirement (`career::note_unlocked`): the Programs editor's option lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unlocked {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub buildings: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub commands: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub research: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub projects: BTreeSet<String>,
    /// Earth Tech tracks.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tracks: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub resources: BTreeSet<String>,
}

/// ATLAS's state (306, 307, docs/rules/atlas.md).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlas {
    /// Countdown days run since his last action, and the countdown days his next takes
    /// (both rolled afresh when an action lands).
    pub charge: Fx,
    pub interval: u64,
    /// His next action, rolled when the last landed; absent before his countdown starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<AtlasMove>,
    /// His actions landed this timeline.
    pub acted: u32,
    /// Land rush's extra on the land price, in credits (fading).
    pub land_rush: Fx,
    /// Grid disruption's drain: the share of each day's energy output taken (307, 377; fading).
    pub grid_drain: Fx,
    /// Lunar fracking's holds, each running down.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fracks: Vec<Frack>,
    /// The last land price paid in Act 2 (Land rush's size); 0 before any.
    pub last_land_price: Fx,
    /// The player's daily Insight rate to him; absent: the ask (the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Fx>,
    /// Today's ask.
    pub ask: Fx,
    /// The open appeasement account (settled once paid up or it has run
    /// `atlas_backlog_days`): the Insight paid, the asks and the player's rates summed over
    /// its days, and its days.
    pub paid: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub asked: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub due: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub days: u32,
    /// The last settled account with anything asked or paid (display: the card, the trace).
    pub settled: AtlasDay,
    /// Every settled account this timeline summed: asked, paid; the calm the last set (display).
    #[serde(default, skip_serializing_if = "is_default")]
    pub tally: AtlasDay,
    /// (307) The timeline day he noticed the player (its land owned passed the notice
    /// mark); absent before. His countdown runs only once he has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noticed: Option<u64>,
    /// (307) The share of his strength the player's Insight holds off, set when an
    /// appeasement account settles.
    #[serde(default, skip_serializing_if = "is_default")]
    pub calm: Fx,
}

/// ATLAS's next action and its target (Lunar fracking's building type).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasMove {
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// One Lunar fracking: `copies` of `building` off for `days` more (fading days).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frack {
    pub building: String,
    pub copies: u32,
    pub days: Fx,
}

/// One settled appeasement account of ATLAS's (or a sum of them): its days, the asks
/// summed, the Insight paid, and the calm it set (307; a sum: the last one's).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasDay {
    #[serde(default, skip_serializing_if = "is_default")]
    pub days: u32,
    pub ask: Fx,
    pub paid: Fx,
    pub calm: Fx,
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
    /// The order the talents were taken (290): one entry per rank (`node`, a split's
    /// `node#part`) and per Grand Theorem (its id). A setup saved before 290 has none and
    /// gets one from the tree (`cortex::order_of`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}

impl CortexSetup {
    /// No rank, pick or theorem.
    pub fn is_empty(&self) -> bool {
        // Field by field (305: `is_default` built and dropped a setup per ask).
        let CortexSetup { ranks, picks, theorems, order } = self;
        ranks.is_empty() && picks.is_empty() && theorems.is_empty() && order.is_empty()
    }

    /// The ranks taken in `node` (0 when none).
    pub fn rank(&self, node: &str) -> u32 {
        self.ranks.get(node).copied().unwrap_or(0)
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
    #[serde(deserialize_with = "program::settled")]
    pub entries: Vec<Entry>,
    /// A Cortex setup saved with the program before 360 (talent setups have their own
    /// library since, `Career::talents`): read from an old save or library and moved
    /// there at once (`cortex::adopt_legacy`), never written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex: Option<CortexSetup>,
    /// (328) The initial values of the variables its lines name, as they stood when saved:
    /// loading adds those the table lacks (never overwriting one it has).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, Fx>,
}

/// A saved Cortex talent setup (360): a display name (duplicates are fine) and the setup,
/// its talents in the order taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalentSetup {
    pub name: String,
    pub setup: CortexSetup,
}

/// A finished run's summary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastRun {
    pub run: u32,
    pub days: u64,
    pub forced: bool,
    /// Act 1's end (288): the Deep Space Telescope's completion retired it, no choice
    /// (`forced` is set too). The act scene tells it, not a run summary.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub act1_end: bool,
    /// (363) A forced retirement's warnings the player never saw: the one-off events with
    /// condition `boredom_near_cap` (Running on Fumes) fired on the run's last day, the
    /// day the cap retired it, so the run summary shows them. Absent while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unseen: Vec<String>,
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
        // 293: the Meta panel's reset plan is gone; a save holding one drops it.
        let dropped = json.contains("\"reset_plan\"");
        let mut g: GameState = if dropped || RENAMED_IDS.iter().any(|(old, _)| json.contains(old)) {
            let mut v: serde_json::Value = serde_json::from_str(json).map_err(bad)?;
            rename_ids(&mut v);
            if let Some(saga) = v.get_mut("saga").and_then(|s| s.as_object_mut()) {
                saga.remove("reset_plan");
            }
            serde_json::from_value(v).map_err(bad)?
        } else {
            serde_json::from_str(json).map_err(bad)?
        };
        crate::modules::research::grant_past_flags(&mut g);
        crate::modules::events::fill_chain(&mut g);
        crate::modules::cortex::adopt_legacy(&mut g);
        // 431: an older save's last purchase day has no reader.
        g.run.last_purchase = None;
        Ok(g)
    }

    /// Puts the state on `config` in place of its own (a save from an earlier build, tried on
    /// this one's). Its Earth Tech track points, and the Timeline chart's samples of them,
    /// scale with the track's length (`track_total`; 444 made it ×10), so no track loses a
    /// level. The state then holds the new config, so a second call scales nothing.
    pub fn rebase(&mut self, config: Config) {
        let total = |c: &Config| match c.module("earth_tech").and_then(|m| m.params.get("track_total")) {
            Some(crate::config::Param::Fx(v)) if *v > Fx::ZERO => Some(*v),
            _ => None,
        };
        if let (Some(was), Some(now)) = (total(&self.config), total(&config)) {
            if was != now {
                let scale = |v: &mut Fx| *v = v.checked_mul(now / was).unwrap_or(Fx::MAX);
                let samples = |c: &mut Chronicle| {
                    Arc::make_mut(&mut c.samples).iter_mut().for_each(|s| scale(&mut s.earth_tech));
                };
                if let Some(t) = self.saga.timeline.as_mut() {
                    t.earth_tech.tracks.values_mut().for_each(scale);
                    samples(&mut t.chronicle);
                }
                Arc::make_mut(&mut self.saga.history).iter_mut().for_each(|h| samples(&mut h.chronicle));
            }
        }
        self.config = Arc::new(config);
    }

    /// FNV-1a of the JSON form less the config, as 16 hex digits: equal
    /// fingerprints, equal play (the replay and native = wasm checks). The
    /// config is pinned apart (`Config::hash`, the golden's config hash), so
    /// a config key that changes no play moves no fingerprint. The run's
    /// `ideology_moves` (423: a display tally no rule reads, what its Fund commands
    /// already did to the scores) is left out too.
    pub fn fingerprint(&self) -> String {
        let mut v = serde_json::to_value(self).expect("state serializes");
        v.as_object_mut().expect("state is an object").remove("config");
        if let Some(run) = v.get_mut("run").and_then(|x| x.as_object_mut()) {
            run.remove("ideology_moves");
        }
        hex(fnv1a64(v.to_string().as_bytes()))
    }

    pub fn amount(&self, resource: &str) -> Fx {
        self.run.resources.get(resource).copied().unwrap_or(Fx::ZERO)
    }

    pub fn owned(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.owned)
    }

    /// Copies running: switched on, less those ATLAS's Lunar fracking holds off (306).
    pub fn active(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, Holding::running)
    }

    /// Active copies whose upkeep the last building pass paid: the count a
    /// building's effects (not its production, which the pass scales) come from.
    pub fn working(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.running().saturating_sub(h.unpaid))
    }

    pub fn stream(&mut self, purpose: &str) -> &mut Stream {
        self.rng.get_mut(purpose).unwrap_or_else(|| panic!("rng purpose {purpose:?} not declared by any module"))
    }

    /// The timeline, when today counts toward its records: none before the reveal, and
    /// none in Sandbox (`cheat.rs`). The one home for what Sandbox keeps off the timeline's
    /// tallies (credits earned, a Fund's investment, launches).
    pub fn counted_timeline(&mut self) -> Option<&mut Timeline> {
        if self.run.sandbox {
            None
        } else {
            self.saga.timeline.as_mut()
        }
    }

    /// Adds to a resource (`Fx` saturates rather than overflow in a very long game).
    pub(crate) fn add(&mut self, resource: &str, v: Fx) {
        let a = slot(&mut self.run.resources, resource);
        *a = a.saturating_add(v);
    }

    /// Adds `v` of a resource only as far as `room` (what its cap leaves; `None`
    /// uncapped): the rest is the day's overflow, in the breakdown as the `cap` source's
    /// cut. The caller tracks `v` under its own source. A sold building's refund (267);
    /// production is cut at the day's clamp instead, one-off transfers never.
    pub(crate) fn add_upto(&mut self, resource: &str, v: Fx, room: Option<Fx>) {
        let kept = room.map_or(v, |room| v.min(room.max(Fx::ZERO)));
        self.add(resource, kept);
        let over = v - kept;
        if over > Fx::ZERO {
            self.overflow(resource, over);
        }
    }

    /// Tallies `over` of a resource as cut at its cap: the day's overflow and the `cap`
    /// source's line in the breakdown (a refund's [`add_upto`](Self::add_upto), the day's clamp).
    pub(crate) fn overflow(&mut self, resource: &str, over: Fx) {
        let o = slot(&mut self.run.today.overflow, resource);
        *o = o.saturating_add(over);
        self.track("cap", resource, Fx::ZERO, over);
    }

    /// Counts a flow in today's breakdown under `source` (display only).
    pub(crate) fn track(&mut self, source: &str, resource: &str, produced: Fx, consumed: Fx) {
        if produced == Fx::ZERO && consumed == Fx::ZERO {
            return;
        }
        let f = slot(slot(&mut self.run.today.flows, resource), source);
        f.produced = f.produced.saturating_add(produced);
        f.consumed = f.consumed.saturating_add(consumed);
        if resource == crate::modules::economy::BOREDOM {
            let t = slot(&mut self.run.boredom_sources, source);
            *t = t.saturating_add(produced).saturating_add(-consumed);
        }
    }

    /// Adds production: the resource, today's flow (by source) and the run's total.
    /// Every resource made passes here, so the debug boost applies here alone.
    /// Call `attention::produce`, not this: credits made here directly skip the
    /// speculators' Attention (162).
    /// Production may pass a cap within the day; the day's clamp takes it back to the cap
    /// (`economy::clamp`, 267: never below what the stock held without it).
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
        let t = slot(&mut self.run.today.produced, resource);
        *t = t.saturating_add(v);
        let s = slot(&mut self.run.stats.produced, resource);
        *s = s.saturating_add(v);
        if resource == crate::modules::economy::CREDITS {
            self.run.stats.credits_earned = self.run.stats.credits_earned.saturating_add(v);
            // The timeline's credits record counts nothing made in Sandbox.
            if let Some(t) = self.counted_timeline() {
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
        let a = slot(&mut self.run.resources, resource);
        *a -= v;
        let t = slot(&mut self.run.today.consumed, resource);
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
        Arc::make_mut(&mut self.career.log).push(e);
        crate::chronicle::note(self, kind, id);
        if !crate::modules::career::Ending::is_retirement(kind) {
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
